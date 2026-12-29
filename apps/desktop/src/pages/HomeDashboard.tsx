import React from "react";
import type {
  AppStateSnapshot,
  OperationHistoryEntry,
  SettingCategory,
  SettingDetail,
  SettingValue,
  SystemOverview,
} from "../types";
import { formatHistoryChangeValue, isEntryRestorable } from "../uiPrefs";
import { SettingCard } from "../components/SettingCard";
import { tx, txBackend, locTitleById, locCategoryTitle, locCategoryDescription } from "../locale";

interface Props {
  appState: AppStateSnapshot;
  overview: SystemOverview | null;
  quickSettings: SettingDetail[];
  recentHistory: OperationHistoryEntry[];
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
  onNavigate: (view: string) => void;
  onOneClickReplace: (enableAll: boolean) => void;
  onCreateSnapshot: () => void;
}

function cpuCoreLabel(overview: SystemOverview): string {
  const threads = overview.cpu_threads ?? 0;
  if (threads > overview.cpu_cores) {
    return `${overview.cpu_cores}${tx(" 核 ")}${threads}${tx(" 线程处理器")}`;
  }
  return `${overview.cpu_cores}${tx(" 核处理器")}`;
}

export const HomeDashboard: React.FC<Props> = ({
  appState,
  overview,
  quickSettings,
  recentHistory,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
  onNavigate,
  onOneClickReplace,
  onCreateSnapshot,
}) => {
  const integ = appState.integration_status;
  const integrated =
    integ.win_i_hotkey_enabled && integ.protocol_registered && integ.auto_start_tray && integ.start_menu_pinned;
  const totals = appState.categories.reduce(
    (acc, c) => ({
      total: acc.total + c.total_count,
      native: acc.native + c.native_count,
      managed: acc.managed + c.managed_count,
      readonly: acc.readonly + c.read_only_count,
      uri: acc.uri + c.uri_count,
    }),
    { total: 0, native: 0, managed: 0, readonly: 0, uri: 0 }
  );

  return (
    <div className="page-stack">
      {/* Hero Banner */}
      <div className="hero-banner">
        <div className="hero-banner-main">
          <div className="hero-badges">
            <span className="badge badge-native">{tx("修改前预览，失败可恢复")}</span>
            <span className="badge badge-managed">
              {integrated ? tx("已启用快捷集成入口（Win+I / 协议 / 托盘 / 开始菜单）") : tx("快捷集成入口未全部启用")}
            </span>
          </div>
          <h2>{tx("欢迎使用 Rudderset")}</h2>
          <p>
            {tx("比 Windows 原生设置更容易找到功能，比传统优化软件更安全、透明、")}<span className="nowrap-phrase">{tx("可恢复。")}</span>
            {overview
              ? `${tx(" 当前主机：")}${overview.hostname} · ${overview.os_name} · ${cpuCoreLabel(overview)}。`
              : ""}
          </p>
        </div>
        <div className="hero-actions">
          <button
            className="btn btn-primary btn-confirm"
            onClick={() => onOneClickReplace(!integrated)}
          >
            {integrated ? tx("一键还原 Win11 默认设置") : tx("一键替代 Win11 设置")}
          </button>
          <button className="btn" onClick={() => onNavigate("cat:integration_center")}>
            {tx("进入替代集成中心 →")}</button>
        </div>
      </div>

      {/* Live Telemetry Metrics */}
      {overview && (
        <div className="stats-grid">
          <div className="metric-card kpi-card">
            <div className="metric-label">{tx("处理器负载 (CPU)")}</div>
            <div className="metric-value">{overview.cpu_usage_percent.toFixed(1)}%</div>
            <div className="metric-sub" title={overview.cpu_brand}>{overview.cpu_brand}</div>
            <div className="kpi-card-footer">
              <div className="progress-track">
                <div className="progress-fill" style={{ width: `${Math.min(100, overview.cpu_usage_percent)}%` }} />
              </div>
            </div>
          </div>

          <div className="metric-card kpi-card">
            <div className="metric-label">{tx("内存使用 (RAM)")}</div>
            <div className="metric-value">{overview.memory_usage_percent.toFixed(1)}%</div>
            <div className="metric-sub">
              {(overview.memory_used_mb / 1024).toFixed(1)} GB / {(overview.memory_total_mb / 1024).toFixed(1)} GB
            </div>
            <div className="kpi-card-footer">
              <div className="progress-track">
                <div className="progress-fill" style={{ width: `${Math.min(100, overview.memory_usage_percent)}%` }} />
              </div>
            </div>
          </div>

          <div className="metric-card kpi-card">
            <div className="metric-label">{tx("配置快照与恢复保护")}</div>
            <div className="metric-value">{appState.snapshot_count}  {tx("份")}</div>
            <div className="metric-sub">{tx("SHA-256 完整性校验已开启")}</div>
            <div className="kpi-card-footer">
              <button className="btn btn-sm" onClick={onCreateSnapshot}>
                {tx("立即创建基线快照")}</button>
            </div>
          </div>

          <div className="metric-card kpi-card">
            <div className="metric-label">{tx("安全与审计状态")}</div>
            <div className="metric-value">{appState.audit_count}  {tx("条记录")}</div>
            <div className="metric-sub">
              {txBackend(overview.security_health.defender_status)}  {tx("· 防火墙：")}{txBackend(overview.security_health.firewall_status)}
            </div>
            <div className="metric-sub">
              UAC: {txBackend(overview.security_health.uac_level)} · {overview.is_elevated ? tx("管理员权限") : tx("标准用户")}
            </div>
            <div className="kpi-card-footer">
              <button className="btn btn-sm" onClick={() => onNavigate("audit")}>
                {tx("查看完整审计日志 →")}</button>
            </div>
          </div>
        </div>
      )}

      {!overview && (
        <div className="metric-card" style={{ color: "var(--text-secondary)", fontSize: 13 }}>
          {tx("系统概览信息尚未加载或读取失败。稍后会自动重试，也可以重新打开本页。")}</div>
      )}

      {/* Quick Settings */}
      <div>
        <div className="section-header" style={{ marginTop: 4 }}>
          <h3>{tx("高频快捷开关（经过完整安全工作流与回读验证）")}</h3>
          <button className="btn btn-sm" onClick={() => onNavigate("search")}>
            {tx("全局智能搜索 (Ctrl+K)")}</button>
        </div>
        {quickSettings.length === 0 && (
          <div className="metric-card" style={{ color: "var(--text-secondary)", fontSize: 13 }}>
            {tx("暂无可显示的快捷开关。")}</div>
        )}
        <div className="settings-list">
          {quickSettings.map((detail) => (
            <SettingCard
              key={detail.item.id}
              detail={detail}
              onProposeChange={onProposeChange}
              onOpenUri={onOpenUri}
              onToggleFavorite={onToggleFavorite}
            />
          ))}
        </div>
      </div>

      {/* Recent Operation History */}
      <div>
        <div className="section-header" style={{ marginTop: 4 }}>
          <h3>{tx("最近操作记录（可随时一键恢复）")}</h3>
          <button className="btn btn-sm" onClick={() => onNavigate("history")}>
            {tx("查看全部操作历史 →")}</button>
        </div>
        {recentHistory.length === 0 ? (
          <div className="metric-card">
            <div style={{ fontSize: 13, color: "var(--text-secondary)" }}>
              {tx("暂无变更记录。修改任意设置后，这里会展示变更前后值并支持从「操作历史」一键恢复。")}</div>
          </div>
        ) : (
          <div className="recent-history-grid">
            {recentHistory.slice(0, 4).map((e) => (
              <button
                key={e.id}
                type="button"
                className="metric-card recent-history-item"
                onClick={() => onNavigate("history")}
              >
                <div style={{ display: "flex", justifyContent: "space-between", gap: 8, alignItems: "center" }}>
                  <span style={{ fontWeight: 600, fontSize: 13 }}>{locTitleById(e.setting_id, e.title_zh)}</span>
                  <span className={isEntryRestorable(e) ? "tag tag-ok" : "tag"}>
                    {e.rolled_back ? tx("已回滚") : isEntryRestorable(e) ? tx("可恢复") : tx("仅记录")}
                  </span>
                </div>
                <div style={{ fontSize: 12, color: "var(--text-secondary)", marginTop: 6 }}>
                  {formatHistoryChangeValue(e.previous_value, e.setting_id, "before")} → {formatHistoryChangeValue(e.new_value, e.setting_id, "after")}
                </div>
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Category Overview Cards */}
      <div>
        <div className="section-header" style={{ marginTop: 4 }}>
          <h3>
            {tx("全部 Windows 11 设置分类")}<span className="advanced-count">
              {tx("共 ")}{totals.total}  {tx("项 ·")} {totals.native} Native · {totals.managed} Managed · {totals.readonly} ReadOnly · {totals.uri} URI
            </span>
          </h3>
        </div>
        <div className="two-col-grid">
          {appState.categories
            .filter((c) => c.category !== "advanced_management" && c.category !== "integration_center")
            .map((cat) => (
              <button
                key={cat.id}
                className="metric-card category-overview-card"
                onClick={() => onNavigate(`cat:${cat.category as SettingCategory}`)}
              >
                <div className="category-overview-head">
                  <span className="category-overview-title">{locCategoryTitle(cat)}</span>
                  <span className="badge badge-native">
                    {cat.native_count + cat.managed_count} {tx(" 原生/受控")}{(cat.app_preference_count ?? 0) > 0 ? ` · ${cat.app_preference_count}${tx(" 应用偏好")}` : ""}
                  </span>
                </div>
                <div className="category-overview-desc">{locCategoryDescription(cat)}</div>
                <div className="category-overview-foot">
                  {tx("共 ")}{cat.total_count}  {tx("项 ·")} {cat.uri_count}  {tx("项 URI 跳转 ·")} {cat.read_only_count} {tx(" 项只读")}</div>
              </button>
            ))}
        </div>
      </div>
    </div>
  );
};
