import React, { useEffect, useState } from "react";
import { api } from "../api/client";
import {
  formatCurrentValueFor,
  type ImplementationStatus,
  RiskLevel,
  SearchHit,
  SettingCategory,
} from "../types";
import { needsAdminPermission, statusBadgeMeta } from "../uiPrefs";
import { FluentSelect } from "../components/FluentSelect";
import { isEnglishUi, tx, txBackend, locTitle, locSubcategory, locDescription, locVisibleDescription, locSourceHint } from "../locale";
import { riskLabel } from "../userFacingText";
import { isWifiPayload } from "../wifiDisplay";

interface Props {
  searchHistory: string[];
  initialQuery?: string;
  onNavigateSetting: (cat: SettingCategory, settingId: string) => void;
  /** Advanced mode may append the read-back source to the current-value line. */
  advanced?: boolean;
}

const SUGGESTIONS = [
  "深色模式",
  "一键替代",
  "合盖不休眠",
  "改 DNS",
  "永久暂停更新",
  "rwldq",
  "屏幕太亮了想护眼",
  "游戏模式",
];

export const GlobalSearchView: React.FC<Props> = ({ searchHistory, initialQuery = "", onNavigateSetting, advanced = false }) => {
  const [text, setText] = useState(initialQuery);
  useEffect(() => {
    if (initialQuery) setText(initialQuery);
  }, [initialQuery]);
  const [status, setStatus] = useState<ImplementationStatus | "">("");
  const [maxRisk, setMaxRisk] = useState<RiskLevel | "">("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [elapsedUs, setElapsedUs] = useState(0);
  const [searched, setSearched] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);
  const [showDiag, setShowDiag] = useState(false);
  const query = text.trim();
  const isEmptyQuery = query.length === 0;

  useEffect(() => {
    if (isEmptyQuery) {
      setHits([]);
      setElapsedUs(0);
      setSearched(false);
      setSearchError(null);
      return;
    }
    let cancelled = false;
    api
      .searchSettings({
        text: query,
        status: status || null,
        max_risk: maxRisk || null,
        limit: 60,
      })
      .then((res) => {
        if (!cancelled) {
          setHits(res.hits);
          setElapsedUs(res.elapsed_us);
          setSearched(true);
          setSearchError(null);
        }
      })
      .catch((e) => {
        if (!cancelled) {
          setSearched(true);
          setSearchError(e instanceof Error ? e.message : String(e));
        }
      });
    return () => {
      cancelled = true;
    };
  }, [query, status, maxRisk, isEmptyQuery]);

  const chips = [...SUGGESTIONS, ...searchHistory]
    .filter((v, i, arr) => arr.indexOf(v) === i)
    .slice(0, 10);

  return (
    <div className="page-stack">
      <div className="metric-card">
        <div className="toolbar-row">
          <input
            className="fluent-input"
            style={{ flex: "1 1 300px", fontSize: 13.5 }}
            placeholder={tx("输入中文、英文、拼音（jiantieban）、首字母（rwldq / yyssms）或自然语言（屏幕太亮了 / 一键替代）...")}
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
          <FluentSelect
            className="fluent-select"
            ariaLabel={tx("实现状态筛选")}
            value={status}
            onChange={(v) => setStatus(v as ImplementationStatus | "")}
            options={[
              { value: "", label: tx("全部实现状态") },
              { value: "NATIVE", label: tx("仅 NATIVE 原生") },
              { value: "APP_PREFERENCE", label: tx("仅 APP 应用偏好") },
              { value: "MANAGED", label: tx("仅 MANAGED 受控") },
              { value: "URI", label: tx("仅 URI 跳转") },
              { value: "READ_ONLY", label: tx("仅 READ_ONLY 只读") },
              { value: "UNSUPPORTED", label: tx("仅 UNSUPPORTED") },
            ]}
          />
          <FluentSelect
            className="fluent-select"
            ariaLabel={tx("风险级别筛选")}
            value={maxRisk}
            onChange={(v) => setMaxRisk(v as RiskLevel | "")}
            options={[
              { value: "", label: tx("全部风险级别") },
              { value: "LOW", label: tx("仅 LOW 低风险") },
              { value: "MEDIUM", label: tx("MEDIUM 及以下") },
              { value: "HIGH", label: tx("HIGH 及以下") },
            ]}
          />
          {!isEmptyQuery && (
            <span className="kbd-chip">
              {tx("离线耗时 ")}{(elapsedUs / 1000).toFixed(2)}  {tx("ms · 命中")} {hits.length} {tx(" 项")}
            </span>
          )}
        </div>

        {isEmptyQuery ? (
          <>
            <div className="section-header" style={{ marginTop: 12 }}>
              <h3>{tx("推荐搜索")}</h3>
            </div>
            <div className="search-chip-row">
              {SUGGESTIONS.map((chip) => (
                <button key={chip} className="tab-pill search-chip" onClick={() => setText(chip)}>
                  {tx(chip)}
                </button>
              ))}
            </div>
            {searchHistory.length > 0 && (
              <>
                <div className="section-header" style={{ marginTop: 8 }}>
                  <h3>{tx("最近使用")}</h3>
                </div>
                <div className="search-chip-row">
                  {searchHistory.slice(0, 8).map((chip) => (
                    <button key={chip} className="tab-pill search-chip" onClick={() => setText(chip)}>
                      {tx(chip)}
                    </button>
                  ))}
                </div>
              </>
            )}
          </>
        ) : (
          <div className="search-chip-row">
            {chips.map((chip) => (
              <button key={chip} className="tab-pill search-chip" onClick={() => setText(chip)}>
                {tx(chip)}
              </button>
            ))}
          </div>
        )}
      </div>

      {isEmptyQuery ? null : hits.length === 0 ? (
        <div className="metric-card empty-state-card">
          {searchError
            ? `${tx("搜索失败：")}${txBackend(searchError ?? "")}`
            : searched
              ? tx("没有匹配的设置项。可尝试其他关键词、拼音或首字母，或切换到高级模式查看高级设置。")
              : tx("正在搜索…")}
        </div>
      ) : (
        <div className="settings-list search-results-list">
          {hits.map((hit) => {
            const badge = statusBadgeMeta(hit.item.status);
            const isAdmin = needsAdminPermission(hit.item.permission_scope);
            return (
              <div key={hit.item.id} className="setting-card search-hit-card">
                <div className="setting-info">
                  <div className="setting-title-row">
                    <span className="setting-title">{locTitle(hit.item)}</span>
                    <span className={"badge " + badge.cls}>{badge.label}</span>
                    <span className={"badge risk-" + hit.item.risk_level.toLowerCase()}>
                      {riskLabel(hit.item.risk_level, isEnglishUi())}
                    </span>
                    {isAdmin && <span className="badge badge-admin">{tx("需管理员")}</span>}
                    {hit.requires_restart && <span className="tag warn">{tx("可能需重启")}</span>}
                    <span className="search-hit-match">{locSubcategory(hit.item)}</span>
                  </div>
                  <div className="setting-desc">
                    {locVisibleDescription(hit.item, advanced)}
                    <div className="search-hit-live">
                      {tx("当前：")}{hit.current_value ? formatCurrentValueFor(hit.item, hit.current_value) : "—"}
                      {advanced && hit.value_source_hint_zh ? " · " + locSourceHint(hit.value_source_hint_zh) : ""}
                    </div>
                    {((!advanced && (hit.value_source_hint_zh || locVisibleDescription(hit.item, false) !== locDescription(hit.item))) ||
                        (hit.current_value?.type === "string" && isWifiPayload(hit.current_value.value))) ? (
                      <details className="setting-details search-hit-details">
                        <summary>{tx("详情")}</summary>
                        <div className="setting-details-body">
                          {hit.current_value?.type === "string" && isWifiPayload(hit.current_value.value) ? (
                            <div className="setting-details-row">
                              <span className="setting-details-label">{tx("原始值")}</span>
                              <code style={{ overflowWrap: "anywhere" }}>{hit.current_value.value}</code>
                              <button type="button" className="btn btn-sm" onClick={() => {
                                if (hit.current_value?.type === "string") void navigator.clipboard?.writeText(hit.current_value.value);
                              }}>{tx("复制")}</button>
                            </div>
                          ) : null}
                          {locVisibleDescription(hit.item, false) !== locDescription(hit.item) ? (
                            <div className="setting-details-row">
                              <span className="setting-details-label">{tx("原始说明")}</span>
                              <span>{locDescription(hit.item)}</span>
                            </div>
                          ) : null}
                          {hit.value_source_hint_zh ? (
                            <div className="setting-details-row">
                              <span className="setting-details-label">{tx("回读来源")}</span>
                              <span>{locSourceHint(hit.value_source_hint_zh)}</span>
                            </div>
                          ) : null}
                        </div>
                      </details>
                    ) : null}
                  </div>
                </div>
                <div className="setting-control">
                  <button
                    className="btn btn-primary"
                    onClick={() => onNavigateSetting(hit.item.category, hit.item.id)}
                  >
                    {tx("前往配置 →")}
                  </button>
                </div>
              </div>
            );
          })}
          <details className="metric-card" style={{ marginTop: 8 }} open={showDiag} onToggle={(e) => setShowDiag((e.target as HTMLDetailsElement).open)}>
            <summary style={{ cursor: "pointer", fontWeight: 600 }}>{tx("检索诊断")}</summary>
            <div style={{ marginTop: 8, fontSize: 12.5, color: "var(--text-secondary)" }}>
              {tx("离线耗时 ")}{(elapsedUs / 1000).toFixed(2)} {tx("ms · 命中")} {hits.length} {tx(" 项")}
              <div className="settings-list" style={{ marginTop: 8 }}>
                {hits.slice(0, 20).map((hit) => (
                  <div key={"diag-" + hit.item.id} style={{ padding: "4px 0" }}>
                    {locTitle(hit.item)} — {tx("匹配：")}{hit.matched_by.join(", ")} (score {hit.score})
                  </div>
                ))}
              </div>
            </div>
          </details>
        </div>
      )}
    </div>
  );
};
