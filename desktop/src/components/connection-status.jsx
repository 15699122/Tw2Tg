import { extensionSidebarState } from "../lib/ui-state.js";

export default function ConnectionStatus({ label, ready, loading, onClick, offlineTone = "error", offlineText = "未连接" }) {
  const tone = ready ? "dot-online" : loading ? "dot-muted" : `dot-${offlineTone}`;
  const text = ready ? "已连接" : loading ? "检测中…" : offlineText;
  const lineTone = !ready && !loading ? ` connection-line-${offlineTone}` : "";
  return (
    <button type="button" className={`connection-line connection-line-button${lineTone}`} onClick={onClick} aria-label={`${label}服务状态，打开设置`}>
      <i className={`dot ${tone}`} />
      <span className="connection-name-mono">{label}</span>
      <small>{text}</small>
    </button>
  );
}

function formatBootstrapMessage(message) {
  if (!message) return "本地组件清单状态正常";
  if (/embedded catalog is valid but contains no release assets yet/i.test(message)) {
    return "内置清单校验通过（当前无待下载发行资产）";
  }
  return message;
}

export function ComponentBootstrapStatus({ bootstrap }) {
  if (!bootstrap) return null;
  const ready = bootstrap.ready && bootstrap.catalog_valid;
  return (
    <div className={`dependency-status${ready ? "" : " dependency-missing"}`} role="status">
      <div className="bootstrap-status-main">
        <strong className="bootstrap-status-title">
          <i className={`dot ${ready ? "dot-online" : "dot-error"}`} aria-hidden="true" />
          <span>{ready ? "组件目录已就绪" : "组件目录需要设置"}</span>
        </strong>
        <small className="bootstrap-status-desc">{formatBootstrapMessage(bootstrap.message)}</small>
      </div>
      {bootstrap.catalog_version && (
        <span className="bootstrap-catalog-badge">catalog <code>{bootstrap.catalog_version}</code></span>
      )}
    </div>
  );
}

export function ExtensionConnectionStatus({ extension, initialLoad, checking, onClick }) {
  const state = extensionSidebarState({
    filesReady: extension?.files_ready,
    browserConnection: extension?.browser_connection,
    nativeHost: extension?.native_host,
    initialLoad,
    checking,
  });
  const shortText = state.text === "Host 未注册" ? "未注册" : state.text;
  return (
    <button type="button" className={`connection-line connection-line-button${state.tone === "error" ? " connection-line-error" : ""}`} onClick={onClick} title={`Extension：${state.text}`} aria-label="Extension服务状态，打开设置">
      <i className={`dot dot-${state.tone}`} />
      <span className="connection-name-mono">Extension</span>
      <small>{shortText}</small>
    </button>
  );
}
