import React, { useState } from "react";
import type {
  AdvancedSnapshot,
  AppMode,
  SettingDetail,
  SettingValue,
  SystemOverview,
} from "../types";
import { SettingCard } from "../components/SettingCard";

interface Props {
  appMode: AppMode;
  overview: SystemOverview | null;
  advanced: AdvancedSnapshot | null;
  policyDetails: SettingDetail[];
  onSwitchMode: (mode: AppMode) => void;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
}

type AdvTab = "monitor" | "startup" | "services" | "processes" | "apps" | "drivers" | "policies";

export const AdvancedManagement: React.FC<Props> = ({
  appMode,
  overview,
  advanced,
  policyDetails,
  onSwitchMode,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
}) => {
  const [tab, setTab] = useState<AdvTab>("monitor");

  return (
    <div>
      <div className="warning-box" style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 12 }}>
        <div>
          <strong>安全边界声明：</strong>当前为 <strong>{appMode === "ADVANCED" ? "高级模式 (Advanced)" : "标准模式 (Standard)"}</strong>。
          开启高级模式<strong>绝不会自动提升管理员权限</strong>，也<strong>不会跳过</strong>风险预览、快照与 CRITICAL 二次确认。
        </div>
        <button
          className="btn"
          style={{ flexShrink: 0 }}
          onClick={() => onSwitchMode(appMode === "ADVANCED" ? "STANDARD" : "ADVANCED")}
        >
          切换至{appMode === "ADVANCED" ? "标准模式" : "高级模式"}
        </button>
      </div>

      <div className="tabs-bar">
        {[
          ["monitor", "系统监控与磁盘网络"],
          ["startup", "开机启动项"],
          ["services", "Windows 服务"],
          ["processes", "实时进程"],
          ["apps", "已安装软件"],
          ["drivers", "系统驱动"],
          ["policies", "高级策略与演练"],
        ].map(([id, label]) => (
          <button
            key={id}
            className={`tab-pill ${tab === id ? "active" : ""}`}
            onClick={() => setTab(id as AdvTab)}
          >
            {label}
          </button>
        ))}
      </div>

      {tab === "monitor" && overview && (
        <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
          <div className="section-header" style={{ marginTop: 4 }}>
            <h3>磁盘存储卷</h3>
          </div>
          <table className="data-table">
            <thead>
              <tr><th>卷名</th><th>挂载点</th><th>文件系统</th><th>总容量</th><th>可用空间</th><th>使用率</th></tr>
            </thead>
            <tbody>
              {overview.disks.map((d, i) => (
                <tr key={i}>
                  <td>{d.name || "本地卷"}</td>
                  <td style={{ fontFamily: "var(--font-mono)" }}>{d.mount_point}</td>
                  <td>{d.file_system}</td>
                  <td>{d.total_gb} GB</td>
                  <td>{d.available_gb} GB</td>
                  <td>{d.used_percent.toFixed(1)}%</td>
                </tr>
              ))}
            </tbody>
          </table>

          <div className="section-header">
            <h3>网络适配器流量统计</h3>
          </div>
          <table className="data-table">
            <thead>
              <tr><th>接口名</th><th>MAC 地址</th><th>累计接收</th><th>累计发送</th></tr>
            </thead>
            <tbody>
              {overview.network_interfaces.map((n, i) => (
                <tr key={i}>
                  <td style={{ fontWeight: 600 }}>{n.name}</td>
                  <td style={{ fontFamily: "var(--font-mono)" }}>{n.mac_address}</td>
                  <td>{n.received_mb} MB</td>
                  <td>{n.transmitted_mb} MB</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}

      {tab === "startup" && advanced && (
        <table className="data-table">
          <thead>
            <tr><th>名称</th><th>发布者</th><th>影响</th><th>注册表位置</th><th>状态</th></tr>
          </thead>
          <tbody>
            {advanced.startups.map((s) => (
              <tr key={s.id}>
                <td style={{ fontWeight: 600 }}>{s.name}</td>
                <td>{s.publisher}</td>
                <td>{s.impact}</td>
                <td style={{ fontFamily: "var(--font-mono)", fontSize: 11.5 }}>{s.location}</td>
                <td>
                  <span className={`badge ${s.enabled ? "badge-native" : "badge-readonly"}`}>
                    {s.enabled ? "已启用" : "已禁用"}
                  </span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "services" && advanced && (
        <table className="data-table">
          <thead>
            <tr><th>服务名</th><th>显示名称</th><th>状态</th><th>启动类型</th><th>风险级别</th><th>说明</th></tr>
          </thead>
          <tbody>
            {advanced.services.map((s) => (
              <tr key={s.name}>
                <td style={{ fontFamily: "var(--font-mono)", fontWeight: 600 }}>{s.name}</td>
                <td>{s.display_name}</td>
                <td><span className="badge badge-native">{s.status}</span></td>
                <td>{s.start_type}</td>
                <td><span className={`badge risk-${s.risk_level.toLowerCase()}`}>{s.risk_level}</span></td>
                <td style={{ color: "var(--text-secondary)" }}>{s.description_zh}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "processes" && advanced && (
        <table className="data-table">
          <thead>
            <tr><th>PID</th><th>进程名称</th><th>CPU %</th><th>内存占用 (MB)</th><th>状态</th></tr>
          </thead>
          <tbody>
            {advanced.processes.map((p) => (
              <tr key={p.pid}>
                <td style={{ fontFamily: "var(--font-mono)" }}>{p.pid}</td>
                <td style={{ fontWeight: 600 }}>{p.name}</td>
                <td>{p.cpu_percent.toFixed(1)}%</td>
                <td>{p.memory_mb.toFixed(1)} MB</td>
                <td>{p.status}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "apps" && advanced && (
        <table className="data-table">
          <thead>
            <tr><th>软件名称</th><th>发布者</th><th>版本</th><th>安装日期</th><th>估算大小</th></tr>
          </thead>
          <tbody>
            {advanced.apps.map((a) => (
              <tr key={a.id}>
                <td style={{ fontWeight: 600 }}>{a.name}</td>
                <td>{a.publisher}</td>
                <td style={{ fontFamily: "var(--font-mono)" }}>{a.version}</td>
                <td>{a.install_date}</td>
                <td>{a.size_mb.toFixed(1)} MB</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "drivers" && advanced && (
        <table className="data-table">
          <thead>
            <tr><th>驱动模块</th><th>供应商</th><th>版本</th><th>类别</th><th>数字签名</th><th>状态</th></tr>
          </thead>
          <tbody>
            {advanced.drivers.map((d, idx) => (
              <tr key={idx}>
                <td style={{ fontFamily: "var(--font-mono)", fontWeight: 600 }}>{d.name}</td>
                <td>{d.provider}</td>
                <td style={{ fontFamily: "var(--font-mono)" }}>{d.version}</td>
                <td>{d.class_name}</td>
                <td><span className="badge badge-native">{d.signed ? "已签名" : "未签名"}</span></td>
                <td>{d.status}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}

      {tab === "policies" && (
        <div>
          <div className="metric-card" style={{ marginBottom: 14, display: "flex", justifyContent: "space-between", alignItems: "center", gap: 12 }}>
            <div>
              <div style={{ fontWeight: 700, fontSize: 14 }}>安全回滚引擎演练（无害测试）</div>
              <div style={{ fontSize: 12.5, color: "var(--text-secondary)", marginTop: 3 }}>
                触发一次受控的模拟写入校验失败，亲自验证 Rust 后端的 <code>ROLLBACK → VERIFY_ROLLBACK</code> 自动回滚保护流程。
              </div>
            </div>
            <button
              className="btn"
              onClick={() =>
                onProposeChange(
                  "personalization.app_theme",
                  { type: "bool", value: false },
                  true
                )
              }
            >
              演练故障自动回滚
            </button>
          </div>

          {appMode === "STANDARD" ? (
            <div className="metric-card" style={{ textAlign: "center", padding: 28 }}>
              <p style={{ color: "var(--text-secondary)", marginBottom: 12 }}>
                高级系统策略（如 UAC 级别、DNS 刷新、Explorer 重启）在标准模式下已隐藏以防止误操作。
              </p>
              <button className="btn btn-primary" onClick={() => onSwitchMode("ADVANCED")}>
                切换至高级模式显示
              </button>
            </div>
          ) : (
            <div className="settings-list">
              {policyDetails.map((detail) => (
                <SettingCard
                  key={detail.item.id}
                  detail={detail}
                  onProposeChange={onProposeChange}
                  onOpenUri={onOpenUri}
                  onToggleFavorite={onToggleFavorite}
                />
              ))}
            </div>
          )}
        </div>
      )}
    </div>
  );
};
