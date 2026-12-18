import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "./ui/button";
import { Badge } from "./ui/badge";
import { Toggle } from "./ui/toggle.jsx";
import CopyablePath from "./copyable-path.jsx";
import Icon from "./icon.jsx";
import SettingsSection from "./settings-section.jsx";
import { Alert, formatTime, statusMessageClass } from "../pages/shared.jsx";

function formatBytes(bytes) {
  const value = Number(bytes || 0);
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KB`;
  return `${(value / (1024 * 1024)).toFixed(2)} MB`;
}

const STATUS_BADGES = {
  already_imported: { label: "已同步", variant: "success" },
  empty_target: { label: "可自动恢复", variant: "default" },
  has_updates: { label: "可合并导入", variant: "warning" },
  ignored: { label: "已忽略此快照", variant: "secondary" },
  missing: { label: "尚未创建快照", variant: "secondary" },
  invalid: { label: "快照校验异常", variant: "destructive" },
};

export function ArchiveMigrationBanner({
  notice,
  busy = false,
  onMerge = () => {},
  onDismiss = () => {},
}) {
  if (!notice) return null;
  const isAuto = notice.kind === "auto_imported";
  return (
    <div
      className={`migration-banner ${isAuto ? "migration-banner-success" : "migration-banner-info"}`}
      role="status"
      data-testid="archive-migration-banner"
    >
      <div className="migration-banner-body">
        <div className="migration-banner-title">
          <strong>{isAuto ? "已从下载目录自动恢复数据" : "检测到下载目录迁移快照"}</strong>
          <span className="mono-text migration-banner-id">{notice.snapshot_id}</span>
        </div>
        <p className="migration-banner-text">{notice.summary_text}</p>
      </div>
      <div className="migration-banner-actions">
        {!isAuto && (
          <>
            <Button size="sm" disabled={busy} onClick={onMerge}>
              {busy ? "导入中…" : "合并导入"}
            </Button>
            <Button size="sm" variant="outline" disabled={busy} onClick={() => onDismiss(true)}>
              忽略本次快照
            </Button>
          </>
        )}
        <Button size="sm" variant="ghost" disabled={busy} onClick={() => onDismiss(false)}>
          关闭
        </Button>
      </div>
    </div>
  );
}

export default function ArchiveMigrationCard({
  archiveRoot = "",
  copyPath = () => {},
  copied = "",
  expanded = true,
  onToggle = null,
  onImported = () => {},
}) {
  const [inspection, setInspection] = useState(null);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [importing, setImporting] = useState(false);
  const [autoSyncBusy, setAutoSyncBusy] = useState(false);
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");

  const refreshInspection = async () => {
    setLoading(true);
    setError("");
    try {
      const next = await invoke("inspect_archive_migration_snapshot", { directory: null });
      setInspection(next);
    } catch (reason) {
      setError(`读取迁移快照状态失败：${String(reason)}`);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void refreshInspection();
  }, [archiveRoot]);

  const handleSave = async () => {
    setSaving(true);
    setMessage("");
    setError("");
    try {
      const summary = await invoke("save_archive_migration_snapshot");
      setMessage(
        `已保存迁移快照 ${summary.snapshot_id}（${summary.tweet_count} 条推文 · ${summary.tag_count} 个标签 · ${summary.auto_tag_rule_count} 条规则）。`,
      );
      await refreshInspection();
    } catch (reason) {
      setError(`保存迁移快照失败：${String(reason)}`);
    } finally {
      setSaving(false);
    }
  };

  const handleImport = async () => {
    setImporting(true);
    setMessage("");
    setError("");
    try {
      const outcome = await invoke("import_archive_migration_snapshot", { directory: null });
      setMessage(outcome.summary_text || "迁移快照导入完成。");
      await refreshInspection();
      onImported(outcome);
    } catch (reason) {
      setError(`导入迁移快照失败：${String(reason)}`);
    } finally {
      setImporting(false);
    }
  };

  const handleAutoSyncChange = async (checked) => {
    setAutoSyncBusy(true);
    setError("");
    try {
      await invoke("set_archive_migration_auto_sync", { enabled: Boolean(checked) });
      setInspection((current) => (current ? { ...current, auto_sync_enabled: Boolean(checked) } : current));
    } catch (reason) {
      setError(`更新自动同步设置失败：${String(reason)}`);
    } finally {
      setAutoSyncBusy(false);
    }
  };

  const badge = STATUS_BADGES[inspection?.status] || STATUS_BADGES.missing;
  const summary = inspection?.summary || null;

  return (
    <SettingsSection
      id="archive-migration-settings"
      title="下载目录完整迁移"
      description="将脱敏后的完整配置与归档数据原子保存到下载目录，升级新版本指向同一目录时自动检测恢复。"
      icon="database"
      expanded={expanded}
      onToggle={onToggle}
    >
      <div className="settings-section-content">
        <div className="migration-status-header">
          <div className="migration-status-meta">
            <Badge variant={badge.variant}>
              <i className="status-pulse" aria-hidden="true" />
              {loading ? "检测中…" : badge.label}
            </Badge>
            {summary?.exported_at && (
              <span className="settings-help settings-help-compact" title={summary.exported_at}>
                上次保存：{formatTime(summary.exported_at)}
              </span>
            )}
          </div>
          <Button size="sm" variant="outline" disabled={loading} onClick={refreshInspection}>
            <Icon name="refresh" size={14} />
            {loading ? "检测中…" : "刷新状态"}
          </Button>
        </div>

        {inspection?.snapshot_path && (
          <CopyablePath
            label="迁移快照路径（不含 Bot Token / Cookies 等凭据）"
            value={inspection.snapshot_path}
            copied={copied === "migration-snapshot"}
            onCopy={() => copyPath("migration-snapshot", inspection.snapshot_path)}
          />
        )}

        {summary && (
          <div className="migration-kpi-grid">
            <div className="migration-kpi-item">
              <span>归档推文</span>
              <strong>{summary.tweet_count}</strong>
            </div>
            <div className="migration-kpi-item">
              <span>标签 / 规则</span>
              <strong>
                {summary.tag_count} / {summary.auto_tag_rule_count}
              </strong>
            </div>
            <div className="migration-kpi-item">
              <span>Telegram 已发</span>
              <strong>{summary.telegram_delivery_count}</strong>
            </div>
            <div className="migration-kpi-item">
              <span>快照体积</span>
              <strong>{formatBytes(summary.size_bytes)}</strong>
            </div>
          </div>
        )}

        <div className="notification-toggle-list">
          <div className="notification-toggle-row">
            <div className="notification-toggle-copy">
              <strong>自动同步快照到下载目录</strong>
              <small>关键配置保存、标签规则更新及应用正常退出时自动增量更新迁移快照。</small>
            </div>
            <Toggle
              checked={inspection?.auto_sync_enabled ?? true}
              disabled={autoSyncBusy || loading}
              onCheckedChange={handleAutoSyncChange}
              aria-label="自动同步快照到下载目录"
            />
          </div>
        </div>

        {inspection?.status === "invalid" && inspection?.error && (
          <Alert message={`快照校验失败：${inspection.error}`} />
        )}
        {error && <Alert message={error} />}
        {message && <p className={statusMessageClass(message)} role="status">{message}</p>}

        <div className="config-card-footer">
          <span className="config-footer-note">快照仅包含脱敏后的配置与归档索引，不包含凭据。</span>
          <div className="config-footer-actions">
            <Button
              size="sm"
              variant="outline"
              disabled={importing || saving || !summary}
              onClick={handleImport}
            >
              {importing ? "导入中…" : "从下载目录导入"}
            </Button>
            <Button size="sm" disabled={saving || importing} onClick={handleSave}>
              {saving ? "保存中…" : "立即保存到下载目录"}
            </Button>
          </div>
        </div>
      </div>
    </SettingsSection>
  );
}
