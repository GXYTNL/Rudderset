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
  advancedLoading?: boolean;
  advancedError?: string | null;
  onReloadAdvanced?: () => void;
  policyDetails: SettingDetail[];
  onSwitchMode: (mode: AppMode) => void;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
  /** Test hook: initial tab (defaults to monitor). */
  initialTab?: AdvTab;
}

type AdvTab = "monitor" | "startup" | "services" | "processes" | "apps" | "drivers" | "policies";

const StateBox: React.FC<{ children: React.ReactNode; action?: React.ReactNode }> = ({ children, action }) => (
  <div className="metric-card advanced-state">
    <div>{children}</div>
    {action}
  </div>
);

export const AdvancedManagement: React.FC<Props> = ({
  appMode,
  overview,
  advanced,
  advancedLoading = false,
  advancedError = null,
  onReloadAdvanced,
  policyDetails,
  onSwitchMode,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
  initialTab = "monitor",
}) => {
  const [tab, setTab] = useState<AdvTab>(initialTab);

  const reloadButton = onReloadAdvanced ? (
    <button className="btn" onClick={onReloadAdvanced} disabled={advancedLoading}>
      {advancedLoading ? "正在读取…" : "刷新"}
    </button>
  ) : null;

  /** Loading / error / not-yet-loaded states for tabs backed by the advanced snapshot. */
  const snapshotGate = (): React.ReactNode | null => {
    if (advanced && !advancedError) return null;
    if (advancedLoading) {
      return <StateBox>正在读取系统信息，请稍候…</StateBox>;
    }
    if (advancedError) {
      return (
        <StateBox action={reloadButton}>
          <strong>读取失败：</strong>
          {advancedError}
        </StateBox>
      );
    }
    return (
      <StateBox action={reloadButton}>尚未读取到数据。</StateBox>
    );
  };

  const listHeader = (title: string, count: number, note?: string) => (
    <div className="section-header advanced-list-header">
      <h3>
        {title} <span className="advanced-count">共 {count} 项</span>
      </h3>
      <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
        {note && <span className="advanced-note">{note}</span>}
        {reloadButton}
      </div>
    </div>
  );

  const emptyRow = (cols: number, text: string) => (
    <tr>
      <td colSpan={cols} className="advanced-empty-cell">
        {text}
      </td>
    </tr>
  );

  const gate = tab === "monitor" || tab === "policies" ? null : snapshotGate();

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

      {gate}

      {tab === "monitor" &&
        (overview ? (
          <div style={{ display: "flex", flexDirection: "column", gap: 18 }}>
            <div className="section-header" style={{ marginTop: 4 }}>
              <h3>
                磁盘存储卷 <span className="advanced-count">共 {overview.disks.length} 项</span>
              </h3>
            </div>
            <table className="data-table">
              <thead>
                <tr><th>卷名</th><th>挂载点</th><th>文件系统</th><th>总容量</th><th>可用空间</th><th>使用率</th></tr>
              </thead>
              <tbody>
                {overview.disks.length === 0 && emptyRow(6, "未读取到磁盘卷。")}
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
              <h3>
                网络适配器流量统计 <span className="advanced-count">共 {overview.network_interfaces.length} 项</span>
              </h3>
            </div>
            <table className="data-table">
              <thead>
                <tr><th>接口名</th><th>MAC 地址</th><th>累计接收</th><th>累计发送</th></tr>
              </thead>
              <tbody>
                {overview.network_interfaces.length === 0 && emptyRow(4, "未读取到网络适配器。")}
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
        ) : (
          <StateBox>系统概览尚未加载，暂时无法显示磁盘与网络信息。可点击顶部“刷新”或稍后重试。</StateBox>
        ))}

      {!gate && tab === "startup" && advanced && (
        <div>
          {listHeader("开机启动项", advanced.startups.length, "只读列表；本页不提供启用/禁用操作")}
          <table className="data-table">
            <thead>
              <tr><th>名称</th><th>来源</th><th>命令 / 路径</th><th>位置</th><th>状态</th></tr>
            </thead>
            <tbody>
              {advanced.startups.length === 0 && emptyRow(5, "未发现开机启动项。")}
              {advanced.startups.map((s) => (
                <tr key={s.id}>
                  <td style={{ fontWeight: 600 }}>{s.name}</td>
                  <td>{s.publisher}</td>
                  <td className="advanced-command" title={s.command}>{s.command}</td>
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
          <p className="advanced-note" style={{ marginTop: 8 }}>
            包含当前用户与本机的 Run / RunOnce 注册表项，以及当前用户和所有用户的“启动”文件夹。
            “已禁用”依据 StartupApproved 记录判断；影响程度未评估。
          </p>
        </div>
      )}

      {!gate && tab === "services" && advanced && (
        <div>
          {listHeader("Windows 服务", advanced.services.length, "只读列表")}
          <table className="data-table">
            <thead>
              <tr><th>服务名</th><th>显示名称</th><th>状态</th><th>启动类型</th><th>关键程度</th><th>说明</th></tr>
            </thead>
            <tbody>
              {advanced.services.length === 0 && emptyRow(6, "未读取到 Windows 服务。")}
              {advanced.services.map((s) => (
                <tr key={s.name}>
                  <td style={{ fontFamily: "var(--font-mono)", fontWeight: 600 }}>{s.name}</td>
                  <td>{s.display_name}</td>
                  <td><span className={`badge ${s.status === "正在运行" ? "badge-native" : "badge-readonly"}`}>{s.status}</span></td>
                  <td>{s.start_type}</td>
                  <td><span className={`badge risk-${s.risk_level.toLowerCase()}`}>{s.risk_level}</span></td>
                  <td className="advanced-command" style={{ color: "var(--text-secondary)" }} title={s.description_zh}>{s.description_zh || "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="advanced-note" style={{ marginTop: 8 }}>
            状态来自服务控制管理器的只读查询；启动类型来自注册表。“关键程度”只是对常见系统服务的粗略标注，不是安全评估。
          </p>
        </div>
      )}

      {!gate && tab === "processes" && advanced && (
        <div>
          {listHeader("实时进程", advanced.processes.length, "按内存占用排序的前 25 个进程")}
          <table className="data-table">
            <thead>
              <tr><th>PID</th><th>进程名称</th><th>CPU %</th><th>内存占用 (MB)</th><th>状态</th></tr>
            </thead>
            <tbody>
              {advanced.processes.length === 0 && emptyRow(5, "未读取到进程列表。")}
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
          <p className="advanced-note" style={{ marginTop: 8 }}>
            CPU % 为两次采样之间的占用（相对单个逻辑处理器，可能超过 100%）。列表在打开本页或点击“刷新”时读取，不会持续自动刷新。
          </p>
        </div>
      )}

      {!gate && tab === "apps" && advanced && (
        <div>
          {listHeader("已安装软件", advanced.apps.length, "只读列表")}
          <table className="data-table">
            <thead>
              <tr><th>软件名称</th><th>发布者</th><th>版本</th><th>安装日期</th><th>估算大小</th></tr>
            </thead>
            <tbody>
              {advanced.apps.length === 0 && emptyRow(5, "未读取到已安装软件。")}
              {advanced.apps.map((a) => (
                <tr key={a.id}>
                  <td style={{ fontWeight: 600 }}>{a.name}</td>
                  <td>{a.publisher || "—"}</td>
                  <td style={{ fontFamily: "var(--font-mono)" }}>{a.version || "—"}</td>
                  <td>{a.install_date || "—"}</td>
                  <td>{a.size_mb > 0 ? `${a.size_mb.toFixed(1)} MB` : "—"}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="advanced-note" style={{ marginTop: 8 }}>
            来源：本机 64 位与 32 位卸载注册表，以及当前用户卸载注册表；已隐藏系统组件和更新补丁，并按名称与版本去重。
            Microsoft Store 应用不在此列表中。
          </p>
        </div>
      )}

      {!gate && tab === "drivers" && advanced && (
        <div>
          {listHeader("系统驱动", advanced.drivers.length, "只读列表")}
          <table className="data-table">
            <thead>
              <tr><th>设备 / 驱动</th><th>供应商</th><th>版本</th><th>类别</th><th>数字签名</th><th>状态</th></tr>
            </thead>
            <tbody>
              {advanced.drivers.length === 0 && emptyRow(6, "未读取到驱动信息。")}
              {advanced.drivers.map((d, idx) => (
                <tr key={idx}>
                  <td style={{ fontWeight: 600 }}>{d.name}</td>
                  <td>{d.provider}</td>
                  <td style={{ fontFamily: "var(--font-mono)" }}>{d.version}</td>
                  <td>{d.class_name}</td>
                  <td>
                    <span className="badge badge-readonly">
                      {d.signature_zh && d.signature_zh.length > 0 ? d.signature_zh : "未知"}
                    </span>
                  </td>
                  <td className="advanced-command" title={d.status}>{d.status}</td>
                </tr>
              ))}
            </tbody>
          </table>
          <p className="advanced-note" style={{ marginTop: 8 }}>
            包含当前存在的设备及其驱动版本，以及注册表中登记的内核/文件系统驱动服务。数字签名未做校验，统一显示为“未知”。
          </p>
        </div>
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
          ) : policyDetails.length === 0 ? (
            <StateBox>当前没有可显示的高级系统策略。</StateBox>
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
