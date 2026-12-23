import type { ReactElement } from "react";
import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card } from "./ui/card";
import Icon from "./icon.tsx";
import { formatTime } from "../pages/shared.tsx";
import type { ReconcileIssueType } from "../lib/reconcile-api.ts";
import type { ReconcileReport, ReconcileRunSummary } from "../types/generated/index.ts";

type CountField =
  | "missing_count"
  | "partial_count"
  | "duplicate_count"
  | "orphan_count"
  | "missing_local_count";

interface KpiDef {
  key: ReconcileIssueType;
  label: string;
  tone: "red" | "amber";
  field: CountField;
}

const KPI_DEFS: readonly KpiDef[] = [
  { key: "missing", label: "漏传", tone: "red", field: "missing_count" },
  { key: "partial_album", label: "残缺相册", tone: "amber", field: "partial_count" },
  { key: "duplicate", label: "重复上传", tone: "amber", field: "duplicate_count" },
  { key: "orphan_remote", label: "远端孤儿", tone: "amber", field: "orphan_count" },
  { key: "missing_local", label: "本地巡检", tone: "red", field: "missing_local_count" },
];

interface MetaStatItemProps {
  label: string;
  value?: number | null;
}

function MetaStatItem({ label, value }: MetaStatItemProps): ReactElement {
  const num = Number(value ?? 0);
  const isZero = Number.isFinite(num) && num === 0;
  return (
    <span className="reconcile-meta-item">
      <span className="reconcile-meta-label">{label}</span>
      <strong className={`reconcile-meta-value ${isZero ? "reconcile-meta-value-zero" : ""}`}>
        {value ?? 0}
      </strong>
    </span>
  );
}

export interface ReconcileSummaryBarProps {
  activeReport: ReconcileReport | null;
  activeRunSummary: ReconcileRunSummary | null;
  runs: readonly ReconcileRunSummary[];
  selectedRunId: number | null;
  onSelectRun: (runId: number) => void;
  activeTab: string;
  onSelectTab: (tab: ReconcileIssueType) => void;
  isDryRun: boolean;
  busy: boolean;
  onPromoteDryRun: () => void;
}

export default function ReconcileSummaryBar({
  activeReport,
  activeRunSummary,
  runs,
  selectedRunId,
  onSelectRun,
  activeTab,
  onSelectTab,
  isDryRun,
  busy,
  onPromoteDryRun,
}: ReconcileSummaryBarProps): ReactElement {
  const counts: Record<CountField, number> = activeReport || activeRunSummary || {
    missing_count: 0,
    partial_count: 0,
    duplicate_count: 0,
    orphan_count: 0,
    missing_local_count: 0,
  };

  return (
    <section className="reconcile-summary-section" aria-label="对账体检总览">
      {isDryRun && (
        <div className="reconcile-preview-banner" role="status">
          <div className="reconcile-banner-copy">
            <Badge variant="warning">预览模式 · 未写入数据库</Badge>
            <span>当前展示为 Dry Run 预检结果，账本与问题记录均未落库。</span>
          </div>
          <Button size="sm" onClick={onPromoteDryRun} disabled={busy}>
            <Icon name="check" size={14} />
            直接以此文件正式执行
          </Button>
        </div>
      )}

      <Card className="reconcile-kpi-strip">
        <div className="reconcile-kpi-grid" role="group" aria-label="按差异类型筛选">
          {KPI_DEFS.map((item) => {
            const value = Number(counts[item.field] ?? 0);
            const isSelected = activeTab === item.key;
            const toneClass = value > 0 ? `metric-${item.tone}` : "";
            return (
              <button
                key={item.key}
                type="button"
                aria-pressed={isSelected}
                className={`reconcile-kpi-cell ${toneClass} ${value === 0 ? "reconcile-kpi-zero" : ""} ${isSelected ? "reconcile-kpi-cell-active" : ""}`}
                onClick={() => onSelectTab(item.key)}
              >
                <span className="batch-kpi-label">
                  <i className="kpi-dot" aria-hidden="true" />
                  <span>{item.label}</span>
                </span>
                <strong>{value}</strong>
                <small>{isSelected ? "当前已选" : value === 0 ? "无异常" : "点击筛选明细"}</small>
              </button>
            );
          })}
        </div>
      </Card>

      <div className="reconcile-meta-strip">
        <div className="reconcile-meta-stats">
          {activeReport ? (
            <>
              <MetaStatItem label="远端扫描消息" value={activeReport.remote_messages_scanned ?? 0} />
              <MetaStatItem label="回填历史推文" value={activeReport.legacy_tweets_backfilled ?? 0} />
              <MetaStatItem label="新入账投递" value={activeReport.deliveries_backfilled ?? 0} />
              <MetaStatItem label="标记远端已删" value={activeReport.deliveries_marked_deleted ?? 0} />
            </>
          ) : activeRunSummary ? (
            <>
              <span className="reconcile-meta-item">
                <span className="reconcile-meta-label">批次</span>
                <strong className="reconcile-meta-value">#{activeRunSummary.id}</strong>
              </span>
              <span className="reconcile-meta-item">
                <span className="reconcile-meta-label">来源</span>
                <strong className="reconcile-meta-value">{activeRunSummary.source_label || "result.json"}</strong>
              </span>
              <span className="reconcile-meta-item">
                <span className="reconcile-meta-label">执行时间</span>
                <strong className="reconcile-meta-value">{formatTime(activeRunSummary.created_at)}</strong>
              </span>
            </>
          ) : (
            <span className="reconcile-meta-label">尚无对账批次记录，请先导入 result.json 执行首次体检。</span>
          )}
        </div>

        <div className="reconcile-run-picker">
          <label htmlFor="reconcile-run-select">历史批次</label>
          <select
            id="reconcile-run-select"
            value={selectedRunId ?? ""}
            onChange={(e) => {
              const id = Number(e.target.value);
              if (Number.isFinite(id) && id > 0) onSelectRun(id);
            }}
            disabled={busy || !runs || runs.length === 0}
          >
            {(!runs || runs.length === 0) && <option value="">暂无历史批次</option>}
            {(runs || []).map((run) => (
              <option key={run.id} value={run.id}>
                #{run.id} · {formatTime(run.created_at)} ({run.source_label || "result.json"})
              </option>
            ))}
          </select>
        </div>
      </div>
    </section>
  );
}
