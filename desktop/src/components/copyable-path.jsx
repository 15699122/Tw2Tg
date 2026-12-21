import Icon from "./icon.jsx";
import { displayFileName } from "../lib/ui-state.ts";

export default function CopyablePath({ label, value, copied, onCopy, showIcon = true }) {
  const shortName = displayFileName(value);
  const displayValue = value || "未检测到路径";
  return (
    <div className="path-block">
      <span className="field-label">{label}</span>
      <button
        type="button"
        className="copyable-path"
        title={displayValue}
        aria-label={`${label}：${displayValue}，点击复制完整路径`}
        onClick={() => onCopy?.(value)}
      >
        {showIcon && <Icon name="folder" size={15} />}
        <span className="copyable-path-text">
          <strong>{shortName}</strong>
          <small>{displayValue}</small>
        </span>
        {copied ? <span className="copyable-path-copied">已复制</span> : <span className="copyable-path-action" title="复制路径" aria-hidden="true"><Icon name="copy" size={14} /></span>}
      </button>
    </div>
  );
}
