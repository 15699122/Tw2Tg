import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card } from "./ui/card";
import Icon from "./icon.jsx";
import { formatTime } from "../pages/shared.jsx";

const KPI_DEFS = [
  { key: "missing", label: "漏传", icon: "download", accent: "red", field: "missing_count" },
  { key: "partial_album", label: "残缺相册", icon: "library", accent: "warning", field: "partial_count" },
  { key: "duplicate", label: "重复上传", icon: "copy", accent: "warning", field: "duplicate_count" },
  { key: "orphan_remote", label: "远端孤儿", icon: "info", accent: "default", field: "orphan_count" },
  { key: "missing_local", label: "本地巡检", icon: "folder", accent: "red", field: "missing_local_count" },
];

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
}) {
  const counts = activeReport || activeRunSummary || {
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

      <div className="reconcile-kpi-grid">
        {KPI_DEFS.map((item) => {
          const value = Number(counts[item.field] ?? 0);
          const isSelected = activeTab === item.key;
          return (
            <button
              key={item.key}
              type="button"
              className={`reconcile-kpi-btn ${isSelected ? "reconcile-kpi-btn-active" : ""}`}
              onClick={() => onSelectTab(item.key)}
            >
              <Card
                className={`metric-card metric-${item.accent} ${value === 0 ? "metric-zero" : ""}`}
              >
                <div className="metric-top">
                  <span>{item.label}</span>
                  <span className="metric-icon">
                    <Icon name={item.icon} size={15} />
                  </span>
                </div>
                <strong>{value}</strong>
                <small>{value === 0 ? "无异常" : "点击筛选明细"}</small>
              </Card>
            </button>
          );
        })}
      </div>

      <div className="reconcile-meta-strip">
        <div className="reconcile-meta-stats">
          {activeReport ? (
            <>
              <span>远端扫描消息：<strong>{activeReport.remote_messages_scanned ?? 0}</strong></span>
              <span>回填历史推文：<strong>{activeReport.legacy_tweets_backfilled ?? 0}</strong></span>
              <span>新入账投递：<strong>{activeReport.deliveries_backfilled ?? 0}</strong></span>
              <span>标记远端已删：<strong>{activeReport.deliveries_marked_deleted ?? 0}</strong></span>
            </>
          ) : activeRunSummary ? (
            <>
              <span>批次 #{activeRunSummary.id}</span>
              <span>来源：<strong>{activeRunSummary.source_label || "result.json"}</strong></span>
              <span>执行时间：<strong>{formatTime(activeRunSummary.created_at)}</strong></span>
            </>
          ) : (
            <span>尚无对账批次记录，请先导入 result.json 执行首次体检。</span>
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
