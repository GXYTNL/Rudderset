import React from "react";
import type { IntegrationStatus, SettingDetail, SettingValue } from "../types";
import { SettingCard } from "../components/SettingCard";
import { tx, txBackend, isEnglishUi } from "../locale";

interface Props {
  status: IntegrationStatus;
  details: SettingDetail[];
  onOneClickReplace: (enableAll: boolean) => void;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
}

export const IntegrationCenter: React.FC<Props> = ({
  status,
  details,
  onOneClickReplace,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
}) => {
  const allEnabled =
    status.win_i_hotkey_enabled &&
    status.protocol_registered &&
    status.auto_start_tray &&
    status.start_menu_pinned;

  return (
    <div className="page-stack">
      <div className="hero-banner">
        <div className="hero-banner-main">
          <div className="hero-badges">
            <span className="badge badge-native">{tx("修改前预览，失败可恢复")}</span>
            <span className="badge badge-managed">
              {tx("SystemSettings.exe 状态：")}{status.system_settings_intact ? tx("完好无损") : tx("已变更")}
            </span>
          </div>
          <h2>{tx("一键替代 Windows 11 原生设置中心")}</h2>
          <p>{!isEnglishUi() && status.explanation_zh.endsWith("一键还原默认。") ? <>{txBackend(status.explanation_zh.slice(0, -"一键还原默认。".length))}<span className="nowrap-phrase">{tx("一键还原默认。")}</span></> : txBackend(status.explanation_zh)}</p>
        </div>
        <div className="hero-actions">
          <button
            className="btn btn-primary btn-confirm"
            disabled={allEnabled}
            onClick={() => onOneClickReplace(true)}
          >
            {allEnabled ? tx("已全部启用替代方案") : tx("一键启用完整替代方案")}
          </button>
          <button className="btn" onClick={() => onOneClickReplace(false)}>
            {tx("一键还原默认 Windows 设置")}</button>
        </div>
      </div>

      <div className="stats-grid">
        <div className="metric-card kpi-card">
          <div className="metric-label">{tx("Win+I 快捷键")}</div>
          <div className="metric-value" style={{ fontSize: 19 }}>
            {status.win_i_hotkey_enabled ? tx("已接管") : tx("未接管")}
          </div>
          <div className="metric-sub">
            {status.win_i_hotkey_enabled
              ? tx("Win+I 会把 Rudderset 带到前台（仅在 Rudderset 运行期间）")
              : tx("开启“接管 Win+I”后，Win+I 会打开 Rudderset")}
          </div>
        </div>
        <div className="metric-card kpi-card">
          <div className="metric-label">{tx("rudderset:// 协议")}</div>
          <div className="metric-value" style={{ fontSize: 19 }}>
            {status.protocol_registered ? tx("已注册") : tx("未注册")}
          </div>
          <div className="metric-sub">HKCU\Software\Classes\rudderset</div>
        </div>
        <div className="metric-card kpi-card">
          <div className="metric-label">{tx("托盘驻留极速呼出")}</div>
          <div className="metric-value" style={{ fontSize: 19 }}>
            {status.auto_start_tray ? tx("已开启") : tx("未开启")}
          </div>
          <div className="metric-sub">{tx("登录后常驻托盘，Win+I 可直接打开")}</div>
        </div>
        <div className="metric-card kpi-card">
          <div className="metric-label">{tx("开始菜单快捷方式")}</div>
          <div className="metric-value" style={{ fontSize: 19 }}>
            {status.start_menu_pinned ? tx("已创建") : tx("未创建")}
          </div>
          <div className="metric-sub">{tx("随时一键清理，不留残留")}</div>
        </div>
      </div>

      <div>
        <div className="section-header" style={{ marginTop: 4 }}>
          <h3>{tx("分项精细控制（每项均支持独立开关、自动快照与回滚）")}</h3>
        </div>
        {details.length === 0 && (
          <div className="metric-card empty-state-card">
            {tx("尚未加载到替代集成的分项设置。")}</div>
        )}
        <div className="settings-list">
          {details.map((detail) => (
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
    </div>
  );
};
