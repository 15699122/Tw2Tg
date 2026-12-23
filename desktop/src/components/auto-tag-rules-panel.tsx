import { useState } from "react";
import type { FormEvent, ReactElement } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";
import type {
  AutoTagApplyReport,
  AutoTagRule,
  TelegramTagSyncPreview,
  TelegramTagSyncReport,
  TelegramTagSyncRequest,
} from "../types/generated/index.ts";

interface RuleKindMeta {
  key: string;
  label: string;
  placeholder: string;
}

const RULE_KINDS: readonly RuleKindMeta[] = [
  { key: "username", label: "作者 @用户名", placeholder: "例如 alice 或 @alice" },
  { key: "text_contains", label: "正文包含", placeholder: "例如 release（不区分大小写）" },
  { key: "text_regex", label: "正文正则", placeholder: "例如 launch\\s+202\\d" },
  { key: "media_type", label: "媒体类型", placeholder: "photo / video / animated_gif" },
];

function formatKindLabel(kind: string): string {
  return RULE_KINDS.find((item) => item.key === kind)?.label || kind;
}

type RouteValidationResult =
  | { ok: false; error: string }
  | { ok: true; targetChatId: string | null; messageThreadId: number | null };

function validateRouteInput(chatIdRaw: string, threadIdRaw: string): RouteValidationResult {
  const chatId = chatIdRaw.trim();
  if (chatId) {
    if (chatId.length > 128 || /[\s\u0000-\u001f\u007f]/.test(chatId)) {
      return { ok: false, error: "目标 Chat ID 长度不得超过 128 且不能包含空白或控制字符。" };
    }
    const isNumeric = /^-?\d+$/.test(chatId);
    const isUsername = /^@[A-Za-z0-9_]+$/.test(chatId);
    if (!isNumeric && !isUsername) {
      return { ok: false, error: "目标 Chat ID 须为数字 ID 或 @username。" };
    }
  }
  const threadText = threadIdRaw.trim();
  let threadId: number | null = null;
  if (threadText) {
    if (!/^\d+$/.test(threadText) || Number(threadText) <= 0) {
      return { ok: false, error: "Topic ID 须为正整数。" };
    }
    threadId = Number(threadText);
  }
  return {
    ok: true,
    targetChatId: chatId || null,
    messageThreadId: threadId,
  };
}

export interface AutoTagRulesPanelProps {
  rules: readonly AutoTagRule[];
  onRefresh: (refreshLibrary?: boolean) => void | Promise<void>;
  onMessage: (message: string) => void;
  onClose: () => void;
}

export default function AutoTagRulesPanel({
  rules,
  onRefresh,
  onMessage,
  onClose,
}: AutoTagRulesPanelProps): ReactElement {
  const [kind, setKind] = useState("username");
  const [pattern, setPattern] = useState("");
  const [tag, setTag] = useState("");
  const [targetChatId, setTargetChatId] = useState("");
  const [messageThreadId, setMessageThreadId] = useState("");
  const [busy, setBusy] = useState(false);
  const [previewCount, setPreviewCount] = useState<number | null>(null);
  const [syncUsername, setSyncUsername] = useState("");
  const [syncBusy, setSyncBusy] = useState(false);
  const [syncPreview, setSyncPreview] = useState<TelegramTagSyncPreview | null>(null);

  const selectedMeta = RULE_KINDS.find((item) => item.key === kind) || RULE_KINDS[0];

  const handleAdd = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (!pattern.trim() || !tag.trim()) return;
    const route = validateRouteInput(targetChatId, messageThreadId);
    if (!route.ok) {
      onMessage(`新增规则失败：${route.error}`);
      return;
    }
    setBusy(true);
    setPreviewCount(null);
    try {
      await invoke("add_auto_tag_rule", {
        kind,
        pattern: pattern.trim(),
        tag: tag.trim(),
        targetChatId: route.targetChatId,
        messageThreadId: route.messageThreadId,
      });
      setPattern("");
      setTag("");
      setTargetChatId("");
      setMessageThreadId("");
      await onRefresh();
      onMessage("已新增自动标签规则。");
    } catch (reason: unknown) {
      onMessage(`新增规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handlePreview = async () => {
    if (!pattern.trim()) return;
    setBusy(true);
    try {
      const count = await invoke<number>("preview_auto_tag_rule", { kind, pattern: pattern.trim() });
      setPreviewCount(count);
    } catch (reason: unknown) {
      onMessage(`规则预览失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleToggle = async (rule: AutoTagRule) => {
    setBusy(true);
    try {
      await invoke("set_auto_tag_rule_enabled", { id: rule.id, enabled: !rule.enabled });
      await onRefresh();
    } catch (reason: unknown) {
      onMessage(`更新规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (rule: AutoTagRule) => {
    setBusy(true);
    try {
      await invoke("delete_auto_tag_rule", { id: rule.id });
      await onRefresh();
    } catch (reason: unknown) {
      onMessage(`删除规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleReapply = async () => {
    setBusy(true);
    try {
      const report = await invoke<AutoTagApplyReport>("reapply_auto_tag_rules");
      await onRefresh(true);
      onMessage(
        `规则重应用完成：扫描 ${report.scanned} 条，命中 ${report.matched} 条，新增打标 ${report.attached} 次。`,
      );
    } catch (reason: unknown) {
      onMessage(`重应用规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handlePreviewTelegramSync = async () => {
    setSyncBusy(true);
    try {
      const result = await invoke<TelegramTagSyncPreview>("preview_telegram_tag_sync", {
        username: syncUsername.trim() || null,
        onlyWithTags: true,
      });
      setSyncPreview(result);
    } catch (reason: unknown) {
      onMessage(`预览 Telegram 补标签失败：${String(reason)}`);
    } finally {
      setSyncBusy(false);
    }
  };

  const handleSyncTelegramTags = async () => {
    setSyncBusy(true);
    try {
      const request: TelegramTagSyncRequest = {
        username: syncUsername.trim() || null,
        only_with_tags: true,
        reapply_rules_first: true,
        force: false,
        limit: null,
      };
      const report = await invoke<TelegramTagSyncReport>("sync_telegram_tags", { request });
      await onRefresh(true);
      setSyncPreview(null);
      const parts = [
        `原地更新 ${report.updated} 条`,
        report.unchanged > 0 ? `内容无变化 ${report.unchanged} 条` : null,
        report.skipped_already_synced > 0 ? `已同步跳过 ${report.skipped_already_synced} 条` : null,
        report.failed > 0 ? `失败 ${report.failed} 条` : null,
        report.rate_limited
          ? `触发限流暂停${report.retry_after_seconds ? `（建议 ${report.retry_after_seconds}s 后继续）` : ""}`
          : null,
      ].filter(Boolean);
      onMessage(`Telegram 补标签完成：${parts.join("，")}。`);
    } catch (reason: unknown) {
      onMessage(`Telegram 补标签失败：${String(reason)}`);
    } finally {
      setSyncBusy(false);
    }
  };

  return (
    <Card className="library-rules-card">
      <CardHeader>
        <div className="library-detail-header">
          <div>
            <CardTitle>自动标签规则</CardTitle>
            <CardDescription>
              归档落盘与推送 Telegram 时自动按规则附加 <code>#</code> 标签；也可一键应用到历史归档或原地补写已发频道消息。
            </CardDescription>
          </div>
          <div className="library-inline-actions">
            <Button type="button" size="sm" onClick={handleReapply} disabled={busy}>
              一键应用到历史归档
            </Button>
            <Button type="button" size="sm" variant="ghost" onClick={onClose}>
              收起
            </Button>
          </div>
        </div>
      </CardHeader>
      <CardContent className="library-rules-body">
        <form onSubmit={handleAdd} className="library-rule-form">
          <select
            value={kind}
            onChange={(event) => {
              setKind(event.target.value);
              setPreviewCount(null);
            }}
            className="library-input"
            aria-label="规则条件类型"
          >
            {RULE_KINDS.map((option) => (
              <option key={option.key} value={option.key}>
                {option.label}
              </option>
            ))}
          </select>
          <input
            type="text"
            value={pattern}
            onChange={(event) => {
              setPattern(event.target.value);
              setPreviewCount(null);
            }}
            placeholder={selectedMeta.placeholder}
            className="library-input library-input-grow"
          />
          <input
            type="text"
            value={tag}
            onChange={(event) => setTag(event.target.value)}
            placeholder="附加标签名"
            className="library-input"
          />
          <input
            type="text"
            value={targetChatId}
            onChange={(event) => setTargetChatId(event.target.value)}
            placeholder="路由 Chat ID（可选）"
            className="library-input mono-input"
            aria-label="路由 Chat ID"
          />
          <input
            type="text"
            inputMode="numeric"
            value={messageThreadId}
            onChange={(event) => setMessageThreadId(event.target.value.replace(/[^\d]/g, ""))}
            placeholder="Topic ID（可选）"
            className="library-input mono-input"
            aria-label="路由 Topic ID"
          />
          <Button type="button" size="sm" variant="outline" onClick={handlePreview} disabled={busy || !pattern.trim()}>
            预览命中
          </Button>
          <Button type="submit" size="sm" disabled={busy || !pattern.trim() || !tag.trim()}>
            添加规则
          </Button>
        </form>
        {previewCount !== null && (
          <p className="library-muted-note">当前规则可命中 {previewCount} 条已归档推文。</p>
        )}
        {rules.length === 0 ? (
          <div className="batch-empty-inline">暂无自动标签规则。</div>
        ) : (
          <div className="library-rule-list">
            {rules.map((rule) => (
              <div key={rule.id} className="library-rule-row">
                <div className="library-rule-info">
                  <Badge variant={rule.enabled ? "success" : "secondary"}>
                    {rule.enabled ? "启用" : "停用"}
                  </Badge>
                  <Badge variant="outline">{formatKindLabel(rule.kind)}</Badge>
                  <code className="mono-inline">{rule.pattern}</code>
                  <span className="library-rule-arrow">→</span>
                  <Badge variant="secondary">#{rule.tag}</Badge>
                  {(rule.target_chat_id || rule.message_thread_id) && (
                    <Badge variant="outline">
                      路由: {rule.target_chat_id || "默认频道"}
                      {rule.message_thread_id ? ` / #${rule.message_thread_id}` : ""}
                    </Badge>
                  )}
                </div>
                <div className="library-inline-actions">
                  <Button type="button" size="sm" variant="outline" disabled={busy} onClick={() => handleToggle(rule)}>
                    {rule.enabled ? "停用" : "启用"}
                  </Button>
                  <Button type="button" size="sm" variant="ghost" disabled={busy} onClick={() => handleDelete(rule)}>
                    删除
                  </Button>
                </div>
              </div>
            ))}
          </div>
        )}

        <div className="library-tg-sync-box">
          <div className="library-tg-sync-head">
            <div>
              <strong>已发 Telegram 消息补标签</strong>
              <p className="library-muted-note">
                基于已核验的 <code>message_id</code> 原地更新频道文案，不重发媒体文件；新推送与补传消息已自动附带 <code>#</code> 标签。
              </p>
            </div>
          </div>
          <div className="library-rule-form">
            <input
              type="text"
              value={syncUsername}
              onChange={(event) => {
                setSyncUsername(event.target.value);
                setSyncPreview(null);
              }}
              placeholder="按博主 @用户名筛选（留空则同步全部带标签消息）"
              className="library-input library-input-grow"
              disabled={syncBusy}
            />
            <Button
              type="button"
              size="sm"
              variant="outline"
              onClick={handlePreviewTelegramSync}
              disabled={syncBusy}
            >
              {syncBusy ? "处理中…" : "预览待补消息"}
            </Button>
            <Button
              type="button"
              size="sm"
              onClick={handleSyncTelegramTags}
              disabled={syncBusy}
            >
              {syncBusy ? "正在同步…" : "同步补标签到 Telegram"}
            </Button>
          </div>
          {syncPreview && (
            <p className="library-muted-note">
              {syncPreview.configured_chat_id ? (
                <>
                  频道 <code>{syncPreview.configured_chat_id}</code>：共{" "}
                  <strong>{syncPreview.total_targets}</strong> 条已核验带标签消息，待补写{" "}
                  <strong>{syncPreview.pending_targets}</strong> 条，已是最新{" "}
                  <strong>{syncPreview.already_synced_targets}</strong> 条。
                  {syncPreview.legacy_unverified_count > 0 && (
                    <>
                      {" "}另有 <strong>{syncPreview.legacy_unverified_count}</strong> 条历史消息尚无{" "}
                      <code>message_id</code>，可先在「对账体检」导入 <code>result.json</code> 回填后再补标签。
                    </>
                  )}
                </>
              ) : (
                "尚未配置目标 Telegram Chat ID，请先前往 Telegram 页面完成配置。"
              )}
            </p>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
