import React, { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Badge } from "./ui/badge";
import { Button } from "./ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "./ui/card";

const RULE_KINDS = [
  { key: "username", label: "作者 @用户名", placeholder: "例如 alice 或 @alice" },
  { key: "text_contains", label: "正文包含", placeholder: "例如 release（不区分大小写）" },
  { key: "text_regex", label: "正文正则", placeholder: "例如 launch\\s+202\\d" },
  { key: "media_type", label: "媒体类型", placeholder: "photo / video / animated_gif" },
];

function formatKindLabel(kind) {
  return RULE_KINDS.find((item) => item.key === kind)?.label || kind;
}

export default function AutoTagRulesPanel({ rules, onRefresh, onMessage, onClose }) {
  const [kind, setKind] = useState("username");
  const [pattern, setPattern] = useState("");
  const [tag, setTag] = useState("");
  const [busy, setBusy] = useState(false);
  const [previewCount, setPreviewCount] = useState(null);

  const selectedMeta = RULE_KINDS.find((item) => item.key === kind) || RULE_KINDS[0];

  const handleAdd = async (event) => {
    event.preventDefault();
    if (!pattern.trim() || !tag.trim()) return;
    setBusy(true);
    setPreviewCount(null);
    try {
      await invoke("add_auto_tag_rule", { kind, pattern: pattern.trim(), tag: tag.trim() });
      setPattern("");
      setTag("");
      await onRefresh();
      onMessage("已新增自动标签规则。");
    } catch (reason) {
      onMessage(`新增规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handlePreview = async () => {
    if (!pattern.trim()) return;
    setBusy(true);
    try {
      const count = await invoke("preview_auto_tag_rule", { kind, pattern: pattern.trim() });
      setPreviewCount(count);
    } catch (reason) {
      onMessage(`规则预览失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleToggle = async (rule) => {
    setBusy(true);
    try {
      await invoke("set_auto_tag_rule_enabled", { id: rule.id, enabled: !rule.enabled });
      await onRefresh();
    } catch (reason) {
      onMessage(`更新规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleDelete = async (rule) => {
    setBusy(true);
    try {
      await invoke("delete_auto_tag_rule", { id: rule.id });
      await onRefresh();
    } catch (reason) {
      onMessage(`删除规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  const handleReapply = async () => {
    setBusy(true);
    try {
      const report = await invoke("reapply_auto_tag_rules");
      await onRefresh(true);
      onMessage(
        `规则重应用完成：扫描 ${report.scanned} 条，命中 ${report.matched} 条，新增打标 ${report.attached} 次。`,
      );
    } catch (reason) {
      onMessage(`重应用规则失败：${String(reason)}`);
    } finally {
      setBusy(false);
    }
  };

  return (
    <Card className="library-rules-card">
      <CardHeader>
        <div className="library-detail-header">
          <div>
            <CardTitle>自动标签规则</CardTitle>
            <CardDescription>
              归档落盘时自动按规则打标；也可一键重应用到历史已归档推文。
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
      </CardContent>
    </Card>
  );
}
