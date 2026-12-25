import React, { useState } from "react";
import {
  formatSettingValue,
  type SettingDetail,
  type SettingValue,
} from "../types";
import { IconExternal, IconStar } from "./Icons";

interface Props {
  detail: SettingDetail;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
}

const statusLabel: Record<string, { text: string; cls: string }> = {
  NATIVE: { text: "NATIVE 原生", cls: "badge-native" },
  MANAGED: { text: "MANAGED 受控", cls: "badge-managed" },
  URI: { text: "URI 跳转原生设置", cls: "badge-uri" },
  READ_ONLY: { text: "READ ONLY 只读", cls: "badge-readonly" },
  UNSUPPORTED: { text: "UNSUPPORTED", cls: "badge-readonly" },
  PLANNED: { text: "PLANNED 规划中", cls: "badge-readonly" },
};

export const SettingCard: React.FC<Props> = ({
  detail,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
}) => {
  const { item, current_value, is_favorite } = detail;
  const [textDraft, setTextDraft] = useState(
    current_value.type === "string" ? current_value.value : ""
  );
  const st = statusLabel[item.status] ?? { text: item.status, cls: "badge-readonly" };

  return (
    <div className="setting-card">
      <div className="setting-info">
        <div className="setting-title-row">
          <span className="setting-title">{item.title_zh}</span>
          <span className={`badge ${st.cls}`}>{st.text}</span>
          <span className={`badge risk-${item.risk_level.toLowerCase()}`}>{item.risk_level}</span>
          {item.permission_scope === "ADMIN" && (
            <span className="badge badge-uri">需管理员</span>
          )}
          {item.recoverable && (
            <span className="badge" style={{ background: "var(--bg-input)", color: "var(--text-muted)" }}>
              可快照恢复
            </span>
          )}
          <button
            className="btn btn-ghost"
            title={is_favorite ? "取消收藏" : "收藏此设置"}
            style={{ color: is_favorite ? "#f7c948" : "var(--text-muted)", padding: "2px 5px" }}
            onClick={() => onToggleFavorite(item.id)}
          >
            <IconStar size={14} filled={is_favorite} />
          </button>
        </div>

        <div className="setting-desc">{item.description_zh}</div>
        <div className="setting-meta-row">
          {item.subcategory_zh ? <span className="meta-chip">{item.subcategory_zh}</span> : null}
          {item.value_source_hint_zh ? (
            <span className="meta-chip">来源：{item.value_source_hint_zh}</span>
          ) : null}
          {item.requires_restart ? <span className="meta-chip warn">可能需要重启/注销</span> : null}
          {item.policy_may_lock ? <span className="meta-chip">可能被策略锁定</span> : null}
        </div>

        <div className="setting-meta">
          <span>当前：{formatSettingValue(current_value)}</span>
          {item.registry_or_api_hint && (
            <span className="setting-hint" title={item.registry_or_api_hint}>
              {item.registry_or_api_hint}
            </span>
          )}
        </div>
      </div>

      <div className="setting-control">
        {item.control.kind === "toggle" && (
          <button
            className={`fluent-toggle ${current_value.type === "bool" && current_value.value ? "checked" : ""}`}
            aria-label={item.title_zh}
            onClick={() =>
              onProposeChange(item.id, {
                type: "bool",
                value: !(current_value.type === "bool" && current_value.value),
              })
            }
          />
        )}

        {item.control.kind === "select" && (
          <select
            className="fluent-select"
            value={current_value.type === "string" ? current_value.value : ""}
            onChange={(e) =>
              onProposeChange(item.id, { type: "string", value: e.target.value })
            }
          >
            {item.control.options.map((opt) => (
              <option key={opt.value} value={opt.value}>
                {opt.label_zh}
              </option>
            ))}
          </select>
        )}

        {item.control.kind === "range" && (
          <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <input
              type="range"
              min={item.control.min}
              max={item.control.max}
              step={item.control.step}
              value={current_value.type === "int" ? current_value.value : item.control.min}
              onChange={(e) =>
                onProposeChange(item.id, { type: "int", value: Number(e.target.value) })
              }
            />
            <span style={{ fontSize: 12.5, fontWeight: 600, minWidth: 42, textAlign: "right" }}>
              {current_value.type === "int" ? current_value.value : item.control.min}
              {item.control.unit}
            </span>
          </div>
        )}

        {item.control.kind === "text" && (
          <div style={{ display: "flex", gap: 6 }}>
            <input
              className="fluent-input"
              style={{ width: 175 }}
              placeholder={item.control.placeholder}
              value={textDraft}
              onChange={(e) => setTextDraft(e.target.value)}
            />
            <button
              className="btn btn-primary"
              onClick={() => onProposeChange(item.id, { type: "string", value: textDraft })}
            >
              应用
            </button>
          </div>
        )}

        {item.control.kind === "action" && (
          <button
            className="btn btn-primary"
            onClick={() =>
              onProposeChange(item.id, {
                type: "string",
                value: `executed_${Date.now()}`,
              })
            }
          >
            {item.control.action_label}
          </button>
        )}

        {item.control.kind === "uri_link" && item.ms_settings_uri && (
          <button className="btn" onClick={() => onOpenUri(item.ms_settings_uri!)}>
            <span>跳转到 Windows 设置</span>
            <IconExternal size={14} />
          </button>
        )}

        {item.control.kind === "read_only" && (
          <span className="badge badge-readonly">只读状态</span>
        )}
      </div>
    </div>
  );
};
