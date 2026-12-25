import React, { useEffect, useState } from "react";
import { api } from "../api/client";
import {
  formatSettingValue,
  type ImplementationStatus,
  RiskLevel,
  SearchHit,
  SettingCategory,
} from "../types";
import { needsAdminPermission, statusBadgeMeta } from "../uiPrefs";

interface Props {
  searchHistory: string[];
  onNavigateSetting: (cat: SettingCategory, settingId: string) => void;
}

export const GlobalSearchView: React.FC<Props> = ({ searchHistory, onNavigateSetting }) => {
  const [text, setText] = useState("");
  const [status, setStatus] = useState<ImplementationStatus | "">("");
  const [maxRisk, setMaxRisk] = useState<RiskLevel | "">("");
  const [hits, setHits] = useState<SearchHit[]>([]);
  const [elapsedUs, setElapsedUs] = useState(0);
  const [searched, setSearched] = useState(false);
  const [searchError, setSearchError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    api
      .searchSettings({
        text,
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
  }, [text, status, maxRisk]);

  return (
    <div>
      <div className="metric-card" style={{ marginBottom: 16 }}>
        <div style={{ display: "flex", gap: 10, flexWrap: "wrap", alignItems: "center" }}>
          <input
            className="fluent-input"
            style={{ flex: "1 1 320px", fontSize: 14, padding: "10px 14px" }}
            placeholder="输入中文、英文、拼音（jiantieban）、首字母（rwldq / yyssms）或自然语言（屏幕太亮了 / 一键替代）..."
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
          <select
            className="fluent-select"
            value={status}
            onChange={(e) => setStatus(e.target.value as ImplementationStatus | "")}
          >
            <option value="">全部实现状态</option>
            <option value="NATIVE">仅 NATIVE 原生</option>
            <option value="APP_PREFERENCE">仅 APP 应用偏好</option>
            <option value="MANAGED">仅 MANAGED 受控</option>
            <option value="URI">仅 URI 跳转</option>
            <option value="READ_ONLY">仅 READ_ONLY 只读</option>
            <option value="UNSUPPORTED">仅 UNSUPPORTED</option>
          </select>
          <select
            className="fluent-select"
            value={maxRisk}
            onChange={(e) => setMaxRisk(e.target.value as RiskLevel | "")}
          >
            <option value="">全部风险级别</option>
            <option value="LOW">仅 LOW 低风险</option>
            <option value="MEDIUM">MEDIUM 及以下</option>
            <option value="HIGH">HIGH 及以下</option>
          </select>
          <span className="kbd-chip">
            离线耗时 {(elapsedUs / 1000).toFixed(2)} ms · 命中 {hits.length} 项
          </span>
        </div>

        <div style={{ display: "flex", gap: 6, flexWrap: "wrap", marginTop: 10 }}>
          {[
            "深色模式",
            "一键替代",
            "合盖不休眠",
            "改 DNS",
            "永久暂停更新",
            "rwldq",
            "屏幕太亮了想护眼",
            "游戏模式",
            ...searchHistory,
          ]
            .filter((v, i, arr) => arr.indexOf(v) === i)
            .slice(0, 8)
            .map((chip) => (
              <button
                key={chip}
                className="tab-pill"
                style={{ padding: "4px 10px", fontSize: 12 }}
                onClick={() => setText(chip)}
              >
                {chip}
              </button>
            ))}
        </div>
      </div>

      {hits.length === 0 && (
        <div className="metric-card" style={{ textAlign: "center", padding: 28, color: "var(--text-secondary)" }}>
          {searchError
            ? `搜索失败：${searchError}`
            : searched
              ? "没有匹配的设置项。可尝试其他关键词、拼音或首字母，或切换到高级模式查看高级设置。"
              : "正在搜索…"}
        </div>
      )}
      <div className="settings-list search-results-list">
        {hits.map((hit) => {
          const badge = statusBadgeMeta(hit.item.status);
          const isAdmin = needsAdminPermission(hit.item.permission_scope);
          return (
            <div key={hit.item.id} className="setting-card search-hit-card">
              <div className="setting-info">
                <div className="setting-title-row">
                  <span className="setting-title">{hit.item.title_zh}</span>
                  <span className={"badge " + badge.cls}>{badge.label}</span>
                  <span className={"badge risk-" + hit.item.risk_level.toLowerCase()}>
                    {hit.item.risk_level}
                  </span>
                  {isAdmin && <span className="badge badge-admin">需管理员</span>}
                  {hit.requires_restart && <span className="tag warn">可能需重启</span>}
                  <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                    {hit.item.subcategory_zh} · 匹配：{hit.matched_by.join(", ")} (score {hit.score})
                  </span>
                </div>
                <div className="setting-desc">
                  {hit.item.description_zh}
                  <div className="search-hit-live">
                    当前：{hit.current_value ? formatSettingValue(hit.current_value) : "—"}
                    {hit.value_source_hint_zh ? " · " + hit.value_source_hint_zh : ""}
                  </div>
                </div>
              </div>
              <button
                className="btn btn-primary"
                onClick={() => onNavigateSetting(hit.item.category, hit.item.id)}
              >
                前往配置 →
              </button>
            </div>
          );
        })}
      </div>
    </div>
  );
};
