import { useEffect, useState } from "react";
import type { ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Button } from "./ui/button";
import { Badge } from "./ui/badge";
import type { BadgeVariant } from "./ui/badge";
import { Toggle } from "./ui/toggle.tsx";
import CopyablePath from "./copyable-path.tsx";
import Icon from "./icon.tsx";
import SettingsSection from "./settings-section.tsx";
import { Alert, formatTime, statusMessageClass } from "../pages/shared.tsx";
import type {
  MigrationImportOutcome,
  MigrationInspectionResult,
  MigrationNotice,
  MigrationSnapshotSummary,
} from "../types/generated/index.ts";

function formatBytes(bytes: number | null | undefined): string {
  const value = Number(bytes || 0);
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KB`;
  return `${(value / (1024 * 1024)).toFixed(2)} MB`;
}

interface StatusBadgeMeta {
  label: string;
  variant: BadgeVariant;
}

const STATUS_BADGES: Record<string, StatusBadgeMeta> = {
  already_imported: { label: "已同步", variant: "success" },
  empty_target: { label: "可自动恢复", variant: "default" },
  has_updates: { label: "可合并导入", variant: "warning" },
  ignored: { label: "已忽略此快照", variant: "secondary" },
  missing: { label: "尚未创建快照", variant: "secondary" },
  invalid: { label: "快照校验异常", variant: "destructive" },
};

function formatMigrationSummary(summaryText: string | null | undefined, isAuto: boolean): string {
  const raw = String(summaryText || "").trim();
  if (!isAuto) return raw;
  return raw.replace(/^已从下载目录(?:自动)?恢复[：:\s]*/, "已恢复 ");
}

export interface ArchiveMigrationBannerProps {
  notice: Pick<MigrationNotice, "kind" | "snapshot_id" | "summary_text"> | null;
  busy?: boolean;
  onMerge?: () => void;
  onDismiss?: (ignoreSnapshot: boolean) => void;
  onOpenLibrary?: (() => void) | null;
}

export function ArchiveMigrationBanner({
  notice,
  busy = false,
  onMerge = () => {},
  onDismiss = () => {},
  onOpenLibrary = null,
}: ArchiveMigrationBannerProps): ReactElement | null {
  if (!notice) return null;
  const isAuto = notice.kind === "auto_imported";
  const summaryText = formatMigrationSummary(notice.summary_text, isAuto);
  return (
    <div
      className={`migration-banner ${isAuto ? "migration-banner-success" : "migration-banner-info"}`}
      role="status"
      data-testid="archive-migration-banner"
      title={notice.snapshot_id ? `快照 ID：${notice.snapshot_id}` : undefined}
    >
      <span className="migration-banner-icon" aria-hidden="true">
        <Icon name={isAuto ? "checkCircle" : "info"} size={16} />
      </span>
      <div className="migration-banner-body">
        <div className="migration-banner-title">
          <strong>{isAuto ? "已从下载目录自动恢复数据" : "检测到下载目录迁移快照"}</strong>
        </div>
        {summaryText && <p className="migration-banner-text">{summaryText}</p>}
      </div>
      <div className="migration-banner-actions">
        {isAuto && onOpenLibrary && (
          <button
            type="button"
            className="migration-banner-link"
            onClick={onOpenLibrary}
          >
            查看归档库 →
          </button>
        )}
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
        <button
          type="button"
          className="migration-banner-close"
          disabled={busy}
          aria-label="关闭通知"
          onClick={() => onDismiss(false)}
        >
          <Icon name="x" size={14} />
        </button>
      </div>
    </div>
  );
}

export interface ArchiveMigrationCardProps {
  archiveRoot?: string;
  copyPath?: (key: string, value: string) => void;
  copied?: string;
  expanded?: boolean;
  onToggle?: (() => void) | null;
  onImported?: (outcome: MigrationImportOutcome) => void;
}

export default function ArchiveMigrationCard({
  archiveRoot = "",
  copyPath = () => {},
  copied = "",
  expanded = true,
  onToggle = null,
  onImported = () => {},
}: ArchiveMigrationCardProps): ReactElement {
  const [inspection, setInspection] = useState<MigrationInspectionResult | null>(null);
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);
  const [importing, setImporting] = useState(false);
  const [autoSyncBusy, setAutoSyncBusy] = useState(false);
  const [includeSecrets, setIncludeSecrets] = useState(false);
  const [secretsTouched, setSecretsTouched] = useState(false);
  const [message, setMessage] = useState("");
  const [error, setError] = useState("");

  const refreshInspection = async (
    autoSelectSecrets = false,
  ): Promise<MigrationInspectionResult | null> => {
    setLoading(true);
    setError("");
    try {
      const next = await invoke<MigrationInspectionResult>("inspect_archive_migration_snapshot", {
        directory: null,
      });
      setInspection(next);
      if (autoSelectSecrets && next?.has_companion_secrets) {
        setIncludeSecrets(true);
      }
      return next;
    } catch (reason: unknown) {
      setError(`读取迁移快照状态失败：${String(reason)}`);
      return null;
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    setSecretsTouched(false);
    void refreshInspection(true);
  }, [archiveRoot]);

  const handleSave = async () => {
    setSaving(true);
    setMessage("");
    setError("");
    try {
      const summary = await invoke<MigrationSnapshotSummary>("save_archive_migration_snapshot", {
        includeSecrets,
      });
      const next = await refreshInspection(false);
      const secretsNote = includeSecrets
        ? next?.has_companion_secrets
          ? " · 已另存敏感凭据文件"
          : " · 当前未配置已激活的 Telegram Bot Token，未生成凭据文件"
        : "";
      setMessage(
        `已保存迁移快照 ${summary.snapshot_id}（${summary.tweet_count} 条推文 · ${summary.tag_count} 个标签 · ${summary.auto_tag_rule_count} 条规则${secretsNote}）。`,
      );
    } catch (reason: unknown) {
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
      const outcome = await invoke<MigrationImportOutcome>("import_archive_migration_snapshot", {
        directory: null,
        importSecrets: includeSecrets,
      });
      setMessage(outcome.telegram_token_note || outcome.summary_text || "迁移快照导入完成。");
      await refreshInspection(false);
      onImported(outcome);
    } catch (reason: unknown) {
      setError(`导入迁移快照失败：${String(reason)}`);
    } finally {
      setImporting(false);
    }
  };

  const handleAutoSyncChange = async (checked: boolean) => {
    setAutoSyncBusy(true);
    setError("");
    try {
      await invoke("set_archive_migration_auto_sync", { enabled: Boolean(checked) });
      setInspection((current) =>
        current ? { ...current, auto_sync_enabled: Boolean(checked) } : current,
      );
    } catch (reason: unknown) {
      setError(`更新自动同步设置失败：${String(reason)}`);
    } finally {
      setAutoSyncBusy(false);
    }
  };

  const badge = (inspection?.status ? STATUS_BADGES[inspection.status] : undefined) || STATUS_BADGES.missing;
  const summary = inspection?.summary || null;
  const isSyncedWithAutoSync =
    inspection?.status === "already_imported" && (inspection?.auto_sync_enabled ?? true);
  const prioritizeImport =
    Boolean(summary) &&
    (inspection?.status === "has_updates" || inspection?.status === "empty_target");

  return (
    <SettingsSection
      id="archive-migration-settings"
      title="下载目录完整迁移"
      description="将完整配置与归档索引原子保存到下载目录，升级新版本指向同一目录时自动检测恢复。"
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
            {inspection?.has_companion_secrets && (
              <Badge variant="outline" className="migration-secrets-badge">
                <Icon name="keyRound" size={12} />
                含独立凭据文件
              </Badge>
            )}
            {summary?.exported_at && (
              <span className="settings-help settings-help-compact" title={summary.exported_at}>
                上次保存：{formatTime(summary.exported_at)}
              </span>
            )}
          </div>
          <Button size="sm" variant="outline" disabled={loading} onClick={() => refreshInspection(!secretsTouched)}>
            <Icon name="refresh" size={14} />
            {loading ? "检测中…" : "刷新状态"}
          </Button>
        </div>

        {inspection?.snapshot_path && (
          <CopyablePath
            label="迁移快照路径"
            value={inspection.snapshot_path}
            copied={copied === "migration-snapshot"}
            onCopy={() => copyPath("migration-snapshot", inspection.snapshot_path)}
          />
        )}

        {summary && (
          <div className="migration-kpi-grid">
            <div className="migration-kpi-item">
              <span>归档推文</span>
              <strong className={summary.tweet_count === 0 ? "migration-kpi-zero" : undefined}>
                {summary.tweet_count}
              </strong>
            </div>
            <div className="migration-kpi-item">
              <span>标签 / 规则</span>
              <strong
                className={
                  summary.tag_count === 0 && summary.auto_tag_rule_count === 0
                    ? "migration-kpi-zero"
                    : undefined
                }
              >
                {summary.tag_count} / {summary.auto_tag_rule_count}
              </strong>
            </div>
            <div className="migration-kpi-item">
              <span>Telegram 已发</span>
              <strong
                className={summary.telegram_delivery_count === 0 ? "migration-kpi-zero" : undefined}
              >
                {summary.telegram_delivery_count}
              </strong>
            </div>
            <div className="migration-kpi-item">
              <span>快照体积</span>
              <strong>{formatBytes(summary.size_bytes)}</strong>
            </div>
          </div>
        )}

        <div className="notification-toggle-list migration-toggle-list">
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
          <div className="notification-toggle-row">
            <div className="notification-toggle-copy">
              <strong>手动保存 / 导入时包含敏感凭据（Telegram Bot Token）</strong>
              <small><span className="telegram-risk-label">高风险：</span>仅在手动点击保存或导入时读写独立凭据文件，自动同步快照始终不包含凭据。</small>
            </div>
            <Toggle
              checked={includeSecrets}
              disabled={saving || importing || loading}
              onCheckedChange={(checked) => {
                setSecretsTouched(true);
                setIncludeSecrets(Boolean(checked));
              }}
              aria-label="手动保存或导入时包含敏感凭据"
            />
          </div>
        </div>

        {inspection?.status === "invalid" && inspection?.error && (
          <Alert message={`快照校验失败：${inspection.error}`} />
        )}
        {error && <Alert message={error} />}
        {message && <p className={statusMessageClass(message)} role="status">{message}</p>}

        <div className="config-card-footer">
          <span className="config-footer-note">主快照始终不含凭据；仅在开启上方开关后随手动操作读写。</span>
          <div className="config-footer-actions">
            <Button
              size="sm"
              variant={prioritizeImport ? "default" : "outline"}
              disabled={importing || saving || !summary}
              onClick={handleImport}
            >
              {importing ? "导入中…" : "从下载目录导入"}
            </Button>
            <Button
              size="sm"
              variant={prioritizeImport || isSyncedWithAutoSync ? "outline" : "default"}
              disabled={saving || importing}
              onClick={handleSave}
            >
              {saving ? "保存中…" : "立即保存到下载目录"}
            </Button>
          </div>
        </div>
      </div>
    </SettingsSection>
  );
}
