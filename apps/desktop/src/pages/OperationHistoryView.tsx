import React from "react";
import type { OperationHistoryEntry, SettingValue } from "../types";

function fmtValue(v: SettingValue): string {
  if (!v || typeof v !== "object") return String(v);
  if ("type" in v) {
    const t = (v as { type: string; value?: unknown }).type;
    const val = (v as { type: string; value?: unknown }).value;
    if (t === "bool") return val ? "开启" : "关闭";
    if (t === "none") return "未设置";
    return String(val ?? "");
  }
  return JSON.stringify(v);
}

function fmtTime(iso: string): string {
  try {
    return new Date(iso).toLocaleString("zh-CN", { hour12: false });
  } catch {
    return iso;
  }
}

interface Props {
  entries: OperationHistoryEntry[];
  onRestore: (id: string) => void;
}

export const OperationHistoryView: React.FC<Props> = ({ entries, onRestore }) => {
  return (
    <div className="page-stack">
      <div className="page-header">
        <div>
          <h1>操作历史</h1>
          <p className="page-sub">
            每一次设置变更都会单独记录变更前/后的值。误操作时可一键恢复到变更前状态（经安全确认流程）。
          </p>
        </div>
      </div>

      {entries.length === 0 ? (
        <div className="empty-state">还没有可恢复的操作记录。修改任意设置后会出现在这里。</div>
      ) : (
        <div className="history-list">
          {entries.map((e) => (
            <div className="history-card" key={e.id}>
              <div className="history-card-main">
                <div className="history-title">{e.title_zh}</div>
                <div className="history-meta">
                  <span>{fmtTime(e.timestamp)}</span>
                  <span className={"risk-pill risk-" + e.risk_level.toLowerCase()}>{e.risk_level}</span>
                  {e.restored_from_history ? <span className="tag">来自历史恢复</span> : null}
                  {e.rolled_back ? <span className="tag warn">已回滚</span> : null}
                </div>
                <div className="history-diff">
                  <span className="diff-before">{fmtValue(e.previous_value)}</span>
                  <span className="diff-arrow">→</span>
                  <span className="diff-after">{fmtValue(e.new_value)}</span>
                </div>
                <div className="history-details">{e.details_zh}</div>
                <div className="history-id">{e.setting_id}</div>
              </div>
              <div className="history-actions">
                {e.restore_available === false ? (
                  <span className="badge badge-readonly" title={e.restore_unavailable_reason_zh ?? "此操作无法从历史恢复"}>
                    无法恢复
                  </span>
                ) : (
                  <button
                    className="btn btn-secondary"
                    disabled={e.rolled_back || !e.success}
                    onClick={() => onRestore(e.id)}
                    title="恢复到变更前的值"
                  >
                    恢复此项
                  </button>
                )}
                {e.restore_available === false && e.restore_unavailable_reason_zh ? (
                  <div className="history-details">{e.restore_unavailable_reason_zh}</div>
                ) : null}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};
