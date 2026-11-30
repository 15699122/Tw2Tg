//! Download transport abstractions and aria2 integration.

mod client;
pub mod downloader_args;
mod driver;
mod error;
mod model;
mod plan;
mod refresh;
mod rpc;
mod supervisor;

pub use client::Aria2HttpClient;
pub use driver::{
    Aria2TransferDriver, MediaTransferPlan, TransferControl, TransferDriver, TransferDriverConfig,
    TransferFailure, TransferFailureCode, TransferOutcome, TransferPlanItem, TransferProgress,
    merge_outcomes, unfinished_plan,
};
pub use error::DownloadError;
pub use model::{DownloadBackend, TransferFile, TransferId, TransferState, TransferStatus};
pub use plan::{TRANSFER_HEADER_ALLOWLIST, media_transfer_plan};
pub use refresh::{EXTRACTION_RESULT_CHANGED, RefreshCoordinator, RefreshTransferResult};
pub use rpc::{
    AddUriRequest, JsonRpcError, JsonRpcRequest, JsonRpcResponse, add_uri_rpc_request,
    get_version_rpc_request, parse_add_uri_response, parse_status_response, pause_rpc_request,
    remove_rpc_request, tell_status_rpc_request, unpause_rpc_request,
};
pub use supervisor::{Aria2StartupFailure, Aria2Supervisor, Aria2SupervisorConfig};

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Mutex, MutexGuard};
    use std::thread;

    /// Serialises the tests that observe `xarchive-aria2-secret-*` files in the
    /// shared process temp directory.
    ///
    /// `removes_secret_file_when_spawn_fails` decides "spawn left no residue" by
    /// comparing two directory snapshots. Rust runs tests in one binary on
    /// several threads, so a sibling test that creates its own secret file
    /// between the two snapshots made the assertion fail on CI while passing
    /// locally (found by the v0.2.0-pre.11 rehearsal). Holding one lock across
    /// every temp-directory-observing test removes the race without weakening
    /// the check: the snapshots are still compared before and after this
    /// test's own failed spawn.
    static SECRET_FILE_TEMP_DIR_LOCK: Mutex<()> = Mutex::new(());

    fn lock_secret_file_temp_dir() -> MutexGuard<'static, ()> {
        SECRET_FILE_TEMP_DIR_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    #[cfg_attr(not(unix), allow(dead_code))]
    pub(super) fn lock_aria2_secret_temp_dir_for_test() -> MutexGuard<'static, ()> {
        lock_secret_file_temp_dir()
    }

    #[test]
    fn builds_authenticated_add_uri_request() {
        let request = AddUriRequest {
            url: "https://cdn.example/video.mp4".into(),
            directory: "/tmp/staging/job-1".into(),
            filename: "01.mp4".into(),
            headers: vec!["Referer: https://x.com/".into()],
        };
        let rpc = add_uri_rpc_request("1", "secret", &request).expect("RPC request");
        assert_eq!(rpc.method, "aria2.addUri");
        assert_eq!(rpc.params[0], "token:secret");
        assert_eq!(rpc.params[2]["out"], "01.mp4");
    }

    #[test]
    fn rejects_unsafe_filename_and_missing_secret() {
        let request = AddUriRequest {
            url: "https://cdn.example/file.jpg".into(),
            directory: "/tmp/staging".into(),
            filename: "../escape.jpg".into(),
            headers: vec![],
        };
        assert!(matches!(
            add_uri_rpc_request("1", "secret", &request),
            Err(DownloadError::InvalidFilename)
        ));
        let valid = AddUriRequest {
            filename: "01.jpg".into(),
            ..request
        };
        assert!(matches!(
            add_uri_rpc_request("1", "", &valid),
            Err(DownloadError::MissingRpcSecret)
        ));
    }

    #[test]
    fn maps_status_and_parses_byte_counts() {
        let response: JsonRpcResponse = serde_json::from_str(include_str!(
            "../../../shared/protocol-schema/fixtures/aria2-status-response.json"
        ))
        .expect("fixture");
        let status = parse_status_response(response).expect("status");
        assert_eq!(status.id.as_str(), "0123456789abcdef");
        assert_eq!(status.state, TransferState::Active);
        assert_eq!(status.completed_bytes, 2048);
        assert_eq!(status.total_bytes, Some(4096));
        assert_eq!(status.files[0].path, "/tmp/staging/job-1/01.jpg");
    }

    #[test]
    fn maps_rpc_error() {
        let response: JsonRpcResponse = serde_json::from_str(
            r#"{"jsonrpc":"2.0","id":"1","error":{"code":1,"message":"unauthorized"}}"#,
        )
        .expect("response");
        assert!(matches!(
            parse_add_uri_response(response),
            Err(DownloadError::Rpc(_))
        ));
    }

    #[test]
    fn builds_authenticated_control_requests() {
        let transfer_id = TransferId::new("0123456789abcdef").expect("transfer ID");
        let status = tell_status_rpc_request("1", "secret", &transfer_id).expect("status");
        assert_eq!(status.method, "aria2.tellStatus");
        assert_eq!(status.params[0], "token:secret");
        assert_eq!(status.params[1], "0123456789abcdef");

        let version = get_version_rpc_request("2", "secret").expect("version");
        assert_eq!(version.method, "aria2.getVersion");
        assert_eq!(version.params, vec![serde_json::json!("token:secret")]);
    }

    fn fake_server(response: String) -> (u16, thread::JoinHandle<String>) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind fake aria2 server");
        let port = listener.local_addr().expect("server address").port();
        let handle = thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("accept client");
            let mut request = Vec::new();
            let mut buffer = [0_u8; 1024];
            let body_length = loop {
                let count = stream.read(&mut buffer).expect("read request");
                if count == 0 {
                    break 0;
                }
                request.extend_from_slice(&buffer[..count]);
                if let Some(separator) = request.windows(4).position(|window| window == b"\r\n\r\n")
                {
                    let headers = String::from_utf8_lossy(&request[..separator]);
                    let length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            (name.eq_ignore_ascii_case("content-length"))
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .unwrap_or(0);
                    let body_start = separator + 4;
                    while request.len() - body_start < length {
                        let count = stream.read(&mut buffer).expect("read request body");
                        if count == 0 {
                            break;
                        }
                        request.extend_from_slice(&buffer[..count]);
                    }
                    break body_start;
                }
            };
            stream
                .write_all(response.as_bytes())
                .expect("write fake response");
            String::from_utf8(request[body_length..].to_vec()).expect("JSON request")
        });
        (port, handle)
    }

    #[test]
    fn sends_add_uri_over_loopback_http() {
        let body = r#"{"jsonrpc":"2.0","id":"add-uri","result":"gid-1"}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let (port, server) = fake_server(response);
        let client = Aria2HttpClient::new("127.0.0.1", port, "secret").expect("client");
        let transfer = client
            .add_uri(AddUriRequest {
                url: "https://cdn.example/file.jpg".into(),
                directory: "/tmp/staging/job-1".into(),
                filename: "01.jpg".into(),
                headers: vec![],
            })
            .expect("add URI");
        let request: JsonRpcRequest =
            serde_json::from_str(&server.join().expect("server thread")).expect("captured request");
        assert_eq!(transfer.as_str(), "gid-1");
        assert_eq!(request.method, "aria2.addUri");
        assert_eq!(request.params[0], "token:secret");
    }

    #[test]
    fn parses_status_from_loopback_http() {
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            include_str!("../../../shared/protocol-schema/fixtures/aria2-status-response.json")
                .len(),
            include_str!("../../../shared/protocol-schema/fixtures/aria2-status-response.json")
        );
        let (port, server) = fake_server(response);
        let client = Aria2HttpClient::new("127.0.0.1", port, "secret").expect("client");
        let transfer_id = TransferId::new("0123456789abcdef").expect("transfer ID");
        let status = client.status(&transfer_id).expect("status");
        let request: JsonRpcRequest =
            serde_json::from_str(&server.join().expect("server thread")).expect("captured request");
        assert_eq!(status.state, TransferState::Active);
        assert_eq!(status.completed_bytes, 2048);
        assert_eq!(request.method, "aria2.tellStatus");
    }

    #[test]
    fn maps_http_and_rpc_failures() {
        let (port, server) =
            fake_server("HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n".to_owned());
        let client = Aria2HttpClient::new("127.0.0.1", port, "secret").expect("client");
        let error = client.get_version().expect_err("HTTP failure");
        assert!(matches!(error, DownloadError::HttpStatus(503)));
        server.join().expect("server thread");

        let body =
            r#"{"jsonrpc":"2.0","id":"version","error":{"code":1,"message":"unauthorized"}}"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let (port, server) = fake_server(response);
        let client = Aria2HttpClient::new("127.0.0.1", port, "secret").expect("client");
        let error = client.get_version().expect_err("RPC failure");
        assert!(matches!(
            error,
            DownloadError::Rpc(JsonRpcError { code: 1, .. })
        ));
        server.join().expect("server thread");
    }

    #[test]
    fn validates_supervisor_configuration_and_redacts_secret() {
        let config = Aria2SupervisorConfig::new("aria2c", "127.0.0.1", 6800, "rpc-secret")
            .expect("configuration");
        // ENG-13: the secret must never appear in argv; it travels via a
        // short-lived `--conf-path` file instead.
        let args = config.command_args();
        assert_eq!(
            args,
            vec![
                "--enable-rpc=true",
                "--rpc-listen-all=false",
                "--rpc-listen-port=6800",
                "--connect-timeout=30",
                "--timeout=60",
                "--max-tries=3",
                "--retry-wait=1",
                "--quiet=true",
            ]
        );
        assert!(!args.iter().any(|arg| arg.contains("rpc-secret")));
        assert!(!format!("{config:?}").contains("rpc-secret"));

        assert!(matches!(
            Aria2SupervisorConfig::new("", "127.0.0.1", 6800, "rpc-secret"),
            Err(DownloadError::InvalidSupervisorConfiguration)
        ));
        assert!(matches!(
            Aria2SupervisorConfig::new("aria2c", "127.0.0.1", 0, "rpc-secret"),
            Err(DownloadError::InvalidSupervisorConfiguration)
        ));
    }

    #[test]
    fn writes_secret_to_owner_only_file_and_removes_it_on_shutdown() {
        let _guard = lock_secret_file_temp_dir();
        let config = Aria2SupervisorConfig::new("aria2c", "127.0.0.1", 6800, "rpc-secret")
            .expect("configuration");
        let path = config.write_secret_file().expect("secret file");
        let contents = std::fs::read_to_string(&path).expect("read secret file");
        assert_eq!(contents, "rpc-secret=rpc-secret\n");
        // ENG-13: owner-only mode is enforced via OpenOptions on Unix; on
        // Windows the file inherits the caller's temp-dir ACL (see WQ-ENG-12).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path)
                .expect("metadata")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600);
        }
        // ENG-13: verify shutdown removes the secret file via a test-only
        let mut supervisor = Aria2Supervisor::with_secret_file_for_test(
            Aria2HttpClient::new("127.0.0.1", 6800, "rpc-secret").expect("client"),
            path.clone(),
        );
        supervisor.shutdown().expect("shutdown cleanup");
        assert!(!path.exists());
    }

    #[test]
    fn removes_secret_file_when_spawn_fails() {
        use std::collections::HashSet;
        // The temp directory is process-wide, so hold the shared lock while
        // taking both snapshots; otherwise a sibling test's own secret file can
        // appear between them and look like a leak on busy CI runners.
        let _guard = lock_secret_file_temp_dir();
        // ENG-13: collect into a set (read_dir order is arbitrary) and assert
        // subset rather than equality: sibling tests run in parallel in the
        // same process and may create/remove their own secret files.
        let snapshot = || {
            std::fs::read_dir(std::env::temp_dir())
                .expect("list temp dir")
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("xarchive-aria2-secret-"))
                })
                .collect::<HashSet<_>>()
        };
        let before = snapshot();
        let config = Aria2SupervisorConfig::new(
            "/definitely/missing/aria2c",
            "127.0.0.1",
            6800,
            "rpc-secret",
        )
        .expect("configuration");
        let error = Aria2Supervisor::spawn(config).expect_err("missing process");
        assert!(matches!(error, DownloadError::Process(_)));
        assert!(!error.to_string().contains("rpc-secret"));
        let after = snapshot();
        // Spawn failure must not leave a NEW secret file behind.
        assert!(
            after.is_subset(&before),
            "before={before:?} after={after:?}"
        );
    }

    #[test]
    fn maps_process_spawn_failure_without_exposing_secret() {
        // This spawn also writes (and then removes) a secret file in the shared
        // temp directory, so it must not run while another test snapshots it.
        let _guard = lock_secret_file_temp_dir();
        let config = Aria2SupervisorConfig::new(
            "/definitely/missing/aria2c",
            "127.0.0.1",
            6800,
            "rpc-secret",
        )
        .expect("configuration");
        let error = Aria2Supervisor::spawn(config).expect_err("missing process");
        assert!(matches!(error, DownloadError::Process(_)));
        assert!(!error.to_string().contains("rpc-secret"));
    }
}
