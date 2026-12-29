import React, { useMemo, useState } from "react";
import type { OperationHistoryEntry } from "../types";
import {
  filterOperationHistory,
  formatHistoryChangeValue,
  isEntryRestorable,
  type HistoryFilterStatus,
} from "../uiPrefs";
import { tx, txBackend, locTitleById, isEnglishUi } from "../locale";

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

const STATUS_TABS: Array<{ id: HistoryFilterStatus; label: string }> = [
  { id: "all", label: "全部" },
  { id: "restorable", label: "可一键恢复" },
  { id: "rolled_back", label: "已回滚" },
  { id: "failed", label: "执行失败" },
];

export const OperationHistoryView: React.FC<Props> = ({ entries, onRestore }) => {
  const [query, setQuery] = useState("");
  const [onlyRestorable, setOnlyRestorable] = useState(false);
  const [status, setStatus] = useState<HistoryFilterStatus>("all");

  const filtered = useMemo(
    () => filterOperationHistory(entries, { query, onlyRestorable, status }),
    [entries, query, onlyRestorable, status]
  );

  const hasActiveFilters = query.trim().length > 0 || onlyRestorable || status !== "all";

  return (
    <div className="page-stack">
      <div className="metric-card">
        <p style={{ fontSize: 12.5, color: "var(--text-secondary)", marginBottom: 12, lineHeight: 1.5 }}>
          {tx("每一次设置变更都会单独记录变更前/后的值。误操作时可一键恢复到变更前状态（经安全确认流程）。")}</p>
        <div className="history-toolbar">
        <input
          className="fluent-input"
          style={{ flex: "1 1 240px" }}
          placeholder={tx("按名称、设置 ID、变更前/后的值筛选…")}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
        <div className="history-status-pills" role="group" aria-label={tx("按恢复状态筛选")}>
          {STATUS_TABS.map((tab) => (
            <button
              key={tab.id}
              type="button"
              className={"btn btn-sm " + (status === tab.id ? "btn-primary" : "")}
              onClick={() => setStatus(tab.id)}
            >
              {tx(tab.label)}
            </button>
          ))}
        </div>
        <label className="history-filter-toggle">
          <input
            type="checkbox"
            checked={onlyRestorable}
            onChange={(e) => setOnlyRestorable(e.target.checked)}
          />
          {tx("仅显示可恢复")}</label>
        {hasActiveFilters && (
          <button
            type="button"
            className="btn btn-sm"
            onClick={() => {
              setQuery("");
              setOnlyRestorable(false);
              setStatus("all");
            }}
          >
            {tx("清除筛选")}</button>
        )}
        <span className="kbd-chip">
          {filtered.length}/{entries.length}
        </span>
        </div>
      </div>

      {entries.length === 0 ? (
        <div className="empty-state">{tx("还没有操作记录。修改任意设置后会出现在这里；可恢复项可一键还原变更前的值。")}</div>
      ) : filtered.length === 0 ? (
        <div className="empty-state">{tx("没有符合筛选条件的记录。")}</div>
      ) : (
        <div className="history-list">
          {filtered.map((e) => {
            const canRestore = isEntryRestorable(e);
            return (
              <div className="history-card" key={e.id}>
                <div className="history-card-main">
                  <div className="history-title">{locTitleById(e.setting_id, e.title_zh)}</div>
                  <div className="history-meta">
                    <span>{fmtTime(e.timestamp)}</span>
                    <span className={"risk-pill risk-" + e.risk_level.toLowerCase()}>{e.risk_level}</span>
                    {!e.success ? <span className="tag warn">{tx("执行失败")}</span> : null}
                    {e.restored_from_history ? <span className="tag">{tx("来自历史恢复")}</span> : null}
                    {e.rolled_back ? <span className="tag warn">{tx("已回滚")}</span> : null}
                    {canRestore ? <span className="tag tag-ok">{tx("可恢复")}</span> : null}
                  </div>
                  <div className="history-diff">
                    <span className="diff-label">{tx("变更前")}</span>
                    <span className="diff-before">{formatHistoryChangeValue(e.previous_value, e.setting_id, "before")}</span>
                    <span className="diff-arrow">→</span>
                    <span className="diff-label">{tx("变更后")}</span>
                    <span className="diff-after">{formatHistoryChangeValue(e.new_value, e.setting_id, "after")}</span>
                  </div>
                  <div className="history-details">
                    {e.setting_id === "network.wifi_uri"
                      ? (isEnglishUi()
                          ? formatHistoryChangeValue(e.previous_value, e.setting_id, "before") + " → " + formatHistoryChangeValue(e.new_value, e.setting_id, "after")
                          : "已从 " + formatHistoryChangeValue(e.previous_value, e.setting_id, "before") + " 变更为 " + formatHistoryChangeValue(e.new_value, e.setting_id, "after"))
                      : txBackend(e.details_zh)}
                  </div>
                  <div className="history-id">{e.setting_id}</div>
                </div>
                <div className="history-actions">
                  {e.restore_available === false ? (
                    <span className="badge badge-readonly" title={e.restore_unavailable_reason_zh ? txBackend(e.restore_unavailable_reason_zh) : tx("此操作无法从历史恢复")}>
                      {tx("无法恢复")}</span>
                  ) : (
                    <button
                      className="btn btn-secondary"
                      disabled={!canRestore}
                      onClick={() => onRestore(e.id)}
                      title={
                        e.rolled_back
                          ? tx("该记录已回滚")
                          : !e.success
                            ? tx("未成功执行的操作无需恢复")
                            : tx("恢复到变更前的值")
                      }
                    >
                      {e.rolled_back ? tx("已恢复") : tx("恢复此项")}
                    </button>
                  )}
                  {e.restore_available === false && e.restore_unavailable_reason_zh ? (
                    <div className="history-details">{txBackend(e.restore_unavailable_reason_zh)}</div>
                  ) : null}
                </div>
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
};
