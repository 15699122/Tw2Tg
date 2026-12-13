use std::io;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::time::{Duration, Instant};

use interprocess::os::windows::named_pipe::PipeStream;
use interprocess::os::windows::{
    named_pipe::{PipeListenerOptions, pipe_mode},
    security_descriptor::SecurityDescriptor,
};
use serde_json::Value;
use widestring::U16CString;
use xarchive_protocol::{BrowserRequest, BrowserResponse, PROTOCOL_VERSION};

use crate::executor::{ArchiveApplicationService, StorageJobPersistence};
use crate::transport::BrowserTransportAdapter;

#[derive(Default)]
pub(crate) struct TransportSessionState {
    active: AtomicUsize,
    connected_once: AtomicBool,
    last_request: Mutex<Option<Instant>>,
}

impl TransportSessionState {
    pub(crate) fn browser_connection(&self) -> &'static str {
        if self.active.load(Ordering::Relaxed) > 0
            || self
                .last_request
                .lock()
                .ok()
                .and_then(|last| *last)
                .is_some_and(|last| last.elapsed() < Duration::from_secs(30))
        {
            "connected"
        } else if self.connected_once.load(Ordering::Relaxed) {
            "disconnected"
        } else {
            "not_loaded"
        }
    }
}

pub(crate) fn transport_endpoint() -> PathBuf {
    std::env::var_os(xarchive_protocol::PIPE_ENDPOINT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(xarchive_protocol::WINDOWS_PIPE_ENDPOINT))
}

pub(crate) struct DesktopTransportServer {
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
    pub(crate) session: Arc<TransportSessionState>,
}

impl DesktopTransportServer {
    pub(crate) fn start_with_pairing(
        service: ArchiveApplicationService,
        database_path: PathBuf,
        endpoint: PathBuf,
        pairing: Option<Arc<crate::browser_pairing::PairingCoordinator>>,
        output_settings: xarchive_storage::BatchOutputSettings,
        use_aria2: bool,
        tool_compatibility: crate::executor::ToolCompatibility,
    ) -> Result<Self, String> {
        let sddl = U16CString::from_str("D:P(A;;GA;;;OW)")
            .map_err(|error| format!("invalid current-user Named Pipe ACL: {error}"))?;
        let security = SecurityDescriptor::deserialize(&sddl)
            .map_err(|error| format!("failed to create current-user Named Pipe ACL: {error}"))?;
        let listener = PipeListenerOptions::new()
            .path(endpoint.as_path())
            .accept_remote(false)
            .security_descriptor(Some(security))
            .create_duplex::<pipe_mode::Bytes>()
            .map_err(|error| {
                format!(
                    "failed to listen on Named Pipe {}: {error}",
                    endpoint.display()
                )
            })?;
        listener
            .set_nonblocking(true)
            .map_err(|error| format!("failed to configure Named Pipe listener: {error}"))?;

        let stop = Arc::new(AtomicBool::new(false));
        let stop_for_thread = stop.clone();
        let output_settings = Arc::new(output_settings);
        let tool_compatibility = Arc::new(tool_compatibility);
        let session = Arc::new(TransportSessionState::default());
        let session_for_thread = session.clone();
        let thread = std::thread::Builder::new()
            .name("xarchive-desktop-named-pipe".to_owned())
            .spawn(move || {
                let mut workers: Vec<std::thread::JoinHandle<()>> = Vec::new();
                while !stop_for_thread.load(Ordering::Relaxed) {
                    let mut index = 0;
                    while index < workers.len() {
                        if workers[index].is_finished() {
                            let _ = workers.swap_remove(index).join();
                        } else {
                            index += 1;
                        }
                    }
                    if workers.len() >= 32 {
                        std::thread::sleep(Duration::from_millis(25));
                        continue;
                    }
                    match listener.accept() {
                        Ok(stream) => {
                            let service = service.clone();
                            let database_path = database_path.clone();
                            let session = session_for_thread.clone();
                            let pairing = pairing.clone();
                            let stop = stop_for_thread.clone();
                            let output_settings = output_settings.clone();
                            let tool_compatibility = tool_compatibility.clone();
                            let use_aria2 = use_aria2;
                            if let Ok(worker) = std::thread::Builder::new()
                                .name("xarchive-named-pipe-request".to_owned())
                                .spawn(move || {
                                    session.connected_once.store(true, Ordering::Relaxed);
                                    session.active.fetch_add(1, Ordering::Relaxed);
                                    if let Ok(mut last) = session.last_request.lock() {
                                        *last = Some(Instant::now());
                                    }
                                    handle_pipe_connection(
                                        &service,
                                        &database_path,
                                        stream,
                                        pairing.as_deref(),
                                        stop,
                                        &output_settings,
                                        use_aria2,
                                        &tool_compatibility,
                                    );
                                    session.active.fetch_sub(1, Ordering::Relaxed);
                                })
                            {
                                workers.push(worker);
                            }
                        }
                        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(25));
                        }
                        Err(_) if stop_for_thread.load(Ordering::Relaxed) => break,
                        Err(_) => std::thread::sleep(Duration::from_millis(100)),
                    }
                }
                for worker in workers {
                    let _ = worker.join();
                }
            })
            .map_err(|error| format!("failed to start Named Pipe listener: {error}"))?;
        Ok(Self {
            stop,
            thread: Some(thread),
            session,
        })
    }
}

impl Drop for DesktopTransportServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_pipe_connection(
    service: &ArchiveApplicationService,
    database_path: &Path,
    stream: PipeStream<pipe_mode::Bytes, pipe_mode::Bytes>,
    pairing: Option<&crate::browser_pairing::PairingCoordinator>,
    stop: Arc<AtomicBool>,
    output_settings: &xarchive_storage::BatchOutputSettings,
    use_aria2: bool,
    tool_compatibility: &crate::executor::ToolCompatibility,
) {
    use xarchive_native_host::windows_pipe::{BoundedPipe, PIPE_TIMEOUT};
    use xarchive_native_host::{read_json, write_json};

    let Ok(mut stream) = BoundedPipe::new(stream, stop, Instant::now() + PIPE_TIMEOUT) else {
        return;
    };
    let payload = read_json::<_, Value>(&mut stream);
    if let Ok(Some(value)) = &payload
        && value.get("message_type").and_then(|field| field.as_str()) == Some("bootstrap")
    {
        let response =
            match serde_json::from_value::<xarchive_protocol::BrowserPairingRequest>(value.clone())
            {
                Ok(request) => match pairing {
                    Some(pairing) => pairing.bootstrap(request),
                    None => xarchive_protocol::BrowserPairingResponse::Error {
                        protocol_version: 1,
                        request_id: match request {
                            xarchive_protocol::BrowserPairingRequest::Bootstrap {
                                request_id,
                                ..
                            } => Some(request_id),
                        },
                        error_code: "DESKTOP_NOT_READY".into(),
                        error_message: "Desktop listener unavailable".into(),
                        retryable: true,
                    },
                },
                Err(_) => xarchive_protocol::BrowserPairingResponse::Error {
                    protocol_version: 1,
                    request_id: None,
                    error_code: "INVALID_REQUEST".into(),
                    error_message: "invalid bootstrap request".into(),
                    retryable: false,
                },
            };
        if write_json(&mut stream, &response).is_ok() {
            stream.finish_response();
        }
        return;
    }
    let request = payload.and_then(|value| {
        value
            .map(serde_json::from_value::<BrowserRequest>)
            .transpose()
            .map_err(|error| {
                xarchive_native_host::NativeMessagingError::InvalidJson(error.to_string())
            })
    });

    let response = match request {
        Ok(Some(request)) => match StorageJobPersistence::open(database_path) {
            Ok(mut persistence) => BrowserTransportAdapter::with_database_path(
                service.clone(),
                database_path.to_owned(),
            )
            .with_output_settings(output_settings.clone())
            .with_use_aria2(use_aria2)
            .with_tool_compatibility(tool_compatibility.clone())
            .handle_request(&mut persistence, request),
            Err(error) => BrowserResponse::Error {
                protocol_version: PROTOCOL_VERSION,
                request_id: None,
                error_code: "PERSISTENCE_ERROR".to_owned(),
                error_message: error,
                retryable: true,
            },
        },
        Ok(None) => return,
        Err(error) => BrowserResponse::Error {
            protocol_version: PROTOCOL_VERSION,
            request_id: None,
            error_code: "INVALID_MESSAGE".to_owned(),
            error_message: error.to_string(),
            retryable: false,
        },
    };
    if write_json(&mut stream, &response).is_ok() {
        stream.finish_response();
    }
}
