import React, { useEffect, useState } from "react";
import { api } from "../api/client";
import { formatSettingValue, type ImplementationStatus,
  RiskLevel,
  SearchHit,
  SettingCategory, } from "../types";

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
        }
      })
      .catch(() => {});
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
          {["深色模式", "一键替代", "合盖不休眠", "改 DNS", "永久暂停更新", "rwldq", "屏幕太亮了想护眼", "游戏模式", ...searchHistory]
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

      <div className="settings-list">
        {hits.map((hit) => (
          <div key={hit.item.id} className="setting-card">
            <div className="setting-info">
              <div className="setting-title-row">
                <span className="setting-title">{hit.item.title_zh}</span>
                <span className="badge badge-managed">{hit.item.status}</span>
                <span className={`badge risk-${hit.item.risk_level.toLowerCase()}`}>{hit.item.risk_level}</span>
                <span style={{ fontSize: 11, color: "var(--text-muted)" }}>
                  匹配：{hit.matched_by.join(", ")} (score {hit.score})
                </span>
              </div>
              <div className="setting-desc">{hit.item.description_zh}
                  {hit.current_value ? (
                    <div style={{ marginTop: 4, color: "var(--accent)", fontWeight: 600 }}>
                      当前：{formatSettingValue(hit.current_value)}
                    </div>
                  ) : null}</div>
            </div>
            <button
              className="btn btn-primary"
              onClick={() => onNavigateSetting(hit.item.category, hit.item.id)}
            >
              前往配置 →
            </button>
          </div>
        ))}
      </div>
    </div>
  );
};
