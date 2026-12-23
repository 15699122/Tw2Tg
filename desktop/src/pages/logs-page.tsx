import { useEffect, useMemo, useRef, useState } from "react";
import type { ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Toggle } from "../components/ui/toggle.tsx";
import Icon from "../components/icon.tsx";
import { Button } from "../components/ui/button";
import { Card, CardContent } from "../components/ui/card";
import { PageHeader, Alert } from "./shared.tsx";
import {
  DEFAULT_LOG_LINE_LIMIT,
  LOG_LEVEL_OPTIONS,
  displayLogLevel,
  effectiveLevelChanged,
  filterLogEntries,
  parseLogEntries,
} from "../lib/log-lines.ts";

export interface LogsPageProps {
  loggingLevel?: string | null;
}

export default function LogsPage({ loggingLevel }: LogsPageProps): ReactElement {
  const [lines, setLines] = useState<string[]>([]);
  // 显示过滤器从后端 effective level 起步，而不是写死 `info`。
  //
  // 预发布渠道的 effective level 是 `debug`，写死 `info` 会让页面把后端刚写出
  // 的模块诊断全部藏起来，用户以为没有日志，实际日志文件里有。
  const [level, setLevel] = useState<string>(() => displayLogLevel(loggingLevel));
  const [query, setQuery] = useState("");
  const [follow, setFollow] = useState(true);
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(true);
  const viewportRef = useRef<HTMLDivElement | null>(null);
  const knownLevelRef = useRef<string>(displayLogLevel(loggingLevel));

  // 后端等级真正变化时（设置页保存、重启后生效）才重新同步过滤器。
  // 用户在本页手动选择的等级不随后端轮询被反复覆盖。
  useEffect(() => {
    const next = displayLogLevel(loggingLevel);
    if (!effectiveLevelChanged(knownLevelRef.current, next)) return;
    knownLevelRef.current = next;
    setLevel(next);
  }, [loggingLevel]);

  const loadLogs = (): Promise<void> =>
    invoke<string[]>("read_application_logs", { limit: DEFAULT_LOG_LINE_LIMIT })
      .then((next) => {
        setLines(Array.isArray(next) ? next : []);
        setError("");
      })
      .catch((reason: unknown) => {
        const message = String(reason || "");
        if (!message.includes("no application log file exists")) {
          setError(`运行日志读取失败：${message}`);
        }
      })
      .finally(() => setLoading(false));

  useEffect(() => {
    void loadLogs();
    const timer = window.setInterval(() => {
      void loadLogs();
    }, 1000);
    return () => window.clearInterval(timer);
  }, []);

  const entries = useMemo(() => {
    const filtered = filterLogEntries(parseLogEntries(lines), level);
    const normalizedQuery = query.trim().toLowerCase();
    return normalizedQuery
      ? filtered.filter((entry) => entry.raw.toLowerCase().includes(normalizedQuery))
      : filtered;
  }, [lines, level, query]);

  useEffect(() => {
    if (follow && viewportRef.current) {
      viewportRef.current.scrollTop = viewportRef.current.scrollHeight;
    }
  }, [entries, follow]);

  const copyLogs = (): void => {
    const text = entries.map((entry) => entry.raw).join("\n");
    if (text) invoke("copy_text_to_clipboard", { text }).catch(() => {});
  };

  const handleScroll = (): void => {
    const element = viewportRef.current;
    if (!element) return;
    const pinned = element.scrollHeight - element.scrollTop - element.clientHeight <= 32;
    setFollow(pinned);
  };

  return (
    <>
      <PageHeader
        eyebrow="XARCHIVE / RUNTIME LOG"
        title="运行日志"
        description="实时查看应用、数据库、Sidecar 和下载流程的诊断信息。"
        action={
          <div className="topbar-actions">
            <Button variant="outline" size="sm" onClick={() => void loadLogs()}>
              <Icon name="refresh" size={14} />刷新
            </Button>
            <Button variant="outline" size="sm" onClick={copyLogs} disabled={!entries.length}>
              <Icon name="copy" size={14} />复制可见日志
            </Button>
            <Button variant="outline" size="sm" onClick={() => invoke("open_log_folder").catch(() => {})}>
              <Icon name="folder" size={14} />打开日志目录
            </Button>
          </div>
        }
      />
      {error && <Alert message={error} />}
      <Card className="logs-panel logs-page-panel">
        <CardContent>
          <div className="logs-toolbar">
            <label htmlFor="log-level">最低等级</label>
            <select id="log-level" value={level} onChange={(event) => setLevel(event.target.value)}>
              {LOG_LEVEL_OPTIONS.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
            <label className="logs-search-label" htmlFor="log-search">搜索</label>
            <div className="logs-search-field">
              <Icon name="search" size={14} />
              <input
                className="logs-search-input"
                id="log-search"
                value={query}
                onChange={(event) => setQuery(event.target.value)}
                placeholder="搜索日志内容"
              />
            </div>
            <Toggle className="logs-follow" checked={follow} onCheckedChange={setFollow}>
              自动跟随
            </Toggle>
          </div>
          <div
            className="log-viewport"
            ref={viewportRef}
            onScroll={handleScroll}
            role="log"
            aria-live="polite"
            aria-label="运行日志内容"
          >
            {loading ? (
              <p className="log-empty">正在加载日志…</p>
            ) : entries.length ? (
              entries.map((entry) => (
                <div
                  className={`log-line log-level-${entry.level || "unknown"}`}
                  key={`${entry.index}-${entry.raw}`}
                >
                  {entry.raw}
                </div>
              ))
            ) : (
              <p className="log-empty">暂无匹配的日志记录。</p>
            )}
          </div>
          {!follow && (
            <Button
              className="logs-bottom-button"
              size="sm"
              onClick={() => {
                setFollow(true);
                if (viewportRef.current) {
                  viewportRef.current.scrollTop = viewportRef.current.scrollHeight;
                }
              }}
            >
              回到底部
            </Button>
          )}
        </CardContent>
      </Card>
    </>
  );
}
