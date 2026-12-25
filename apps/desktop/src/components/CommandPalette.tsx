import React, { useEffect, useState } from "react";
import { api } from "../api/client";
import { formatSettingValue, type SearchHit, type SettingCategory } from "../types";
import { IconSearch } from "./Icons";

interface Props {
  open: boolean;
  searchHistory: string[];
  onClose: () => void;
  onSelectSetting: (cat: SettingCategory, settingId: string) => void;
}

export const CommandPalette: React.FC<Props> = ({
  open,
  searchHistory,
  onClose,
  onSelectSetting,
}) => {
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [elapsedUs, setElapsedUs] = useState<number>(0);

  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    api
      .searchSettings({ text: query, limit: 12 })
      .then((res) => {
        if (!cancelled) {
          setHits(res.hits);
          setElapsedUs(res.elapsed_us);
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [open, query]);

  if (!open) return null;

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-panel" style={{ maxWidth: 680 }} onClick={(e) => e.stopPropagation()}>
        <div style={{ display: "flex", alignItems: "center", gap: 10, borderBottom: "1px solid var(--border-subtle)", paddingBottom: 12, marginBottom: 12 }}>
          <IconSearch size={18} />
          <input
            autoFocus
            className="fluent-input"
            style={{ flex: 1, border: "none", background: "transparent", fontSize: 15, padding: 4 }}
            placeholder="搜索任何设置：支持中文、英文、全拼、首字母（如 rwldq / yyssms / 屏幕太亮）..."
            value={query}
            onChange={(e) => setQuery(e.target.value)}
          />
          <span className="kbd-chip">{(elapsedUs / 1000).toFixed(2)} ms</span>
          <button className="btn btn-ghost" onClick={onClose}>Esc</button>
        </div>

        {query.trim() === "" && searchHistory.length > 0 && (
          <div style={{ display: "flex", gap: 6, flexWrap: "wrap", marginBottom: 12 }}>
            {searchHistory.map((h) => (
              <button key={h} className="tab-pill" style={{ padding: "4px 10px", fontSize: 12 }} onClick={() => setQuery(h)}>
                {h}
              </button>
            ))}
          </div>
        )}

        <div style={{ display: "flex", flexDirection: "column", gap: 6, maxHeight: 420, overflowY: "auto" }}>
          {hits.map((hit) => (
            <button
              key={hit.item.id}
              className="setting-card"
              style={{ textAlign: "left", padding: "11px 14px", cursor: "pointer" }}
              onClick={() => {
                onSelectSetting(hit.item.category, hit.item.id);
                onClose();
              }}
            >
              <div style={{ flex: 1 }}>
                <div style={{ display: "flex", alignItems: "center", gap: 8 }}>
                  <span style={{ fontWeight: 600, fontSize: 14 }}>{hit.item.title_zh}</span>
                  <span className="badge badge-managed" style={{ fontSize: 10.5 }}>{hit.item.status}</span>
                  <span className={`badge risk-${hit.item.risk_level.toLowerCase()}`} style={{ fontSize: 10.5 }}>
                    {hit.item.risk_level}
                  </span>
                </div>
                <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 3 }}>
                  {hit.item.description_zh}
                </div>
                <div style={{ fontSize: 12, color: "var(--accent)", marginTop: 4, fontWeight: 600 }}>
                  当前：{hit.current_value ? formatSettingValue(hit.current_value) : "—"}
                  {hit.requires_restart ? " · 可能需重启" : ""}
                  {hit.value_source_hint_zh ? ` · ${hit.value_source_hint_zh}` : ""}
                </div>
              </div>
              <span style={{ fontSize: 11.5, color: "var(--text-muted)" }}>
                {hit.item.subcategory_zh} →
              </span>
            </button>
          ))}
          {hits.length === 0 && (
            <div style={{ textAlign: "center", padding: 28, color: "var(--text-muted)", fontSize: 13 }}>
              未找到匹配设置项，可尝试切换至「高级模式」或使用中文/拼音首字母搜索。
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
