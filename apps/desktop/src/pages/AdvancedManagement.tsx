import React, { useState } from "react";
import type {
  AdvancedSnapshot,
  AppMode,
  SettingDetail,
  SettingValue,
  SystemOverview,
} from "../types";
import { SettingCard } from "../components/SettingCard";
import { tx, txBackend } from "../locale";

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
    <button className="btn btn-sm" onClick={onReloadAdvanced} disabled={advancedLoading}>
      {advancedLoading ? tx("正在读取…") : tx("刷新")}
    </button>
  ) : null;

  /** Loading / error / not-yet-loaded states for tabs backed by the advanced snapshot. */
  const snapshotGate = (): React.ReactNode | null => {
    if (advanced && !advancedError) return null;
    if (advancedLoading) {
      return <StateBox>{tx("正在读取系统信息，请稍候…")}</StateBox>;
    }
    if (advancedError) {
      return (
        <StateBox action={reloadButton}>
          <strong>{tx("读取失败：")}</strong>
          {txBackend(advancedError)}
        </StateBox>
      );
    }
    return <StateBox action={reloadButton}>{tx("尚未读取到数据。")}</StateBox>;
  };

  const listHeader = (title: string, count: number, note?: string) => (
    <div className="section-header advanced-list-header">
      <h3>
        {title} <span className="advanced-count">{tx("共")} {count}  {tx("项")}</span>
      </h3>
      <div className="advanced-list-actions">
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
    <div className="page-stack">
      <div className="warning-box warning-box-row">
        <div className="warning-box-text">
          <strong>{tx("安全边界声明：")}</strong>{tx("当前为")}{" "}
          <strong>{appMode === "ADVANCED" ? tx("高级模式 (Advanced)") : tx("标准模式 (Standard)")}</strong>{tx("。 开启高级模式")}<strong>{tx("绝不会自动提升管理员权限")}</strong>{tx("，也")}<strong>{tx("不会跳过")}</strong>{tx("风险预览、快照与")} <span className="nowrap-phrase">{tx("CRITICAL 二次确认。")}</span>
        </div>
        <button
          className="btn btn-sm"
          onClick={() => onSwitchMode(appMode === "ADVANCED" ? "STANDARD" : "ADVANCED")}
        >
          {tx("切换至")}{appMode === "ADVANCED" ? tx("标准模式") : tx("高级模式")}
        </button>
      </div>

      <div className="tabs-bar">
        {[
          ["monitor", tx("系统监控与磁盘网络")],
          ["startup", tx("开机启动项")],
          ["services", tx("Windows 服务")],
          ["processes", tx("实时进程")],
          ["apps", tx("已安装软件")],
          ["drivers", tx("系统驱动")],
          ["policies", tx("高级策略与演练")],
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
          <div className="page-stack">
            <div>
              <div className="section-header" style={{ marginTop: 0 }}>
                <h3>
                  {tx("磁盘存储卷 ")}<span className="advanced-count">{tx("共")} {overview.disks.length}  {tx("项")}</span>
                </h3>
              </div>
              <div className="table-wrap">
                <table className="data-table">
                  <colgroup>
                    <col style={{ width: "20%" }} />
                    <col style={{ width: "12%" }} />
                    <col style={{ width: "13%" }} />
                    <col style={{ width: "15%" }} />
                    <col style={{ width: "15%" }} />
                    <col style={{ width: "25%" }} />
                  </colgroup>
                  <thead>
                    <tr>
                      <th>{tx("卷名")}</th>
                      <th>{tx("挂载点")}</th>
                      <th>{tx("文件系统")}</th>
                      <th className="col-num">{tx("总容量")}</th>
                      <th className="col-num">{tx("可用空间")}</th>
                      <th>{tx("使用率")}</th>
                    </tr>
                  </thead>
                  <tbody>
                    {overview.disks.length === 0 && emptyRow(6, tx("未读取到磁盘卷。"))}
                    {overview.disks.map((d, i) => (
                      <tr key={i}>
                        <td className="col-strong col-ellipsis" title={d.name || tx("本地卷")}>
                          {d.name || tx("本地卷")}
                        </td>
                        <td className="col-mono col-ellipsis" title={d.mount_point}>{d.mount_point}</td>
                        <td className="col-ellipsis" title={d.file_system}>{d.file_system}</td>
                        <td className="col-num">{d.total_gb} GB</td>
                        <td className="col-num">{d.available_gb} GB</td>
                        <td>
                          <div className="table-usage-cell">
                            <div className="progress-track table-progress-track">
                              <div
                                className="progress-fill"
                                style={{ width: `${Math.min(100, Math.max(0, d.used_percent))}%` }}
                              />
                            </div>
                            <span className="table-usage-pct">{d.used_percent.toFixed(1)}%</span>
                          </div>
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>

            <div>
              <div className="section-header" style={{ marginTop: 4 }}>
                <h3>
                  {tx("网络适配器流量统计 ")}<span className="advanced-count">{tx("共")} {overview.network_interfaces.length}  {tx("项")}</span>
                </h3>
              </div>
              <div className="table-wrap">
                <table className="data-table">
                  <colgroup>
                    <col style={{ width: "124px" }} />
                    <col style={{ width: "168px" }} />
                    <col style={{ width: "100px" }} />
                    <col style={{ width: "108px" }} />
                    <col className="col-spacer" />
                  </colgroup>
                  <thead>
                    <tr>
                      <th>{tx("接口名")}</th>
                      <th>{tx("MAC 地址")}</th>
                      <th className="col-metric">{tx("累计接收")}</th>
                      <th className="col-metric">{tx("累计发送")}</th>
                      <th className="col-spacer" aria-hidden="true"></th>
                    </tr>
                  </thead>
                  <tbody>
                    {overview.network_interfaces.length === 0 && emptyRow(5, tx("未读取到网络适配器。"))}
                    {overview.network_interfaces.map((n, i) => (
                      <tr key={i}>
                        <td className="col-strong col-ellipsis" title={n.name}>{n.name}</td>
                        <td className="col-mono col-nowrap">{n.mac_address}</td>
                        <td className="col-metric">{n.received_mb} MB</td>
                        <td className="col-metric">{n.transmitted_mb} MB</td>
                        <td className="col-spacer" aria-hidden="true"></td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            </div>
          </div>
        ) : (
          <StateBox>{tx("系统概览尚未加载，暂时无法显示磁盘与网络信息。可点击顶部“刷新”或稍后重试。")}</StateBox>
        ))}

      {!gate && tab === "startup" && advanced && (
        <div>
          {listHeader(tx("开机启动项"), advanced.startups.length, tx("只读列表；本页不提供启用/禁用操作"))}
          <div className="table-wrap">
            <table className="data-table">
              <colgroup>
                <col style={{ width: "20%" }} />
                <col style={{ width: "16%" }} />
                <col style={{ width: "29%" }} />
                <col style={{ width: "25%" }} />
                <col style={{ width: "10%" }} />
              </colgroup>
              <thead>
                <tr>
                  <th>{tx("名称")}</th>
                  <th>{tx("来源")}</th>
                  <th>{tx("命令 / 路径")}</th>
                  <th>{tx("位置")}</th>
                  <th className="col-badge">{tx("状态")}</th>
                </tr>
              </thead>
              <tbody>
                {advanced.startups.length === 0 && emptyRow(5, tx("未发现开机启动项。"))}
                {advanced.startups.map((s) => (
                  <tr key={s.id}>
                    <td className="col-strong col-ellipsis" title={s.name}>{s.name}</td>
                    <td className="col-nowrap col-ellipsis" title={txBackend(s.publisher)}>{txBackend(s.publisher)}</td>
                    <td className="col-mono col-ellipsis" title={s.command}>{s.command}</td>
                    <td className="col-mono col-muted col-ellipsis" title={txBackend(s.location)}>{txBackend(s.location)}</td>
                    <td className="col-badge">
                      <span className={`badge ${s.enabled ? "badge-native" : "badge-readonly"}`}>
                        {s.enabled ? tx("已启用") : tx("已禁用")}
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="advanced-note advanced-footnote">
            {tx("包含当前用户与本机的 Run / RunOnce 注册表项，以及当前用户和所有用户的“启动”文件夹。 “已禁用”依据 StartupApproved 记录判断；")}<span className="nowrap-phrase">{tx("影响程度未评估。")}</span>
          </p>
        </div>
      )}

      {!gate && tab === "services" && advanced && (
        <div>
          {listHeader(tx("Windows 服务"), advanced.services.length, tx("只读列表"))}
          <div className="table-wrap">
            <table className="data-table">
              <colgroup>
                <col style={{ width: "15%" }} />
                <col style={{ width: "21%" }} />
                <col style={{ width: "11%" }} />
                <col style={{ width: "12%" }} />
                <col style={{ width: "11%" }} />
                <col style={{ width: "30%" }} />
              </colgroup>
              <thead>
                <tr>
                  <th>{tx("服务名")}</th>
                  <th>{tx("显示名称")}</th>
                  <th className="col-badge">{tx("状态")}</th>
                  <th>{tx("启动类型")}</th>
                  <th className="col-badge">{tx("关键程度")}</th>
                  <th>{tx("说明")}</th>
                </tr>
              </thead>
              <tbody>
                {advanced.services.length === 0 && emptyRow(6, tx("未读取到 Windows 服务。"))}
                {advanced.services.map((s) => (
                  <tr key={s.name}>
                    <td className="col-mono col-strong col-ellipsis" title={s.name}>{s.name}</td>
                    <td className="col-ellipsis" title={s.display_name}>{s.display_name}</td>
                    <td className="col-badge">
                      <span className={`badge ${s.status === "正在运行" ? "badge-native" : "badge-readonly"}`}>
                        {txBackend(s.status)}
                      </span>
                    </td>
                    <td className="col-nowrap col-ellipsis" title={txBackend(s.start_type)}>{txBackend(s.start_type)}</td>
                    <td className="col-badge">
                      <span className={`badge risk-${s.risk_level.toLowerCase()}`}>{s.risk_level}</span>
                    </td>
                    <td className="col-muted col-ellipsis" title={s.description_zh ? txBackend(s.description_zh) : "—"}>
                      {s.description_zh ? txBackend(s.description_zh) : "—"}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="advanced-note advanced-footnote">
            {tx("状态来自服务控制管理器的只读查询；启动类型来自注册表。“关键程度”只是对常见系统服务的粗略标注，不是安全评估。")}</p>
        </div>
      )}

      {!gate && tab === "processes" && advanced && (
        <div>
          {listHeader(tx("实时进程"), advanced.processes.length, tx("按内存占用排序的前 25 个进程"))}
          <div className="table-wrap">
            <table className="data-table">
              <colgroup>
                <col style={{ width: "78px" }} />
                <col style={{ width: "188px" }} />
                <col style={{ width: "76px" }} />
                <col style={{ width: "118px" }} />
                <col style={{ width: "84px" }} />
                <col className="col-spacer" />
              </colgroup>
              <thead>
                <tr>
                  <th className="col-metric">PID</th>
                  <th>{tx("进程名称")}</th>
                  <th className="col-metric">CPU %</th>
                  <th className="col-metric">{tx("内存占用 (MB)")}</th>
                  <th className="col-badge col-badge-start">{tx("状态")}</th>
                  <th className="col-spacer" aria-hidden="true"></th>
                </tr>
              </thead>
              <tbody>
                {advanced.processes.length === 0 && emptyRow(6, tx("未读取到进程列表。"))}
                {advanced.processes.map((p) => (
                  <tr key={p.pid}>
                    <td className="col-mono col-metric">{p.pid}</td>
                    <td className="col-strong col-ellipsis" title={p.name}>{p.name}</td>
                    <td className="col-metric">{p.cpu_percent.toFixed(1)}%</td>
                    <td className="col-metric">{p.memory_mb.toFixed(1)} MB</td>
                    <td className="col-badge col-badge-start">
                      <span className="badge badge-readonly">{txBackend(p.status)}</span>
                    </td>
                    <td className="col-spacer" aria-hidden="true"></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="advanced-note advanced-footnote">
            {tx("CPU % 为两次采样之间的占用（相对单个逻辑处理器，可能超过 100%）。列表在打开本页或点击“刷新”时读取，不会持续自动刷新。")}</p>
        </div>
      )}

      {!gate && tab === "apps" && advanced && (
        <div>
          {listHeader(tx("已安装软件"), advanced.apps.length, tx("只读列表"))}
          <div className="table-wrap">
            <table className="data-table">
              <colgroup>
                <col style={{ width: "196px" }} />
                <col style={{ width: "176px" }} />
                <col style={{ width: "132px" }} />
                <col style={{ width: "108px" }} />
                <col style={{ width: "96px" }} />
                <col className="col-spacer" />
              </colgroup>
              <thead>
                <tr>
                  <th>{tx("软件名称")}</th>
                  <th>{tx("发布者")}</th>
                  <th>{tx("版本")}</th>
                  <th>{tx("安装日期")}</th>
                  <th className="col-metric">{tx("估算大小")}</th>
                  <th className="col-spacer" aria-hidden="true"></th>
                </tr>
              </thead>
              <tbody>
                {advanced.apps.length === 0 && emptyRow(6, tx("未读取到已安装软件。"))}
                {advanced.apps.map((a) => (
                  <tr key={a.id}>
                    <td className="col-strong col-ellipsis" title={a.name}>{a.name}</td>
                    <td className="col-ellipsis" title={a.publisher || "—"}>{a.publisher || "—"}</td>
                    <td className="col-mono col-ellipsis" title={a.version || "—"}>{a.version || "—"}</td>
                    <td className="col-mono col-nowrap">{a.install_date || "—"}</td>
                    <td className="col-metric">{a.size_mb > 0 ? `${a.size_mb.toFixed(1)} MB` : "—"}</td>
                    <td className="col-spacer" aria-hidden="true"></td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="advanced-note advanced-footnote">
            {tx("来源：本机 64 位与 32 位卸载注册表，以及当前用户卸载注册表；已隐藏系统组件和更新补丁，并按名称与版本去重。 Microsoft Store 应用不在此列表中。")}</p>
        </div>
      )}

      {!gate && tab === "drivers" && advanced && (
        <div>
          {listHeader(tx("系统驱动"), advanced.drivers.length, tx("只读列表"))}
          <div className="table-wrap">
            <table className="data-table">
              <colgroup>
                <col style={{ width: "26%" }} />
                <col style={{ width: "18%" }} />
                <col style={{ width: "14%" }} />
                <col style={{ width: "14%" }} />
                <col style={{ width: "11%" }} />
                <col style={{ width: "17%" }} />
              </colgroup>
              <thead>
                <tr>
                  <th>{tx("设备 / 驱动")}</th>
                  <th>{tx("供应商")}</th>
                  <th>{tx("版本")}</th>
                  <th>{tx("类别")}</th>
                  <th className="col-badge">{tx("数字签名")}</th>
                  <th>{tx("状态")}</th>
                </tr>
              </thead>
              <tbody>
                {advanced.drivers.length === 0 && emptyRow(6, tx("未读取到驱动信息。"))}
                {advanced.drivers.map((d, idx) => (
                  <tr key={idx}>
                    <td className="col-strong col-ellipsis" title={d.name}>{d.name}</td>
                    <td className="col-ellipsis" title={d.provider}>{d.provider}</td>
                    <td className="col-mono col-ellipsis" title={d.version}>{d.version}</td>
                    <td className="col-ellipsis" title={d.class_name}>{d.class_name}</td>
                    <td className="col-badge">
                      <span className="badge badge-readonly">
                        {d.signature_zh && d.signature_zh.length > 0 ? txBackend(d.signature_zh) : tx("未知")}
                      </span>
                    </td>
                    <td className="col-muted col-ellipsis" title={txBackend(d.status)}>{txBackend(d.status)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p className="advanced-note advanced-footnote">
            {tx("包含当前存在的设备及其驱动版本，以及注册表中登记的内核/文件系统驱动服务。数字签名未做校验，统一显示为“未知”。")}</p>
        </div>
      )}

      {tab === "policies" && (
        <div className="page-stack">
          <div className="metric-card policy-drill-card">
            <div>
              <div style={{ fontWeight: 700, fontSize: 14 }}>{tx("安全回滚引擎演练（无害测试）")}</div>
              <div style={{ fontSize: 12.5, color: "var(--text-secondary)", marginTop: 4 }}>
                {tx("触发一次受控的模拟写入校验失败，亲自验证 Rust 后端的 ")}<code>ROLLBACK → VERIFY_ROLLBACK</code> {tx(" 自动回滚保护流程。")}</div>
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
              {tx("演练故障自动回滚")}</button>
          </div>

          {appMode === "STANDARD" ? (
            <div className="metric-card" style={{ textAlign: "center", padding: 28 }}>
              <p style={{ color: "var(--text-secondary)", marginBottom: 14 }}>
                {tx("高级系统策略（如 UAC 级别、DNS 刷新、Explorer 重启）在标准模式下已隐藏以防止误操作。")}</p>
              <button className="btn btn-primary" onClick={() => onSwitchMode("ADVANCED")}>
                {tx("切换至高级模式显示")}</button>
            </div>
          ) : policyDetails.length === 0 ? (
            <StateBox>{tx("当前没有可显示的高级系统策略。")}</StateBox>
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
