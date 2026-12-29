import React, { useEffect, useState } from "react";
import { api } from "../api/client";
import { formatCurrentValueFor, type SearchHit, type SettingCategory } from "../types";
import { needsAdminPermission, statusBadgeMeta } from "../uiPrefs";
import { IconSearch } from "./Icons";
import { isEnglishUi, tx, locTitle, locSubcategory, locDescription, locVisibleDescription, locSourceHint } from "../locale";
import { riskLabel } from "../userFacingText";

interface Props {
  open: boolean;
  searchHistory: string[];
  onClose: () => void;
  onSelectSetting: (cat: SettingCategory, settingId: string) => void;
  advanced?: boolean;
}

export const CommandPalette: React.FC<Props> = ({
  open,
  searchHistory,
  onClose,
  onSelectSetting,
  advanced = false,
}) => {
  const [query, setQuery] = useState("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [elapsedUs, setElapsedUs] = useState<number>(0);
  const [selectedIdx, setSelectedIdx] = useState(0);

  useEffect(() => {
    if (!open) return;
    let cancelled = false;
    api
      .searchSettings({ text: query, limit: 12 })
      .then((res) => {
        if (!cancelled) {
          setHits(res.hits);
          setElapsedUs(res.elapsed_us);
          setSelectedIdx(0);
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [open, query]);

  if (!open) return null;

  const handleKeyDown = (e: React.KeyboardEvent<HTMLInputElement>) => {
    if (hits.length === 0) return;
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setSelectedIdx((i) => (i + 1) % hits.length);
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setSelectedIdx((i) => (i - 1 + hits.length) % hits.length);
    } else if (e.key === "Enter") {
      e.preventDefault();
      const chosen = hits[selectedIdx] ?? hits[0];
      if (chosen) {
        onSelectSetting(chosen.item.category, chosen.item.id);
        onClose();
      }
    }
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div className="modal-panel" style={{ maxWidth: 680 }} onClick={(e) => e.stopPropagation()}>
        <div style={{ display: "flex", alignItems: "center", gap: 10, borderBottom: "1px solid var(--border-subtle)", paddingBottom: 12, marginBottom: 12 }}>
          <IconSearch size={18} />
          <input
            autoFocus
            className="fluent-input"
            style={{ flex: 1, border: "none", background: "transparent", fontSize: 15, padding: 4 }}
            placeholder={tx("搜索任何设置：支持中文、英文、全拼、首字母（↑↓ 选择，Enter 直达）...")}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={handleKeyDown}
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
          {hits.map((hit, idx) => {
            const badge = statusBadgeMeta(hit.item.status);
            const isAdmin = needsAdminPermission(hit.item.permission_scope);
            return (
              <button
                key={hit.item.id}
                className={"setting-card " + (idx === selectedIdx ? "command-hit-selected" : "")}
                style={{ textAlign: "left", padding: "11px 14px", cursor: "pointer" }}
                onMouseEnter={() => setSelectedIdx(idx)}
                onClick={() => {
                  onSelectSetting(hit.item.category, hit.item.id);
                  onClose();
                }}
              >
                <div className="command-hit-main">
                  <div className="command-hit-head">
                  <div className="command-hit-title-row">
                    <span className="command-hit-title">{locTitle(hit.item)}</span>
                    <span className={"badge " + badge.cls} style={{ fontSize: 10.5 }}>{badge.label}</span>
                    <span className={"badge risk-" + hit.item.risk_level.toLowerCase()} style={{ fontSize: 10.5 }}>
                      {riskLabel(hit.item.risk_level, isEnglishUi())}
                    </span>
                    {isAdmin && (
                      <span className="badge badge-admin" style={{ fontSize: 10.5 }}>
                        {tx("需管理员")}</span>
                    )}
                  </div>
                  <span className="command-hit-go">
                    {locSubcategory(hit.item)} →
                  </span>
                  </div>
                  <div className="command-hit-desc">
                    {locVisibleDescription(hit.item, advanced)}
                  </div>
                  <div className="search-hit-live">
                    {tx("当前：")}{hit.current_value ? formatCurrentValueFor(hit.item, hit.current_value) : "—"}
                    {hit.requires_restart ? tx(" · 可能需重启") : ""}
                    {advanced && hit.value_source_hint_zh ? " · " + locSourceHint(hit.value_source_hint_zh) : ""}
                  </div>
                </div>
              </button>
            );
          })}
          {hits.length === 0 && (
            <div style={{ textAlign: "center", padding: 28, color: "var(--text-muted)", fontSize: 13 }}>
              {tx("未找到匹配设置项，可尝试切换至「高级模式」或使用中文/拼音首字母搜索。")}</div>
          )}
        </div>
      </div>
    </div>
  );
};
