import React, { useEffect, useMemo, useState } from "react";
import {
  formatSettingValue,
  type SettingDetail,
  type SettingValue,
  type SelectOption,
  isPlaceholderRead,
} from "../types";
import { IconExternal, IconStar } from "./Icons";
import { FluentSelect } from "./FluentSelect";
import { IN_APP_PANEL_IDS, InAppFeaturePanel } from "./InAppFeaturePanels";
import {
  dnsFieldsFromSummary,
  encodeDnsCustom,
  parseDnsCustom,
  selectControlValue,
  validateDnsCustomFields,
  EMPTY_DNS_CUSTOM,
  type DnsCustomFields,
} from "../dnsProfile";
import { actionCommandFor, parseDeviceSummary, parseTraySummary, parseOtherUsersSummary, parseVideoPlayback, parseMetered, parseMixerSummary, parseDisplayTopology, parseWindowsUpdateSummary, parseUpdateHistorySummary, windowsUpdateStateLabel, updateHistoryResultLabel } from "../actionCommands";
import { summarizeForDisplay } from "../wireSummary";
import { formatWifiStatus, isWifiPayload, parseWifiPayload } from "../wifiDisplay";
import { labelWireValue } from "../valueLabels";
import { isEnglishUi, tx, locTitle, locSubcategory, locDescription, locVisibleDescription, isAdvancedUi, locControlText, locSourceHint, locOptionLabel } from "../locale";
import { riskLabel } from "../userFacingText";

interface Props {
  detail: SettingDetail;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
  onOpenUri: (uri: string) => void;
  onToggleFavorite: (settingId: string) => void;
  highlighted?: boolean;
  onQuickApply?: (
    settingId: string,
    value: SettingValue,
    undoValue: SettingValue,
    successMessage: string
  ) => void;
  resolveStartupIcon?: (command: string) => Promise<string | null>;
}

function statusLabelFor(status: string): { text: string; cls: string } | undefined {
  const statusLabel: Record<string, { text: string; cls: string }> = {
  NATIVE: { text: tx("NATIVE 原生"), cls: "badge-native" },
  APP_PREFERENCE: { text: tx("APP 应用偏好"), cls: "badge-apppref" },
  MANAGED: { text: tx("MANAGED 受控"), cls: "badge-managed" },
  URI: { text: tx("URI 跳转原生设置"), cls: "badge-uri" },
  READ_ONLY: { text: tx("READ ONLY 只读"), cls: "badge-readonly" },
  UNSUPPORTED: { text: "UNSUPPORTED", cls: "badge-readonly" },
  PLANNED: { text: tx("PLANNED 规划中"), cls: "badge-readonly" },
};
  return statusLabel[status];
}

const COMMAND_PLACEHOLDERS = new Set(["idle", "refresh", "ready", "scan", "list", "probing", "check"]);

/** Default-app association rows; a bare command placeholder such as "idle" means nothing was read yet. */
function defaultAppAssociations(raw: string): string[] {
  const s = raw.trim();
  if (!s || COMMAND_PLACEHOLDERS.has(s.toLowerCase())) return [];
  return parsePipeList(s.replace(/^defaults:\s*/, "").split(" ;")[0]).filter(
    (p) => !COMMAND_PLACEHOLDERS.has(p.toLowerCase())
  );
}

function parsePipeList(raw: string | undefined): string[] {
  if (!raw || raw === "(none)") return [];
  return raw
    .split("||")
    .map((s) => s.trim())
    .filter(Boolean);
}

function takeField(blob: string, key: string): string | undefined {
  const re = new RegExp("(?:^|[\s;])" + key + "=([^;]+)");
  const m = blob.match(re);
  return m?.[1]?.trim();
}

function friendlyCurrent(detail: SettingDetail): string {
  const id = detail.item.id;
  const v = detail.current_value;
  if (v.type !== "string") return formatSettingValue(v);
  const s = v.value;
  if (isPlaceholderRead(s)) return tx("尚未读取");
  if (id === "system.display_brightness_content") {
    return tx("内容自适应亮度由显示驱动决定，应用内仅探测，不能直接开关。");
  }
  if (id === "system.about_info") {
    const host = takeField(s, "host") ?? "";
    const os = takeField(s, "os") ?? "";
    const build = takeField(s, "build") ?? "";
    const ram = takeField(s, "ram_gb");
    const bits = [host && tx("主机 ") + host, os, build && tx("内部版本 ") + build, ram && tx("内存 ") + ram + " GB"].filter(Boolean);
    return bits.length ? bits.join(" · ") : s;
  }
  if (id === "network.dns_profile" || id === "network.dns_custom") {
    if (s.startsWith("custom:")) return tx("自定义 ") + s;
    if (s.startsWith("dns_profile:")) return s.replace(/^dns_profile:\s*/, "");
    return s;
  }
  if (id === "network.wifi_uri") {
    return formatWifiStatus(s) ?? tx("无线网络状态未知");
  }
  if (id === "network.vpn_uri") {
    const entries = parsePipeList(takeField(s, "entries")).length;
    const active = parsePipeList(takeField(s, "active"));
    return active.length
      ? tx("已连接 ") + active.join("、") + tx(" · 共 ") + entries + tx(" 条")
      : tx("未连接 · 共 ") + entries + tx(" 条");
  }
  if (id === "devices.bluetooth_uri") {
    const power = takeField(s, "power") ?? "unknown";
    const devices = parsePipeList(takeField(s, "devices")).filter((d) => d && d !== "(none)").length;
    const nearby = parsePipeList(takeField(s, "nearby")).filter((d) => d && d !== "(none)").length;
    const radio = takeField(s, "radio") ?? "";
    return (
      tx("电源 ") +
      power +
      (radio ? " · " + radio : "") +
      tx(" · 已配对 ") +
      devices +
      tx(" · 附近 ") +
      nearby
    );
  }

  if (id === "apps.default_apps_uri") {
    const parts = defaultAppAssociations(s);
    return parts.length ? tx("已读取 ") + parts.length + tx(" 项关联") : tx("尚未读取");
  }
  if (id === "system.sound_volume_mixer") {
    const rows = parseMixerSummary(s);
    return rows.length ? tx("会话 ") + rows.length : s;
  }
  if (id === "system.display_topology") {
    const rows = parseDisplayTopology(s);
    const primary = rows.find((r) => r.primary);
    return rows.length
      ? tx("显示器 ") + rows.length + (primary ? tx(" · 主屏 ") + primary.label : "")
      : s;
  }
  if (id === "system.sound_endpoints") {
    const outs = parsePipeList(takeField(s, "out")).map((x) => x.replace(/\*$/, ""));
    const inns = parsePipeList(takeField(s, "in")).map((x) => x.replace(/\*$/, ""));
    const spatial = takeField(s, "spatial");
    const exclusive = takeField(s, "exclusive_allow");
    const bits = [
      tx("输出 ") + outs.length,
      tx("输入 ") + inns.length,
      exclusive === "1" ? tx("允许独占") : exclusive === "0" ? tx("共享优先") : null,
      spatial ? tx("空间 ") + spatial : null,
    ].filter(Boolean);
    return bits.join(" · ");
  }
  if (id === "devices.device_manager") {
    const rows = parseDeviceSummary(s);
    if (rows.length) {
      const off = rows.filter((r) => !r.enabled).length;
      return tx("设备 ") + rows.length + tx(" · 已禁用 ") + off;
    }
  }
  if (id === "update.windows_update_uri") {
    const wu = parseWindowsUpdateSummary(s);
    return windowsUpdateStateLabel(wu.state, wu.count) + (wu.lastCheck && wu.lastCheck !== "never" ? tx(" · 检查于 ") + wu.lastCheck : "");
  }
  if (id === "update.history_uri") {
    const hist = parseUpdateHistorySummary(s);
    return hist.items.length
      ? tx("最近 ") + hist.items.length + tx(" 条") + (hist.total ? tx(" · 共 ") + hist.total + tx(" 条") : "")
      : hist.total
        ? tx("共 ") + hist.total + tx(" 条")
        : tx("暂无记录");
  }
  if (id === "devices.printers_uri") {
    const m = s.match(/printers \((\d+)\):/);
    return m ? tx("已安装 ") + m[1] + tx(" 台") : s;
  }
  if (id === "accounts.local_account_path") {
    const head = (s.split(";")[0] ?? s).trim();
    const mode = head.replace(/^local_account_pref:\s*/, "").trim();
    if (mode.startsWith("local_visible")) return tx("突出本地账户（仅 Rudderset 界面）");
    if (mode.startsWith("microsoft_default")) return tx("微软账户引导观感（仅 Rudderset 界面）");
    return mode + tx("（界面偏好）");
  }
  if (id === "accounts.your_info_uri") {
    const user = takeField(s, "user") ?? "";
    const emphasis = takeField(s, "ui_emphasis") ?? "";
    const msa = takeField(s, "msa") ?? takeField(s, "msa_identities") ?? "";
    const emp =
      emphasis === "local_visible"
        ? tx("界面突出本地账户")
        : emphasis === "microsoft_default"
          ? tx("界面偏微软账户引导")
          : "";
    return [user && (tx("用户 ") + user), msa && ("MSA " + msa), emp].filter(Boolean).join(" · ") || s;
  }
  if (id === "network.airplane_mode") {
    return s.includes("on=1") ? tx("飞行模式开") : s.includes("on=0") ? tx("飞行模式关") : s;
  }
  if (id === "system.display_night_light") {
    return formatSettingValue(v);
  }
  if (id === "accessibility.keyboard_page") {
    if (!s.includes("keyboard_summary")) return s;
    const sticky = /sticky=1/.test(s) ? tx("粘滞键开") : tx("粘滞键关");
    const filter = /filter=1/.test(s) ? tx("筛选键开") : tx("筛选键关");
    const toggle = /toggle=1/.test(s) ? tx("切换键开") : tx("切换键关");
    return sticky + " · " + filter + " · " + toggle;
  }
  if (detail.item.control.kind === "select") {
    const opt = detail.item.control.options.find((o) => o.value === s);
    if (opt) return locOptionLabel(opt);
  }
  const labeled = labelWireValue(s);
  if (labeled !== s) return labeled;
  const structured = summarizeForDisplay(s);
  if (structured !== null) return structured;
  if (id === "update.pause_updates") {
    const mode = s.split("|")[0] ?? s;
    const until = takeField(s.replace(/\|until=/g, ";until="), "until");
    if (mode === "off") return tx("未暂停");
    return until ? mode + tx(" · 至 ") + until : mode;
  }
  return formatSettingValue(v);
}

const EndpointPanel: React.FC<{
  detail: SettingDetail;
  onProposeChange: Props["onProposeChange"];
  onOpenUri: Props["onOpenUri"];
  onQuickApply?: Props["onQuickApply"];
  resolveStartupIcon?: Props["resolveStartupIcon"];
}> = ({ detail, onProposeChange, onOpenUri, onQuickApply, resolveStartupIcon }) => {
  const id = detail.item.id;
  const raw = detail.current_value.type === "string" ? detail.current_value.value : "";
  const [joinSsid, setJoinSsid] = useState("");
  const [joinPass, setJoinPass] = useState("");
  const [vpnUser, setVpnUser] = useState("");
  const [vpnPass, setVpnPass] = useState("");
  const [vpnNewName, setVpnNewName] = useState("");
  const [vpnNewServer, setVpnNewServer] = useState("");
  const [vpnNewType, setVpnNewType] = useState("sstp");
  const [deviceFilter, setDeviceFilter] = useState("");
  const [btPin, setBtPin] = useState("");
  const [wifiImport, setWifiImport] = useState("");
  const [fontFilter, setFontFilter] = useState("");
  const [fontInstallPath, setFontInstallPath] = useState("");

  const send = (command: string) =>
    onProposeChange(id, { type: "string", value: command });

  if (IN_APP_PANEL_IDS.has(id)) {
    return (
      <InAppFeaturePanel
        detail={detail}
        onProposeChange={onProposeChange}
        onQuickApply={onQuickApply}
        resolveStartupIcon={resolveStartupIcon}
      />
    );
  }

  if (id === "network.wifi_uri") {
    const wifi = parseWifiPayload(raw);
    const ssids = Array.from(new Set(wifi.flatMap((w) => w.ssids)));
    const profiles = Array.from(new Set(wifi.flatMap((w) => w.profiles)));
    const wifiStatus = formatWifiStatus(raw) ?? tx("尚未读取");
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{wifiStatus}</span>
          <button className="btn" onClick={() => send("scan")}>{tx("刷新扫描")}</button>
          <button className="btn" onClick={() => send("disconnect")}>{tx("断开")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统 WLAN 页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("附近的网络")}</div>
          {ssids.length === 0 && <div className="endpoint-empty">{tx("暂无扫描结果")}</div>}
          {ssids.map((ssid) => (
            <div className="endpoint-row" key={"ssid-" + ssid}>
              <span>{ssid}</span>
              <div className="endpoint-actions">
                {profiles.includes(ssid) ? (
                  <button className="btn btn-primary" onClick={() => send("connect:" + ssid)}>
                    {tx("连接")}</button>
                ) : (
                  <button className="btn" onClick={() => setJoinSsid(ssid)}>
                    {tx("填入并加入")}</button>
                )}
              </div>
            </div>
          ))}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("已保存的配置")}</div>
          {profiles.length === 0 && <div className="endpoint-empty">{tx("暂无已保存配置")}</div>}
          {profiles.map((p) => (
            <div className="endpoint-row" key={"prof-" + p}>
              <span>{p}</span>
              <button className="btn btn-primary" onClick={() => send("connect:" + p)}>
                {tx("连接")}</button>
            </div>
          ))}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("加入新网络（WPA2 / 开放）")}</div>
          <div className="endpoint-join">
            <input
              className="fluent-input"
              placeholder={tx("网络名称 (SSID)")}
              value={joinSsid}
              onChange={(e) => setJoinSsid(e.target.value)}
            />
            <input
              className="fluent-input"
              placeholder={tx("密码（开放网络可留空）")}
              type="password"
              value={joinPass}
              onChange={(e) => setJoinPass(e.target.value)}
            />
            <button
              className="btn btn-primary"
              disabled={!joinSsid.trim()}
              onClick={() =>
                send("join:" + joinSsid.trim() + String.fromCharCode(0x1f) + joinPass)
              }
            >
              {tx("加入")}</button>
          </div>
        </div>

        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("导入企业 WLAN 配置（XML 路径或粘贴）")}</div>
          <div className="endpoint-join">
            <textarea
              className="fluent-input"
              style={{ minHeight: 72, width: "100%" }}
              placeholder={tx("WLANProfile XML 文件路径，或直接粘贴 XML")}
              value={wifiImport}
              onChange={(e) => setWifiImport(e.target.value)}
            />
            <button
              className="btn btn-primary"
              disabled={!wifiImport.trim()}
              onClick={() => send("import_profile:" + wifiImport.trim())}
            >
              {tx("导入配置")}</button>
          </div>
          <div className="endpoint-hint">{tx("用于企业/EAP 配置文件；证书交互仍可能需要系统向导")}</div>
        </div>
      </div>
    );
  }

  if (id === "network.vpn_uri") {
    const entries = parsePipeList(takeField(raw, "entries"));
    const active = new Set(parsePipeList(takeField(raw, "active")));
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新列表")}</button>
          <button className="btn" onClick={() => send("disconnect")}>{tx("全部断开")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统 VPN 页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {entries.length === 0 && <div className="endpoint-empty">{tx("暂无 VPN 条目")}</div>}
        {entries.map((name) => (
          <div className="endpoint-row" key={name}>
            <span>
              {name}
              {active.has(name) ? <span className="meta-chip">{tx("已连接")}</span> : null}
            </span>
            <div className="endpoint-actions">
              {active.has(name) ? (
                <button className="btn" onClick={() => send("hangup:" + name)}>{tx("断开")}</button>
              ) : (
                <button
                  className="btn btn-primary"
                  onClick={() => {
                    if (vpnUser.trim() || vpnPass) {
                      send(
                        "connect_auth:" +
                          name +
                          String.fromCharCode(0x1f) +
                          vpnUser.trim() +
                          String.fromCharCode(0x1f) +
                          vpnPass
                      );
                    } else {
                      send("connect:" + name);
                    }
                  }}
                >
                  {tx("连接")}</button>
              )}
            </div>
          </div>
        ))}
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("连接凭据（可选）")}</div>
          <div className="endpoint-join">
            <input
              className="input"
              placeholder={tx("用户名")}
              value={vpnUser}
              onChange={(e) => setVpnUser(e.target.value)}
            />
            <input
              className="input"
              type="password"
              placeholder={tx("密码")}
              value={vpnPass}
              onChange={(e) => setVpnPass(e.target.value)}
            />
          </div>
          <div className="endpoint-hint">{tx("留空则使用已保存凭据；交互式弹窗仍请用系统 VPN 页")}</div>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("新建 VPN（基础）")}</div>
          <div className="endpoint-join">
            <input
              className="input"
              placeholder={tx("名称")}
              value={vpnNewName}
              onChange={(e) => setVpnNewName(e.target.value)}
            />
            <input
              className="input"
              placeholder={tx("服务器")}
              value={vpnNewServer}
              onChange={(e) => setVpnNewServer(e.target.value)}
            />
            <FluentSelect
              className="fluent-select-compact"
              ariaLabel={tx("VPN 类型")}
              value={vpnNewType}
              onChange={setVpnNewType}
              options={[
                { value: "sstp", label: "SSTP" },
                { value: "ikev2", label: "IKEv2" },
                { value: "l2tp", label: "L2TP" },
                { value: "pptp", label: "PPTP" },
              ]}
            />
            <button
              className="btn btn-primary"
              disabled={!vpnNewName.trim() || !vpnNewServer.trim()}
              onClick={() =>
                send(
                  "create:" +
                    vpnNewName.trim() +
                    String.fromCharCode(0x1f) +
                    vpnNewServer.trim() +
                    String.fromCharCode(0x1f) +
                    vpnNewType
                )
              }
            >
              {tx("创建")}</button>
          </div>
          <div className="endpoint-hint">{tx("证书/EAP/预共享密钥等复杂配置请用系统向导")}</div>
        </div>
      </div>
    );
  }

  if (id === "devices.bluetooth_uri") {
    const power = takeField(raw, "power") ?? "unknown";
    const radio = takeField(raw, "radio") ?? "";
    const devices = parsePipeList(takeField(raw, "devices")).filter((d) => d && d !== "(none)");
    const nearby = parsePipeList(takeField(raw, "nearby")).filter((d) => d && d !== "(none)");
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("电源：")}{power}</span>
          {radio ? <span className="meta-chip">{radio}</span> : null}
          <button className="btn btn-primary" onClick={() => send("power:on")}>{tx("打开")}</button>
          <button className="btn" onClick={() => send("power:off")}>{tx("关闭")}</button>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          <button className="btn btn-primary" onClick={() => send("discover")}>{tx("扫描附近设备")}</button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("附近设备（应用内询查）")}</div>
          {nearby.length === 0 ? (
            <div className="endpoint-empty">{tx("暂无询查结果，请先扫描")}</div>
          ) : (
            nearby.map((d) => {
              const name = d.includes("@") ? d.slice(0, d.lastIndexOf("@")) : d;
              const addr = d.includes("@") ? d.slice(d.lastIndexOf("@") + 1) : "";
              return (
                <div className="endpoint-row" key={"near-" + d}>
                  <span>
                    {name}
                    {addr ? <span className="meta-chip">{addr}</span> : null}
                  </span>
                  <div className="endpoint-actions">
                    <button
                      className="btn btn-primary"
                      onClick={() =>
                        send(
                          "pair:" +
                            name +
                            (btPin.trim() ? String.fromCharCode(0x1f) + btPin.trim() : "")
                        )
                      }
                    >
                      {tx("配对")}</button>
                  </div>
                </div>
              );
            })
          )}
          <div className="endpoint-join">
            <input
              className="fluent-input"
              placeholder={tx("PIN（经典配对可选；留空则走 API 向导）")}
              value={btPin}
              onChange={(e) => setBtPin(e.target.value)}
            />
          </div>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("已配对 / 已连接设备")}</div>
          {devices.length === 0 ? (
            <div className="endpoint-empty">{tx("暂无已配对设备")}</div>
          ) : (
            devices.map((d) => {
              const label = d
                .replace("[connected*]", "")
                .replace("[paired]", "")
                .replace(/\*$/, "");
              return (
                <div className="endpoint-row" key={d}>
                  <span>
                    {label}
                    {d.includes("connected") ? <span className="meta-chip">{tx("已连接")}</span> : null}
                    {d.includes("[paired]") ? <span className="meta-chip">{tx("已配对")}</span> : null}
                  </span>
                  <div className="endpoint-actions">
                    <button className="btn" onClick={() => send("remove:" + label)}>
                      {tx("取消配对")}</button>
                  </div>
                </div>
              );
            })
          )}
        </div>
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("discovery:on")}>{tx("可被发现")}</button>
          <button className="btn" onClick={() => send("discovery:off")}>{tx("不可发现")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统蓝牙页（后备） ")}<IconExternal size={14} />
            </button>
          )}
          <button className="btn" onClick={() => send("pair:open")}>{tx("打开系统配对页（后备）")}</button>
        </div>
        <div className="endpoint-hint">
          {tx("应用内通过 BluetoothFindFirstDevice 询查 + BluetoothAuthenticateDevice 配对；部分 BLE/SSP 设备仍可能需要系统页")}</div>
      </div>
    );
  }

  if (id === "apps.default_apps_uri") {
    const parts = defaultAppAssociations(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新关联")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn btn-primary" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("更改默认应用 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {parts.length === 0 ? (
          <div className="endpoint-empty">{tx("尚未读取。点击“刷新关联”查看当前默认应用。")}</div>
        ) : (
          parts.map((p) => (
            <div className="endpoint-row" key={p}>
              <span>{p.replace(/=/g, " → ")}</span>
            </div>
          ))
        )}
        <div className="endpoint-hint">{tx("默认应用由 Windows 保护，这里只能查看，不能直接修改。")}</div>
      </div>
    );
  }

  if (id === "system.sound_endpoints") {
    const outs = parsePipeList(takeField(raw, "out"));
    const inns = parsePipeList(takeField(raw, "in"));
    const commsOuts = parsePipeList(takeField(raw, "comms_out"));
    const commsInns = parsePipeList(takeField(raw, "comms_in"));
    const exclusiveAllow = takeField(raw, "exclusive_allow") === "1";
    const exclusivePriority = takeField(raw, "exclusive_priority") === "1";
    const disableSysex = takeField(raw, "disable_sysex") === "1";
    const spatial = takeField(raw, "spatial") ?? "unknown";
    const shareMode = takeField(raw, "share_mode") ?? "";
    const row = (
      label: string,
      kind: "out" | "in" | "comms_out" | "comms_in",
      chip: string
    ) => {
      const star = label.endsWith("*");
      const name = star ? label.slice(0, -1) : label;
      const cmdPrefix =
        kind === "out"
          ? "default_out:"
          : kind === "in"
            ? "default_in:"
            : kind === "comms_out"
              ? "comms_out:"
              : "comms_in:";
      return (
        <div className="endpoint-row" key={kind + "-" + name}>
          <span>
            {name}
            {star ? <span className="meta-chip">{chip}</span> : null}
          </span>
          {!star && (
            <button className="btn btn-primary" onClick={() => send(cmdPrefix + name)}>
              {tx("设为")}{chip}
            </button>
          )}
        </div>
      );
    };
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新设备")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统声音页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("默认输出")}</div>
          {outs.length === 0 ? <div className="endpoint-empty">{tx("无输出设备")}</div> : outs.map((o) => row(o, "out", tx("默认")))}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("默认输入")}</div>
          {inns.length === 0 ? <div className="endpoint-empty">{tx("无输入设备")}</div> : inns.map((o) => row(o, "in", tx("默认")))}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("通信默认输出")}</div>
          {(commsOuts.length ? commsOuts : outs).map((o) => row(o, "comms_out", tx("通信")))}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("通信默认输入")}</div>
          {(commsInns.length ? commsInns : inns).map((o) => row(o, "comms_in", tx("通信")))}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("默认输出高级属性")}</div>
          <div className="endpoint-row">
            <span>{tx("允许应用独占控制此设备")}{shareMode ? <span className="meta-chip">{tx("引擎")} {shareMode}</span> : null}</span>
            <button className="btn btn-primary" onClick={() => send("exclusive_allow:" + (exclusiveAllow ? "0" : "1"))}>
              {exclusiveAllow ? tx("关闭允许独占") : tx("开启允许独占")}
            </button>
          </div>
          <div className="endpoint-row">
            <span>{tx("独占模式应用优先级")}</span>
            <button className="btn btn-primary" onClick={() => send("exclusive_priority:" + (exclusivePriority ? "0" : "1"))}>
              {exclusivePriority ? tx("关闭优先级") : tx("开启优先级")}
            </button>
          </div>
          <div className="endpoint-row">
            <span>{tx("禁用音频增强（SysFx）")}</span>
            <button className="btn btn-primary" onClick={() => send("disable_sysex:" + (disableSysex ? "0" : "1"))}>
              {disableSysex ? tx("恢复增强") : tx("禁用增强")}
            </button>
          </div>
          <div className="endpoint-row">
            <span>
              {tx("空间音效")}<span className="meta-chip">{spatial}</span>
            </span>
            <div className="endpoint-actions">
              <button className="btn" onClick={() => send("spatial:off")} disabled={spatial === "off"}>
                {tx("关闭")}</button>
              <button
                className="btn btn-primary"
                onClick={() => send("spatial:windows_sonic")}
                disabled={spatial === "windows_sonic"}
              >
                Windows Sonic
              </button>
            </div>
          </div>
          <div className="endpoint-hint">
            {tx("写入经 IPolicyConfig 属性并回读；厂商空间格式（Dolby 等）只读展示 GUID，不在应用内伪造切换。")}</div>
        </div>
      </div>
    );
  }

  if (id === "devices.printers_uri") {
    const names = raw.includes(":")
      ? parsePipeList(raw.split(":").slice(1).join(":").trim())
      : [];
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新打印机")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统打印机页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {names.length === 0 && <div className="endpoint-empty">{tx("未找到打印机")}</div>}
        {names.map((name) => (
          <div className="endpoint-row" key={name}>
            <span>{name}</span>
            <button className="btn btn-primary" onClick={() => send("default:" + name)}>
              {tx("设为默认")}</button>
          </div>
        ))}
      </div>
    );
  }

  if (id === "devices.device_manager") {
    const rows = parseDeviceSummary(raw);
    const q = deviceFilter.trim().toLowerCase();
    const shown = q
      ? rows.filter(
          (r) => r.name.toLowerCase().includes(q) || r.instanceId.toLowerCase().includes(q)
        )
      : rows;
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("设备")} {rows.length}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新设备列表")}</button>
          <input
            className="fluent-input"
            placeholder={tx("筛选设备名称或实例 ID")}
            value={deviceFilter}
            onChange={(e) => setDeviceFilter(e.target.value)}
          />
        </div>
        {rows.length === 0 && (
          <div className="endpoint-empty">
            {raw ? tx("尚未读取到设备列表，请点击“刷新设备列表”") : tx("暂无设备")}
          </div>
        )}
        {rows.length > 0 && shown.length === 0 && (
          <div className="endpoint-empty">{tx("没有匹配的设备")}</div>
        )}
        {shown.map((r) => (
          <div className="endpoint-row" key={r.instanceId}>
            <span>
              {r.name}
              <span className="meta-chip">{r.enabled ? tx("已启用") : tx("已禁用")}</span>
              <span className="endpoint-hint" style={{ display: "block" }}>{r.instanceId}</span>
            </span>
            <div className="endpoint-actions">
              {r.enabled ? (
                <button className="btn" onClick={() => send("disable:" + r.instanceId)}>
                  {tx("禁用")}</button>
              ) : (
                <button className="btn btn-primary" onClick={() => send("enable:" + r.instanceId)}>
                  {tx("启用")}</button>
              )}
            </div>
          </div>
        ))}
        <div className="endpoint-hint">
          {tx("启用/禁用经安全确认流程并记入操作历史；通常需要管理员权限。列表最多显示前 50 个当前存在的设备。")}</div>
      </div>
    );
  }


  if (id === "personalization.taskbar_corner_overflow") {
    const rows = parseTraySummary(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("托盘图标")} {rows.length}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          <button className="btn" onClick={() => send("promote_all")}>{tx("全部钉选")}</button>
          <button className="btn" onClick={() => send("overflow_all")}>{tx("全部溢出")}</button>
        </div>
        {rows.length === 0 && <div className="endpoint-empty">{tx("暂无托盘图标（可先刷新）")}</div>}
        {rows.map((r) => (
          <div className="endpoint-row" key={r.key}>
            <span>
              {r.name}
              <span className="meta-chip">{r.promoted ? tx("已钉选") : tx("溢出")}</span>
            </span>
            <div className="endpoint-actions">
              {r.promoted ? (
                <button className="btn" onClick={() => send("overflow:" + r.key)}>{tx("放入溢出")}</button>
              ) : (
                <button className="btn btn-primary" onClick={() => send("promote:" + r.key)}>{tx("钉选显示")}</button>
              )}
            </div>
          </div>
        ))}
        <div className="endpoint-hint">{tx("选择哪些托盘图标显示在任务栏角落；更改会记入操作历史并可恢复。")}</div>
      </div>
    );
  }

  if (id === "apps.video_playback") {
    const v = parseVideoPlayback(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
        </div>
        <div className="endpoint-row">
          <span>{tx("自动增强视频")}</span>
          <button className="btn btn-primary" onClick={() => send(v.enhance ? "enhance:off" : "enhance:on")}>
            {v.enhance ? tx("关闭") : tx("开启")}
          </button>
        </div>
        <div className="endpoint-row">
          <span>{tx("HDR 流媒体播放")}</span>
          <button className="btn btn-primary" onClick={() => send(v.hdr ? "hdr:off" : "hdr:on")}>
            {v.hdr ? tx("关闭") : tx("开启")}
          </button>
        </div>
        <div className="endpoint-row">
          <span>{tx("允许低分辨率以节省带宽")}</span>
          <button className="btn btn-primary" onClick={() => send(v.lowres ? "lowres:off" : "lowres:on")}>
            {v.lowres ? tx("关闭") : tx("开启")}
          </button>
        </div>
        <div className="endpoint-hint">{tx("更改会保存到当前用户的视频播放设置；编解码器相关选项仍可在系统设置中调整。")}</div>
      </div>
    );
  }

  if (id === "accounts.your_info_uri") {
    const user = takeField(raw, "user") ?? "(unknown)";
    const domain = takeField(raw, "domain") ?? "";
    const display = (takeField(raw, "display") ?? "").replace(/^'|'$/g, "");
    const emphasis = takeField(raw, "ui_emphasis") ?? "local_visible";
    const msa = takeField(raw, "msa_identities") ?? takeField(raw, "msa") ?? "unknown";
    const localFirst = emphasis === "local_visible";
    return (
      <div className="endpoint-panel">
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("本机账户摘要")}</div>
          <div className="endpoint-row"><span>{tx("用户")}</span><span>{user}{domain ? " @" + domain : ""}</span></div>
          {!!display && (<div className="endpoint-row"><span>{tx("显示名")}</span><span>{display}</span></div>)}
          <div className="endpoint-row"><span>{tx("MSA 线索")}</span><span>{msa}</span></div>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("Rudderset 界面偏好（不是 Windows 策略）")}</div>
          <div className="endpoint-hint">{localFirst ? tx("当前突出本地账户入口。更改微软账户、头像或登录方式仍需系统账户页。") : tx("当前偏微软账户引导观感。这不会修改 Windows 账户策略。")}</div>
          <div className="endpoint-toolbar">
            <button className="btn" onClick={() => onProposeChange("accounts.local_account_path", { type: "string", value: localFirst ? "microsoft_default" : "local_visible" })}>{localFirst ? tx("改为微软账户引导观感") : tx("改为突出本地账户")}</button>
            {detail.item.ms_settings_uri && (<button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>{tx("系统账户页")} <IconExternal size={14} /></button>)}
          </div>
        </div>
      </div>
    );
  }
  if (id === "accounts.other_users") {
    const rows = parseOtherUsersSummary(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("本机用户")} {rows.length}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统其他用户页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {rows.length === 0 && <div className="endpoint-empty">{tx("暂无用户列表")}</div>}
        {rows.map((r) => (
          <div className="endpoint-row" key={r.name}>
            <span>
              {r.name}
              <span className="meta-chip">{r.enabled ? tx("已启用") : tx("已禁用")}</span>
            </span>
            <div className="endpoint-actions">
              {r.enabled ? (
                <button className="btn" onClick={() => send("disable:" + r.name)}>{tx("禁用")}</button>
              ) : (
                <button className="btn btn-primary" onClick={() => send("active:" + r.name)}>{tx("启用")}</button>
              )}
            </div>
          </div>
        ))}
        <div className="endpoint-hint">{tx("仅本地账户启用/禁用（net user）；禁止禁用当前用户。创建微软账户仍走系统向导。")}</div>
      </div>
    );
  }

  if (id === "network.metered_connection") {
    const m = parseMetered(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
        </div>
        <div className="endpoint-row">
          <span>{tx("以太网按流量计费")}</span>
          <button className="btn btn-primary" onClick={() => send(m.ethernet ? "ethernet:unmetered" : "ethernet:metered")}>
            {m.ethernet ? tx("改为不计费") : tx("设为计费")}
          </button>
        </div>
        <div className="endpoint-row">
          <span>{tx("WLAN 按流量计费（默认媒体成本）")}</span>
          <button className="btn btn-primary" onClick={() => send(m.wifi ? "wifi:unmetered" : "wifi:metered")}>
            {m.wifi ? tx("改为不计费") : tx("设为计费")}
          </button>
        </div>
        <div className="endpoint-hint">{tx("设置按流量计费的连接（通常需管理员）。单个 Wi-Fi 的计费设置仍可在系统设置中调整。")}</div>
      </div>
    );
  }

  if (id === "system.battery_saver") {
    const m = raw.match(/dc_index=['"]?(0x[0-9a-fA-F]+|\d+)/);
    const dc = m?.[1] ?? "?";
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("节能阈值")} {dc === "?" ? tx("尚未读取") : dc}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
        </div>
        <div className="endpoint-actions" style={{ gap: 8, flexWrap: "wrap" }}>
          {[20, 30, 40, 50, 60, 70].map((pct) => (
            <button key={pct} className="btn" onClick={() => send("threshold:" + pct)}>
              {pct}%
            </button>
          ))}
        </div>
        <div className="endpoint-hint">{tx("设置电池电量低于所选百分比时自动开启节能模式。")}</div>
      </div>
    );
  }

  if (id === "update.windows_update_uri") {
    const wu = parseWindowsUpdateSummary(raw);
    const statusText = windowsUpdateStateLabel(wu.state, wu.count);
    const statusCls =
      wu.state === "up_to_date"
        ? "ok"
        : wu.state === "updates_available"
          ? "warn"
          : wu.state === "error"
            ? "warn"
            : "";
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className={"meta-chip" + (statusCls ? " " + statusCls : "")}>{statusText}</span>
          {wu.lastCheck && wu.lastCheck !== "never" ? (
            <span className="meta-chip">{tx("上次检查")} {wu.lastCheck}</span>
          ) : null}
          <button className="btn btn-primary" onClick={() => send("check")}>
            {tx("检查更新")}</button>
          <button className="btn" onClick={() => send("refresh")}>
            {tx("刷新摘要")}</button>
          {wu.items.length > 0 ? (
            <button className="btn btn-primary" onClick={() => send("install_all")} title={tx("需管理员才能安装")}>
              {tx("全部安装")} · {tx("需管理员")}</button>
          ) : null}
          <button className="btn" onClick={() => send("open")}>
            {tx("系统更新页（后备） ")}<IconExternal size={14} />
          </button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("待安装的更新（Windows Update Agent）")}</div>
          {wu.state === "idle" && wu.items.length === 0 ? (
            <div className="endpoint-empty">{tx("尚未检查。点击“检查更新”在应用内查询。")}</div>
          ) : wu.state === "up_to_date" && wu.items.length === 0 ? (
            <div className="endpoint-empty">{tx("已是最新，没有待安装的更新。")}</div>
          ) : wu.state === "error" && wu.items.length === 0 ? (
            <div className="endpoint-empty">{tx("检查失败")}{wu.note ? "：" + wu.note : ""}</div>
          ) : wu.items.length === 0 ? (
            <div className="endpoint-empty">{tx("暂无列表")}</div>
          ) : (
            wu.items.map((row) => (
              <div className="endpoint-row" key={row.updateId}>
                <span>
                  {row.title}
                  {row.sizeKb > 0 ? (
                    <span className="meta-chip">
                      {row.sizeKb >= 1024
                        ? (row.sizeKb / 1024).toFixed(1) + " MB"
                        : row.sizeKb + " KB"}
                    </span>
                  ) : null}
                </span>
                <div className="endpoint-actions">
                  <button
                    className="btn btn-primary"
                    title={tx("需管理员才能安装")}
                    onClick={() => send("install:" + row.updateId)}
                  >
                    {tx("安装")}</button>
                </div>
              </div>
            ))
          )}
        </div>
        <div className="endpoint-hint">
          {tx("在应用内检查并安装待装更新；系统更新页仅作后备。")}</div>
      </div>
    );
  }

  if (id === "update.history_uri") {
    const hist = parseUpdateHistorySummary(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("共")} {hist.total}  {tx("条")}</span>
          <span className="meta-chip">{tx("显示最近")} {hist.items.length}  {tx("条")}</span>
          {detail.item.ms_settings_uri ? (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统更新历史（后备） ")}<IconExternal size={14} />
            </button>
          ) : null}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("最近安装的更新（只读）")}</div>
          {hist.items.length === 0 ? (
            <div className="endpoint-empty">{tx("暂无历史记录")}</div>
          ) : (
            hist.items.map((row, idx) => (
              <div className="endpoint-row" key={row.date + "-" + idx + "-" + row.title}>
                <span>
                  <span className="meta-chip">{row.date || "?"}</span>
                  <span className="meta-chip">{updateHistoryResultLabel(row.result)}</span>
                  {row.title}
                </span>
              </div>
            ))
          )}
        </div>
        <div className="endpoint-hint">{tx("只读展示 WUA QueryHistory；卸载更新等破坏性操作不在此执行。")}</div>
      </div>
    );
  }

  if (id === "update.optional_updates") {
    const count = takeField(raw, "count") ?? "0";
    const itemsRaw = takeField(raw, "items") ?? "";
    const items = parsePipeList(itemsRaw).filter((d) => d && d !== "(none)");
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("可选/驱动：")}{count}</span>
          <button className="btn btn-primary" onClick={() => send("scan")}>{tx("扫描并列出")}</button>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新摘要")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => send("open")}>
              {tx("系统可选更新页（后备） ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("可安装的可选更新（WUA COM）")}</div>
          {items.length === 0 ? (
            <div className="endpoint-empty">{tx("暂无列表，请先扫描")}</div>
          ) : (
            items.map((row) => {
              const parts = row.split("|");
              const flag = parts[0] ?? "optional";
              const title = parts[1] ?? row;
              const updateId = parts[2] ?? "";
              return (
                <div className="endpoint-row" key={updateId || row}>
                  <span>
                    {title}
                    <span className="meta-chip">{flag}</span>
                  </span>
                  <div className="endpoint-actions">
                    <button
                      className="btn btn-primary"
                      disabled={!updateId}
                      onClick={() => send("install:" + updateId)}
                    >
                      {tx("安装")}</button>
                  </div>
                </div>
              );
            })
          )}
        </div>
        <div className="endpoint-hint">
          {tx("通过 Microsoft.Update.Session 搜索 IsOptional / BrowseOnly / Driver；安装会下载并调用 WUA Installer，需确认安全工作流")}</div>
      </div>
    );
  }


  if (id === "system.computer_name") {
    const active = takeField(raw, "active") ?? "?";
    const configured = takeField(raw, "configured") ?? "?";
    const pending = /reboot_pending\s*=\s*yes/i.test(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("当前活动")} {active}</span>
          <span className="meta-chip">{tx("已配置")} {configured}</span>
          {pending ? <span className="meta-chip warn">{tx("待重启生效")}</span> : null}
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
        </div>
        <div className="endpoint-row">
          <input
            className="text-input"
            placeholder={tx("新计算机名（最多15字符）")}
            id="rudderset-computer-name-input"
            defaultValue=""
            style={{ flex: 1, minWidth: 160 }}
          />
          <button
            className="btn btn-primary"
            onClick={() => {
              const el = document.getElementById("rudderset-computer-name-input") as HTMLInputElement | null;
              const name = (el?.value || "").trim();
              if (!name) return;
              send(name.startsWith("rename:") ? name : "rename:" + name);
            }}
          >
            {tx("重命名（需重启）")}</button>
        </div>
        <div className="endpoint-hint">
          {tx("调用 Rename-Computer，不会自动重启。历史恢复会写回旧名。需管理员权限。")}</div>
      </div>
    );
  }

  if (id === "apps.app_execution_aliases") {
    const m = raw.match(/app_aliases\s*\((\d+)\):\s*([^;]*)/i);
    const count = m?.[1] ?? "0";
    const names = (m?.[2] ?? "")
      .split("||")
      .map((s) => s.trim())
      .filter((s) => s && s !== "(none)");
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("别名")} {count}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新列表")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统应用执行别名页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {names.length === 0 && <div className="endpoint-empty">{tx("未找到 WindowsApps 别名桩")}</div>}
        {names.map((n) => (
          <div className="endpoint-row" key={n}>
            <span>{n}</span>
          </div>
        ))}
        <div className="endpoint-hint">{tx("仅列举本地别名桩；启用/禁用仍走系统页（无稳定可验证写路径）。")}</div>
      </div>
    );
  }


  if (id === "accessibility.keyboard_page") {
    const stickyOn = /sticky=1/.test(raw);
    const filterOn = /filter=1/.test(raw);
    const toggleOn = /toggle=1/.test(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新状态")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统键盘辅助页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("键盘辅助开关（SPI 写入并回读）")}</div>
          <div className="endpoint-row">
            <span>{tx("粘滞键")}</span>
            <div className="endpoint-actions">
              <button
                className={"fluent-toggle " + (stickyOn ? "checked" : "")}
                aria-label={tx("粘滞键")}
                onClick={() => send(stickyOn ? "sticky:off" : "sticky:on")}
              />
            </div>
          </div>
          <div className="endpoint-row">
            <span>{tx("筛选键")}</span>
            <div className="endpoint-actions">
              <button
                className={"fluent-toggle " + (filterOn ? "checked" : "")}
                aria-label={tx("筛选键")}
                onClick={() => send(filterOn ? "filter:off" : "filter:on")}
              />
            </div>
          </div>
          <div className="endpoint-row">
            <span>{tx("切换键")}</span>
            <div className="endpoint-actions">
              <button
                className={"fluent-toggle " + (toggleOn ? "checked" : "")}
                aria-label={tx("切换键")}
                onClick={() => send(toggleOn ? "toggle:off" : "toggle:on")}
              />
            </div>
          </div>
        </div>
        <div className="endpoint-hint">{tx("同分项「粘滞键 / 筛选键 / 切换键」仍可单独改；此处与 SPI 回读保持一致。")}</div>
      </div>
    );
  }

  if (id === "system.user_profiles") {
    const body = raw.includes("user_profiles:") ? raw.split("user_profiles:")[1] ?? raw : raw;
    const listPart = (body.split(";")[0] ?? "").trim();
    const rows = listPart && listPart !== "(none)" && listPart !== "(unavailable)"
      ? listPart.split("||").map((s) => s.trim()).filter(Boolean)
      : [];
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("配置文件")} {rows.length}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新列表")}</button>
          <button className="btn" onClick={() => send("open")}>{tx("打开系统对话框（后备）")}</button>
        </div>
        {rows.length === 0 && <div className="endpoint-empty">{tx("未列举到用户配置文件")}</div>}
        {rows.map((row) => {
          const [sid, path] = row.split("|");
          return (
            <div className="endpoint-row" key={row}>
              <span>{path || row}</span>
              <span className="meta-chip">{sid}</span>
            </div>
          );
        })}
        <div className="endpoint-hint">{tx("应用内只列举 ProfileList。删除/复制仍走系统对话框后备；Rudderset 永不在应用内删除配置文件。")}</div>
      </div>
    );
  }

  if (id === "personalization.fonts_installed") {
    const meta = raw.includes("fonts_installed:") ? (raw.split(";")[0] ?? raw) : raw;
    const namesMatch = raw.match(/;s*names=([^;]*)/);
    const namesRaw = namesMatch?.[1]?.trim() ?? "";
    const allNames = namesRaw
      ? namesRaw.split("||").map((s) => s.trim()).filter(Boolean)
      : [];
    const q = fontFilter.trim().toLowerCase();
    const names = q
      ? allNames.filter((n) => n.toLowerCase().includes(q))
      : allNames;
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{meta.replace(/^fonts_installed:s*/, "")}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新列表")}</button>
          <button className="btn" onClick={() => send("open")}>{tx("打开 Fonts 文件夹（后备）")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统字体页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        <div className="endpoint-toolbar">
          <input
            className="fluent-input"
            placeholder={tx("筛选字体名称…")}
            value={fontFilter}
            onChange={(e) => setFontFilter(e.target.value)}
          />
          <span className="meta-chip">{tx("显示")} {names.length}/{allNames.length}</span>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("安装字体（需确认，写入历史）")}</div>
          <div className="endpoint-toolbar">
            <input
              className="fluent-input"
              placeholder={tx("字体文件完整路径 .ttf/.otf/.ttc/.fon")}
              value={fontInstallPath}
              onChange={(e) => setFontInstallPath(e.target.value)}
            />
            <button
              className="btn btn-primary"
              onClick={() => {
                const path = fontInstallPath.trim();
                if (!path) return;
                if (!window.confirm(tx("确认安装字体？\n") + path)) return;
                send("install:" + path);
              }}
            >
              {tx("确认安装")}</button>
          </div>
        </div>
        {names.length === 0 && <div className="endpoint-empty">{tx("未列举到字体名称")}</div>}
        <div className="endpoint-list" style={{ maxHeight: 280, overflow: "auto" }}>
          {names.map((name) => (
            <div className="endpoint-row" key={name}>
              <span>{name}</span>
              <button
                className="btn"
                onClick={() => {
                  const typed = window.prompt(
                    tx("卸载字体需二次确认。\n请输入完整注册表显示名以确认卸载（开发中请勿删系统字体）：\n") + name,
                    ""
                  );
                  if (typed !== name) return;
                  if (!window.confirm(tx("最后确认：卸载字体\n") + name + tx("\n此操作不可自动恢复源文件。"))) return;
                  send("confirm_uninstall:" + name);
                }}
              >
                {tx("卸载…")}</button>
            </div>
          ))}
        </div>
        <div className="endpoint-hint">
          {tx("应用内列举注册表字体名称；install 经确认复制到 Fonts 并注册；confirm_uninstall 需输入完整名称二次确认，并拒绝常见系统字体。open 仅为 Fonts 文件夹后备，不算字体管理本身。开发中不要删除字体。")}</div>
      </div>
    );
  }

  if (id === "network.advanced_sharing") {
    const discovery = takeField(raw, "discovery") ?? "?";
    const fileshare = takeField(raw, "fileshare") ?? "?";
    const publicfolder = takeField(raw, "publicfolder") ?? "?";
    const password = takeField(raw, "password") ?? "?";
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("发现：")}{discovery}</span>
          <span className="meta-chip">{tx("文件共享：")}{fileshare}</span>
          <span className="meta-chip">{tx("公共文件夹：")}{publicfolder}</span>
          <span className="meta-chip">{tx("密码保护：")}{password}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("应用内开关（需管理员，均回读验证）")}</div>
          <div className="endpoint-row">
            <span>{tx("网络发现")}</span>
            <div className="endpoint-actions">
              <button className="btn btn-primary" onClick={() => send("discovery:on")}>{tx("开启")}</button>
              <button className="btn" onClick={() => send("discovery:off")}>{tx("关闭")}</button>
            </div>
          </div>
          <div className="endpoint-row">
            <span>{tx("文件和打印机共享")}</span>
            <div className="endpoint-actions">
              <button className="btn btn-primary" onClick={() => send("fileshare:on")}>{tx("开启")}</button>
              <button className="btn" onClick={() => send("fileshare:off")}>{tx("关闭")}</button>
            </div>
          </div>
          <div className="endpoint-row">
            <span>{tx("公共文件夹共享")}</span>
            <div className="endpoint-actions">
              <button className="btn btn-primary" onClick={() => send("publicfolder:on")}>{tx("开启")}</button>
              <button className="btn" onClick={() => send("publicfolder:off")}>{tx("关闭")}</button>
            </div>
          </div>
          <div className="endpoint-row">
            <span>{tx("密码保护共享")}</span>
            <div className="endpoint-actions">
              <button className="btn btn-primary" onClick={() => send("password:on")}>{tx("开启")}</button>
              <button className="btn" onClick={() => send("password:off")}>{tx("关闭")}</button>
            </div>
          </div>
        </div>
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("open")}>
            {tx("旧界面后备（非本项实现） ")}<IconExternal size={14} />
          </button>
        </div>
        <div className="endpoint-hint">
          {tx("发现/文件共享：防火墙规则组回读。公共文件夹：ISharingConfigurationManager。密码保护：LSA EveryoneIncludesAnonymous + RestrictNullSessAccess。open 仅后备。")}</div>
      </div>
    );
  }

  if (id === "privacy.search_windows") {
    const service = takeField(raw, "service") ?? "?";
    const included = parsePipeList(takeField(raw, "included"));
    const excluded = parsePipeList(takeField(raw, "excluded"));
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">WSearch：{service}</span>
          <span className="meta-chip">{tx("包含")} {included.length}</span>
          <span className="meta-chip">{tx("排除")} {excluded.length}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          <button className="btn" onClick={() => send("rebuild")}>{tx("请求重建索引")}</button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("包含路径")}</div>
          <div className="endpoint-list" style={{ maxHeight: 160, overflow: "auto" }}>
            {included.length === 0 ? <div className="endpoint-hint">{tx("（无）")}</div> : included.map((p) => (
              <div className="endpoint-row" key={"inc-" + p}>
                <span>{p}</span>
                <button className="btn" onClick={() => send("exclude:" + p)}>{tx("排除")}</button>
              </div>
            ))}
          </div>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("排除路径")}</div>
          <div className="endpoint-list" style={{ maxHeight: 160, overflow: "auto" }}>
            {excluded.length === 0 ? <div className="endpoint-hint">{tx("（无）")}</div> : excluded.map((p) => (
              <div className="endpoint-row" key={"exc-" + p}>
                <span>{p}</span>
                <button className="btn" onClick={() => send("include:" + p)}>{tx("重新包含")}</button>
              </div>
            ))}
          </div>
        </div>
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("open")}>
            {tx("索引选项旧对话框（文件类型等后备） ")}<IconExternal size={14} />
          </button>
        </div>
        <div className="endpoint-hint">
          {tx("写入经 ISearchCrawlScopeManager（AddUserScopeRule + SaveAll）并 IncludedInCrawlScope 回读；列举优先 EnumerateScopeRules，失败时只读 WorkingSetRules 持久化镜像。open/srchadmin 仅后备，不算完整索引管理本身。")}</div>
      </div>
    );
  }

  if (id === "advanced.cleanmgr") {
    const categories = parsePipeList(takeField(raw, "items")).map((row) => {
      const parts = row.split("|");
      return { key: parts[0] || "?", display: parts[1] || parts[0] || "?" };
    });
    const n = takeField(raw, "categories") ?? String(categories.length);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("类别")} {n}</span>
          <button className="btn" onClick={() => send("scan")}>{tx("扫描类别")}</button>
          <button className="btn" onClick={() => send("open")}>
            {tx("打开 cleanmgr 交互窗口（后备） ")}<IconExternal size={14} />
          </button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("VolumeCaches 清理类别（只列举，不删除）")}</div>
          <div className="endpoint-list" style={{ maxHeight: 280, overflow: "auto" }}>
            {categories.length === 0 ? (
              <div className="endpoint-hint">{tx("尚未扫描或无类别")}</div>
            ) : (
              categories.map((c) => (
                <div className="endpoint-row" key={c.key}>
                  <span>{c.display}</span>
                  <span className="meta-chip">{c.key}</span>
                </div>
              ))
            )}
          </div>
        </div>
        <div className="endpoint-hint">
          {tx("应用内仅扫描列举注册表 VolumeCaches 类别，不调用 Purge，不会静默删除文件。实际清理请用 cleanmgr 交互窗口后备并由你确认。")}</div>
      </div>
    );
  }

  if (id === "network.adapter_advanced") {
    const global6 = takeField(raw, "global6") ?? "?";
    const items = parsePipeList(takeField(raw, "items"));
    const rows = items.map((row) => {
      const parts = row.split("|");
      return { name: parts[0] || "?", component: parts[1] || "?", state: parts[2] || "?" };
    });
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <span className="meta-chip">{tx("全局 IPv6：")}{global6}</span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          <button className="btn btn-primary" onClick={() => send("ipv6_enabled")}>{tx("全局启用 IPv6")}</button>
          <button className="btn" onClick={() => send("ipv6_disabled")}>{tx("全局禁用 IPv6")}</button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("适配器协议绑定（NetAdapterBinding）")}</div>
          <div className="endpoint-list" style={{ maxHeight: 240, overflow: "auto" }}>
            {rows.length === 0 ? <div className="endpoint-hint">{tx("（无）")}</div> : rows.map((r) => (
              <div className="endpoint-row" key={r.name + r.component}>
                <span>{r.name} · {r.component} · {r.state}</span>
                <div className="endpoint-actions">
                  <button className="btn btn-primary" onClick={() => send("bind:" + r.name + ":" + r.component + ":on")}>{tx("开")}</button>
                  <button className="btn" onClick={() => send("bind:" + r.name + ":" + r.component + ":off")}>{tx("关")}</button>
                </div>
              </div>
            ))}
          </div>
        </div>
        <div className="endpoint-hint">
          {tx("IPv4=ms_tcpip，IPv6=ms_tcpip6；另列 ms_server/ms_msclient 等。全局 DisabledComponents 可能需重启。驱动专有属性仍可能需 ncpa.cpl。")}</div>
      </div>
    );
  }


  if (id === "system.sound_volume_mixer") {
    const rows = parseMixerSummary(raw);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新会话")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统音量混合器页 ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {rows.length === 0 ? (
          <div className="endpoint-empty">{tx("暂无音频会话（可先播放声音后刷新）")}</div>
        ) : (
          rows.map((row) => (
            <div className="endpoint-row" key={row.pid + "-" + row.name}>
              <span>
                {row.name}
                <span className="meta-chip">pid {row.pid}</span>
                <span className="meta-chip">{row.vol}%</span>
                {row.mute ? <span className="meta-chip">{tx("静音")}</span> : null}
              </span>
              <div className="endpoint-actions">
                <button className="btn" onClick={() => send("volume:" + row.pid + ":" + Math.max(0, row.vol - 10))}>-10</button>
                <button className="btn" onClick={() => send("volume:" + row.pid + ":" + Math.min(100, row.vol + 10))}>+10</button>
                <button className="btn btn-primary" onClick={() => send("mute:" + row.pid + ":" + (row.mute ? "0" : "1"))}>
                  {row.mute ? tx("取消静音") : tx("静音")}
                </button>
              </div>
            </div>
          ))
        )}
        <div className="endpoint-hint">
          {tx("通过 IAudioSessionManager2 读写默认播放设备上的会话音量/静音并回读；不是打开系统页假装完成。")}</div>
      </div>
    );
  }

  if (id === "system.display_topology") {
    const rows = parseDisplayTopology(raw);
    const primary = rows.find((r) => r.primary);
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar">
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新显示器")}</button>
          {detail.item.ms_settings_uri && (
            <button className="btn" onClick={() => onOpenUri(detail.item.ms_settings_uri!)}>
              {tx("系统显示页（后备） ")}<IconExternal size={14} />
            </button>
          )}
        </div>
        {rows.length === 0 ? (
          <div className="endpoint-empty">{tx("未枚举到活动显示器")}</div>
        ) : (
          rows.map((row) => (
            <div className="endpoint-row" key={row.device}>
              <span>
                {row.label}
                {row.mode ? <span className="meta-chip">{row.mode}</span> : null}
                <span className="meta-chip">
                  pos {row.x},{row.y}
                </span>
                <span className="meta-chip">{tx("方向")} {row.orientation}°</span>
                {row.primary ? <span className="meta-chip">{tx("主显示器")}</span> : null}
                <span className="meta-chip">{row.device}</span>
              </span>
              <span className="endpoint-actions">
                {!row.primary && (
                  <button className="btn btn-primary" onClick={() => send("primary:" + row.device)}>
                    {tx("设为主显示器")}</button>
                )}
                {!row.primary && primary && (
                  <>
                    <button className="btn" onClick={() => send("place:" + row.device + ":left_of:" + primary.device)}>{tx("左侧")}</button>
                    <button className="btn" onClick={() => send("place:" + row.device + ":right_of:" + primary.device)}>{tx("右侧")}</button>
                    <button className="btn" onClick={() => send("place:" + row.device + ":above:" + primary.device)}>{tx("上方")}</button>
                    <button className="btn" onClick={() => send("place:" + row.device + ":below:" + primary.device)}>{tx("下方")}</button>
                  </>
                )}
                <FluentSelect
                  className="fluent-select-compact"
                  ariaLabel={tx("显示器方向")}
                  value={String(row.orientation)}
                  onChange={(v) => send("orient:" + row.device + ":" + v)}
                  options={[
                    { value: "0", label: "0°" },
                    { value: "90", label: "90°" },
                    { value: "180", label: "180°" },
                    { value: "270", label: "270°" },
                  ]}
                />
              </span>
            </div>
          ))
        )}
        <div className="endpoint-hint">
          {tx("应用内可设主屏、相对位置（相对主屏的左/右/上/下）与方向（0/90/180/270），写入后回读校验。主屏固定在 (0,0)。这不是系统那种拖拽画布编辑器；分辨率见「显示器分辨率」项。系统显示页仅作后备。")}</div>
      </div>
    );
  }


    return null;
};


function ensureCustomOption(options: SelectOption[]): SelectOption[] {
  if (options.some((o) => o.value === "custom")) return options;
  return [
    ...options,
    { value: "custom", label_zh: tx("自定义 DNS…"), label_en: "Custom DNS" },
  ];
}

const DnsProfileControl: React.FC<{
  settingId: string;
  options: SelectOption[];
  currentValue: string;
  onProposeChange: (settingId: string, value: SettingValue, simulateFailure?: boolean) => void;
}> = ({ settingId, options, currentValue, onProposeChange }) => {
  const opts = useMemo(() => ensureCustomOption(options), [options]);
  const selected = selectControlValue(currentValue, opts, "dhcp");
  const [mode, setMode] = useState(selected);
  const [fields, setFields] = useState<DnsCustomFields>(() => {
    const parsed = parseDnsCustom(currentValue);
    if (parsed) return parsed;
    if (selected === "custom") return dnsFieldsFromSummary(currentValue);
    return { ...EMPTY_DNS_CUSTOM };
  });
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const next = selectControlValue(currentValue, opts, "dhcp");
    setMode(next);
    const parsed = parseDnsCustom(currentValue);
    if (parsed) setFields(parsed);
    else if (next === "custom") setFields(dnsFieldsFromSummary(currentValue));
  }, [currentValue, opts]);

  const selectOptions = opts.map((o) => ({ value: o.value, label: locOptionLabel(o) }));

  return (
    <div className="dns-control">
      <FluentSelect
        className="fluent-select"
        ariaLabel={tx("DNS 方案")}
        value={mode}
        onChange={(v) => {
          setMode(v);
          setError(null);
          if (v === "custom") {
            if (!fields.v4Primary && !fields.v6Primary) {
              setFields(dnsFieldsFromSummary(currentValue));
            }
            return;
          }
          onProposeChange(settingId, { type: "string", value: v });
        }}
        options={selectOptions}
      />
      {mode === "custom" && (
        <div className="dns-custom-panel">
          <div className="dns-custom-grid">
            <label className="dns-field">
              <span>{tx("IPv4 首选")}</span>
              <input
                className="fluent-input"
                inputMode="decimal"
                placeholder={tx("例如 1.1.1.1")}
                value={fields.v4Primary}
                onChange={(e) => setFields({ ...fields, v4Primary: e.target.value })}
              />
            </label>
            <label className="dns-field">
              <span>{tx("IPv4 备用")}</span>
              <input
                className="fluent-input"
                inputMode="decimal"
                placeholder={tx("例如 1.0.0.1")}
                value={fields.v4Secondary}
                onChange={(e) => setFields({ ...fields, v4Secondary: e.target.value })}
              />
            </label>
            <label className="dns-field">
              <span>{tx("IPv6 首选")}</span>
              <input
                className="fluent-input"
                placeholder={tx("例如 2606:4700:4700::1111")}
                value={fields.v6Primary}
                onChange={(e) => setFields({ ...fields, v6Primary: e.target.value })}
              />
            </label>
            <label className="dns-field">
              <span>{tx("IPv6 备用")}</span>
              <input
                className="fluent-input"
                placeholder={tx("例如 2606:4700:4700::1001")}
                value={fields.v6Secondary}
                onChange={(e) => setFields({ ...fields, v6Secondary: e.target.value })}
              />
            </label>
          </div>
          {error ? <div className="dns-custom-error">{error}</div> : null}
          <div className="dns-custom-actions">
            <button
              type="button"
              className="btn btn-primary"
              onClick={() => {
                const err = validateDnsCustomFields(fields);
                if (err) {
                  setError(err);
                  return;
                }
                setError(null);
                onProposeChange(settingId, {
                  type: "string",
                  value: encodeDnsCustom(fields),
                });
              }}
            >
              {tx("应用自定义 DNS")}</button>
            <span className="endpoint-hint" style={{ marginTop: 0 }}>
              {tx("经预览确认后写入，支持快照恢复。")}</span>
          </div>
        </div>
      )}
    </div>
  );
};

const ENDPOINT_IDS = new Set([
  "accessibility.keyboard_page",
  "system.user_profiles",
  "personalization.fonts_installed",
  "advanced.cleanmgr",
  "network.wifi_uri",
  "network.vpn_uri",
  "system.sound_endpoints",
  "devices.printers_uri",
  "devices.bluetooth_uri",
  "apps.default_apps_uri",
  "devices.device_manager",
  "update.optional_updates",
  "update.windows_update_uri",
  "update.history_uri",
  "personalization.taskbar_corner_overflow",
  "apps.video_playback",
  "accounts.other_users",
  "accounts.your_info_uri",
  "network.metered_connection",
  "system.battery_saver",
  "network.advanced_sharing",
  "privacy.search_windows",
  "network.adapter_advanced",
  "system.sound_volume_mixer",
  "system.display_topology",
  "system.computer_name",
  "apps.app_execution_aliases",
  "system.focus_session_duration",
  "gaming.xbox_networking",
  "system.troubleshoot",
  "apps.startup_impact_view",
  "apps.installed_apps_uri",
]);

export const SettingCard: React.FC<Props> = ({
  detail,
  onProposeChange,
  onOpenUri,
  onToggleFavorite,
  highlighted = false,
  onQuickApply,
  resolveStartupIcon,
}) => {
  const { item, current_value, is_favorite } = detail;
  // The IP-printer field reads back the printer list, not the typed address,
  // so never prefill it with that summary (the backend would reject it).
  const [textDraft, setTextDraft] = useState(
    item.id !== "devices.printers_add_by_ip" && current_value.type === "string"
      ? current_value.value
      : ""
  );
  const st = statusLabelFor(item.status) ?? { text: item.status, cls: "badge-readonly" };
  const isEndpoint = ENDPOINT_IDS.has(item.id);
  const currentLabel = useMemo(() => friendlyCurrent(detail), [detail]);

  return (
    <div
      id={"setting-" + item.id}
      className={
        "setting-card" +
        (isEndpoint ? " setting-card-endpoint" : "") +
        (highlighted ? " setting-card-focus" : "")
      }
    >
      <div className="setting-info">
        <div className="setting-title-row">
          <span className="setting-title">{locTitle(item)}</span>
          <span
            className={"risk-dot risk-" + item.risk_level.toLowerCase()}
            title={riskLabel(item.risk_level, isEnglishUi())}
            aria-label={riskLabel(item.risk_level, isEnglishUi())}
          />
          <span className={"badge setting-status-badge " + st.cls}>{st.text}</span>
          {item.permission_scope === "ADMIN" && item.id !== "update.windows_update_uri" && (
            <span className="badge badge-uri setting-extra-badge">{tx("需管理员")}</span>
          )}
          {item.recoverable && (
            <span className="badge setting-extra-badge" style={{ background: "var(--bg-input)", color: "var(--text-muted)" }}>
              {tx("可快照恢复")}</span>
          )}
          <button
            className="btn btn-ghost"
            title={is_favorite ? tx("取消收藏") : tx("收藏此设置")}
            style={{ color: is_favorite ? "#f7c948" : "var(--text-muted)", padding: "2px 5px" }}
            onClick={() => onToggleFavorite(item.id)}
          >
            <IconStar size={14} filled={is_favorite} />
          </button>
        </div>

        <div className="setting-desc setting-extra">{locVisibleDescription(item)}</div>
        <div className="setting-meta-row setting-extra">
          {item.subcategory_zh ? <span className="meta-chip">{locSubcategory(item)}</span> : null}
          {item.value_source_hint_zh ? (
            <span className="meta-chip">{tx("来源：")}{locSourceHint(item.value_source_hint_zh)}</span>
          ) : null}
          {item.requires_restart ? <span className="meta-chip warn">{tx("可能需要重启/注销")}</span> : null}
          {item.policy_may_lock ? <span className="meta-chip">{tx("可能被策略锁定")}</span> : null}
        </div>

        <div className="setting-meta">
          <span>{tx("当前：")}{currentLabel}</span>
        </div>
        <details className="setting-details">
          <summary>{tx("详情")}</summary>
          <div className="setting-details-body">
            {current_value.type === "string" && isWifiPayload(current_value.value) ? (
              <div className="setting-details-row">
                <span className="setting-details-label">{tx("原始值")}</span>
                <code style={{ overflowWrap: "anywhere" }}>{current_value.value}</code>
                <button type="button" className="btn btn-sm" onClick={() => void navigator.clipboard?.writeText(current_value.value)}>{tx("复制")}</button>
              </div>
            ) : null}
            <div className="setting-details-row">
              <span className="setting-details-label">Setting ID</span>
              <code>{item.id}</code>
              <button type="button" className="btn btn-sm" onClick={() => void navigator.clipboard?.writeText(item.id)}>{tx("复制")}</button>
            </div>
            {item.registry_or_api_hint ? (
              <div className="setting-details-row">
                <span className="setting-details-label">{tx("注册表 / API")}</span>
                <code title={locSourceHint(item.registry_or_api_hint)}>{locSourceHint(item.registry_or_api_hint)}</code>
                <button type="button" className="btn btn-sm" onClick={() => void navigator.clipboard?.writeText(item.registry_or_api_hint)}>{tx("复制")}</button>
              </div>
            ) : null}
            {item.value_source_hint_zh ? (
              <div className="setting-details-row">
                <span className="setting-details-label">{tx("回读来源")}</span>
                <span>{locSourceHint(item.value_source_hint_zh)}</span>
              </div>
            ) : null}
            {!isAdvancedUi() && locDescription(item) && locVisibleDescription(item) !== locDescription(item) ? (
              <div className="setting-details-row">
                <span className="setting-details-label">{tx("原始说明")}</span>
                <span>{locDescription(item)}</span>
              </div>
            ) : null}
          </div>
        </details>

        {isEndpoint && (
          <EndpointPanel
            detail={detail}
            onProposeChange={onProposeChange}
            onOpenUri={onOpenUri}
            onQuickApply={onQuickApply}
            resolveStartupIcon={resolveStartupIcon}
          />
        )}
      </div>

      {!isEndpoint && (
      <div className="setting-control">
        {item.control.kind === "toggle" && (
          <button
            className={"fluent-toggle " + (current_value.type === "bool" && current_value.value ? "checked" : "")}
            aria-label={locTitle(item)}
            onClick={() =>
              onProposeChange(item.id, {
                type: "bool",
                value: !(current_value.type === "bool" && current_value.value),
              })
            }
          />
        )}

        {item.control.kind === "select" && (
          item.id === "network.dns_profile" || item.id === "network.dns_custom" ? (
            <DnsProfileControl
              settingId={item.id}
              options={item.control.options}
              currentValue={current_value.type === "string" ? current_value.value : ""}
              onProposeChange={onProposeChange}
            />
          ) : (
            <FluentSelect
              className="fluent-select"
              ariaLabel={locTitle(item)}
              value={
                current_value.type === "string"
                  ? selectControlValue(current_value.value, item.control.options)
                  : item.control.options[0]?.value ?? ""
              }
              onChange={(v) =>
                onProposeChange(item.id, { type: "string", value: v })
              }
              options={item.control.options.map((opt) => ({
                value: opt.value,
                label: locOptionLabel(opt),
              }))}
            />
          )
        )}

        {item.control.kind === "range" && (() => {
          const min = item.control.min;
          const max = item.control.max;
          const value = current_value.type === "int" ? current_value.value : min;
          const pct = max > min ? Math.max(0, Math.min(100, ((value - min) / (max - min)) * 100)) : 0;
          return (
            <div className="range-control">
              <input
                type="range"
                min={min}
                max={max}
                step={item.control.step}
                value={value}
                aria-label={locTitle(item)}
                style={{ ["--range-fill" as string]: `${pct}%` } as React.CSSProperties}
                onChange={(e) =>
                  onProposeChange(item.id, { type: "int", value: Number(e.target.value) })
                }
              />
              <span className="range-value-pill">
                {value}
                {locControlText(item.control.unit)}
              </span>
            </div>
          );
        })()}

        {item.control.kind === "text" && (
          <div style={{ display: "flex", gap: 6 }}>
            <input
              className="fluent-input"
              style={{ width: 175 }}
              placeholder={locControlText(item.control.placeholder)}
              value={textDraft}
              onChange={(e) => setTextDraft(e.target.value)}
            />
            <button
              className="btn btn-primary"
              onClick={() => onProposeChange(item.id, { type: "string", value: textDraft })}
            >
              {tx("应用")}</button>
          </div>
        )}

        {item.control.kind === "action" && (() => {
          const command = actionCommandFor(item.id);
          if (command === null) {
            return (
              <span className="badge badge-readonly" title={tx("此操作尚未绑定后端命令")}>
                {tx("未绑定操作命令")}</span>
            );
          }
          return (
            <button
              className="btn btn-primary"
              onClick={() => onProposeChange(item.id, { type: "string", value: command })}
            >
              {locControlText(item.control.action_label)}
            </button>
          );
        })()}

        {item.control.kind === "uri_link" && item.ms_settings_uri && (
          <button className="btn" onClick={() => onOpenUri(item.ms_settings_uri!)}>
            <span>{tx("跳转到 Windows 设置")}</span>
            <IconExternal size={14} />
          </button>
        )}

        {item.control.kind === "read_only" && (
          <span className="badge badge-readonly">{tx("只读状态")}</span>
        )}
      </div>
      )}
    </div>
  );
};
