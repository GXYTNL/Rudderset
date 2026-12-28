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
import { FluentSelect } from "../components/FluentSelect";

interface Props {
  searchHistory: string[];
  initialQuery?: string;
  onNavigateSetting: (cat: SettingCategory, settingId: string) => void;
}

export const GlobalSearchView: React.FC<Props> = ({ searchHistory, initialQuery = "", onNavigateSetting }) => {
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
    <div className="page-stack">
      <div className="metric-card">
        <div className="toolbar-row">
          <input
            className="fluent-input"
            style={{ flex: "1 1 300px", fontSize: 13.5 }}
            placeholder="输入中文、英文、拼音（jiantieban）、首字母（rwldq / yyssms）或自然语言（屏幕太亮了 / 一键替代）..."
            value={text}
            onChange={(e) => setText(e.target.value)}
          />
          <FluentSelect
            className="fluent-select"
            ariaLabel="实现状态筛选"
            value={status}
            onChange={(v) => setStatus(v as ImplementationStatus | "")}
            options={[
              { value: "", label: "全部实现状态" },
              { value: "NATIVE", label: "仅 NATIVE 原生" },
              { value: "APP_PREFERENCE", label: "仅 APP 应用偏好" },
              { value: "MANAGED", label: "仅 MANAGED 受控" },
              { value: "URI", label: "仅 URI 跳转" },
              { value: "READ_ONLY", label: "仅 READ_ONLY 只读" },
              { value: "UNSUPPORTED", label: "仅 UNSUPPORTED" },
            ]}
          />
          <FluentSelect
            className="fluent-select"
            ariaLabel="风险级别筛选"
            value={maxRisk}
            onChange={(v) => setMaxRisk(v as RiskLevel | "")}
            options={[
              { value: "", label: "全部风险级别" },
              { value: "LOW", label: "仅 LOW 低风险" },
              { value: "MEDIUM", label: "MEDIUM 及以下" },
              { value: "HIGH", label: "HIGH 及以下" },
            ]}
          />
          <span className="kbd-chip">
            离线耗时 {(elapsedUs / 1000).toFixed(2)} ms · 命中 {hits.length} 项
          </span>
        </div>

        <div className="search-chip-row">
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
                className="tab-pill search-chip"
                onClick={() => setText(chip)}
              >
                {chip}
              </button>
            ))}
        </div>
      </div>

      {hits.length === 0 && (
        <div className="metric-card empty-state-card">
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
                  <span className="search-hit-match">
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
              <div className="setting-control">
                <button
                  className="btn btn-primary"
                  onClick={() => onNavigateSetting(hit.item.category, hit.item.id)}
                >
                  前往配置 →
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};
