import React, { useEffect, useState } from "react";
import type { SettingDetail, SettingValue } from "../types";
import {
  formatBytesHuman,
  parseDiskCleanupV2Summary,
  parseFocusSessionSummary,
  parseFontsDetailedSummary,
  parseInstalledAppsV2Summary,
  parseStartupItemsSummary,
  parseTroubleshootSummary,
  parseXboxNetworkingSummary,
} from "../actionCommands";
import { tx, txBackend } from "../locale";
import { startupNeedsConfirmation } from "../operationPolicy";

export const IN_APP_PANEL_IDS = new Set([
  "system.focus_session_duration",
  "gaming.xbox_networking",
  "personalization.fonts_installed",
  "advanced.cleanmgr",
  "system.troubleshoot",
  "apps.startup_impact_view",
  "apps.installed_apps_uri",
]);

interface PanelProps {
  detail: SettingDetail;
  onProposeChange: (settingId: string, value: SettingValue) => void;
  /** Low-risk current-user startup toggles: apply immediately and offer undo. */
  onQuickApply?: (
    settingId: string,
    value: SettingValue,
    undoValue: SettingValue,
    successMessage: string
  ) => void;
  /** Resolve a shell icon for a startup command; returns a data URL or null. */
  resolveStartupIcon?: (command: string) => Promise<string | null>;
}

const FOCUS_PRESETS = [15, 25, 30, 45, 60, 90];

const TROUBLESHOOT_PACKS: Array<{ id: string; labelZh: string }> = [
  { id: "network", labelZh: "网络诊断与修复" },
  { id: "audio", labelZh: "音频诊断与修复" },
  { id: "windows_update", labelZh: "Windows 更新诊断" },
  { id: "bluetooth", labelZh: "蓝牙诊断与修复" },
  { id: "print_spooler", labelZh: "打印后台处理诊断" },
];

function stripFontSuffix(displayName: string): string {
  return displayName.replace(/\s*\((TrueType|OpenType|All res)\)\s*$/i, "").trim();
}

export const InAppFeaturePanel: React.FC<PanelProps> = ({
  detail,
  onProposeChange,
  onQuickApply,
  resolveStartupIcon,
}) => {
  const id = detail.item.id;
  const raw = detail.current_value.type === "string" ? detail.current_value.value : "";
  const send = (command: string) => onProposeChange(id, { type: "string", value: command });

  // Focus Session state
  const [customMinutes, setCustomMinutes] = useState("25");
  const [nowSec, setNowSec] = useState(() => Math.floor(Date.now() / 1000));

  // Fonts state
  const [fontFilter, setFontFilter] = useState("");
  const [fontScope, setFontScope] = useState<"all" | "user" | "system">("all");
  const [fontSample, setFontSample] = useState("The quick brown fox 123456 — 敏捷的棕色狐狸");
  const [fontInstallPath, setFontInstallPath] = useState("");

  // Disk Cleanup state
  const [selectedCleanIds, setSelectedCleanIds] = useState<string[]>([
    "user_temp",
    "recycle_bin",
    "thumb_cache",
  ]);

  // Troubleshoot state
  const [selectedPack, setSelectedPack] = useState<string>("network");

  // Startup apps state
  const [startupFilter, setStartupFilter] = useState("");
  const [startupSort, setStartupSort] = useState<"name" | "status">("name");
  const [startupIcons, setStartupIcons] = useState<Record<string, string>>({});

  // Installed apps state
  const [appFilter, setAppFilter] = useState("");

  const focusInfo = id === "system.focus_session_duration" ? parseFocusSessionSummary(raw) : null;

  useEffect(() => {
    if (id !== "apps.startup_impact_view" || !resolveStartupIcon) return;
    const rows = parseStartupItemsSummary(raw);
    const q = startupFilter.trim().toLowerCase();
    const filtered = rows.filter(
      (r) =>
        !q ||
        r.name.toLowerCase().includes(q) ||
        r.command.toLowerCase().includes(q) ||
        r.scope.toLowerCase().includes(q)
    );
    let cancelled = false;
    void (async () => {
      const next: Record<string, string> = {};
      // Read latest cache via functional pattern by snapshotting once up front.
      let missing: string[] = [];
      setStartupIcons((prev) => {
        missing = filtered
          .map((r) => r.command)
          .filter((cmd) => cmd && prev[cmd] === undefined)
          .slice(0, 40);
        return prev;
      });
      for (const cmd of missing) {
        try {
          const url = await resolveStartupIcon(cmd);
          next[cmd] = url || "";
        } catch {
          next[cmd] = "";
        }
      }
      if (!cancelled && Object.keys(next).length) {
        setStartupIcons((prev) => ({ ...prev, ...next }));
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [id, raw, startupFilter, startupSort, resolveStartupIcon]);


  useEffect(() => {
    if (!focusInfo?.active) return;
    const timer = window.setInterval(() => {
      setNowSec(Math.floor(Date.now() / 1000));
    }, 1000);
    return () => window.clearInterval(timer);
  }, [focusInfo?.active]);

  // 1. Focus Session
  if (id === "system.focus_session_duration" && focusInfo) {
    const remaining = focusInfo.active ? Math.max(0, focusInfo.endAt - nowSec) : focusInfo.duration * 60;
    const mm = String(Math.floor(remaining / 60)).padStart(2, "0");
    const ss = String(remaining % 60).padStart(2, "0");
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          <span className={"badge " + (focusInfo.active ? "badge-native" : "badge-readonly")}>
            {focusInfo.active ? tx("专注进行中（已开启勿扰）") : tx("未开始专注")}
          </span>
          <span className="meta-chip" style={{ fontVariantNumeric: "tabular-nums", fontWeight: 600 }}>
            {mm}:{ss}
          </span>
          {focusInfo.active ? (
            <button className="btn btn-primary" onClick={() => send("stop")}>
              {tx("停止专注并恢复通知")}
            </button>
          ) : (
            <button
              className="btn btn-primary"
              onClick={() => send("start:" + focusInfo.duration)}
            >
              {tx("开始专注")} ({focusInfo.duration} {tx("分钟")})
            </button>
          )}
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("快速选择专注时长")}</div>
          <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
            {FOCUS_PRESETS.map((m) => (
              <button
                key={m}
                className={focusInfo.duration === m ? "btn btn-primary" : "btn"}
                onClick={() => {
                  setCustomMinutes(String(m));
                  send("duration:" + m);
                }}
              >
                {m} {tx("分钟")}
              </button>
            ))}
            <input
              className="fluent-input"
              style={{ width: 90 }}
              type="number"
              min={5}
              max={240}
              value={customMinutes}
              onChange={(e) => setCustomMinutes(e.target.value)}
              placeholder={tx("自定义分钟")}
            />
            <button
              className="btn"
              onClick={() => {
                const n = Number(customMinutes);
                if (Number.isFinite(n) && n >= 5 && n <= 240) {
                  send("duration:" + Math.round(n));
                }
              }}
            >
              {tx("设定时长")}
            </button>
          </div>
        </div>
        <div className="endpoint-hint">
          {tx("开始专注时自动启用 Windows 勿扰模式，倒计时结束或手动停止后自动恢复原通知状态。")}
        </div>
      </div>
    );
  }

  // 2. Xbox Networking
  if (id === "gaming.xbox_networking") {
    const info = parseXboxNetworkingSummary(raw);
    const statusBadge = (val: string) => {
      const ok = val === "ok" || val === "qualified" || val === "open" || val === "running";
      const warn = val === "dormant" || val === "moderate" || val === "unknown";
      return ok ? "badge-native" : warn ? "badge-managed" : "badge-readonly";
    };
    const labelVal = (val: string) => {
      switch (val) {
        case "ok": return tx("已连接");
        case "fail": return tx("未连通");
        case "qualified": return tx("已就绪 (Qualified)");
        case "dormant": return tx("休眠 (Dormant)");
        case "disabled": return tx("已禁用");
        case "offline": return tx("脱机");
        case "open": return tx("开放 (Open)");
        case "moderate": return tx("中等 (Moderate)");
        case "strict": return tx("严格 (Strict)");
        case "running": return tx("正在运行");
        case "stopped": return tx("已停止");
        case "missing": return tx("未安装");
        default: return tx("待检测");
      }
    };
    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 8 }}>
          <button className="btn" onClick={() => send("check")}>
            {tx("重新检测")}
          </button>
          <button className="btn btn-primary" onClick={() => send("fix")}>
            {tx("一键修复 Teredo 与 Xbox 网络")}
          </button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("网络与 NAT 状态")}</div>
          <div className="endpoint-list">
            <div className="endpoint-row">
              <span>{tx("Internet 连通性")}</span>
              <span className={"badge " + statusBadge(info.internet)}>{labelVal(info.internet)}</span>
            </div>
            <div className="endpoint-row">
              <span>{tx("Xbox Live 服务器连通性")}</span>
              <span className={"badge " + statusBadge(info.xboxLive)}>{labelVal(info.xboxLive)}</span>
            </div>
            <div className="endpoint-row">
              <span>{tx("Teredo 隧道状态")}</span>
              <span className={"badge " + statusBadge(info.teredo)}>{labelVal(info.teredo)}</span>
            </div>
            <div className="endpoint-row">
              <span>{tx("NAT 类型")}</span>
              <span className={"badge " + statusBadge(info.nat)}>{labelVal(info.nat)}</span>
            </div>
          </div>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("Xbox 网络相关系统服务")}</div>
          <div className="endpoint-list">
            {info.services.map((svc) => (
              <div className="endpoint-row" key={svc.name}>
                <span className="col-mono">{svc.name}</span>
                <span className={"badge " + statusBadge(svc.status)}>{labelVal(svc.status)}</span>
              </div>
            ))}
          </div>
        </div>
        {info.note && (
          <div className="endpoint-hint">
            {info.note === "repaired_teredo_and_services"
              ? tx("已重置 Teredo、刷新 DNS 并启动 Xbox 网络服务。")
              : info.note === "repaired_partial_may_need_admin"
                ? tx("已执行部分修复；重置 Teredo 或启动系统服务可能需要以管理员身份运行 Rudderset。")
                : tx("点击「重新检测」刷新实时连通性，或点击「一键修复」重置 Teredo 与相关服务。")}
          </div>
        )}
      </div>
    );
  }

  // 3. Installed Fonts & Font Manager
  if (id === "personalization.fonts_installed") {
    const allFonts = parseFontsDetailedSummary(raw);
    const q = fontFilter.trim().toLowerCase();
    const filtered = allFonts.filter((f) => {
      if (fontScope !== "all" && f.scope !== fontScope) return false;
      if (!q) return true;
      return f.name.toLowerCase().includes(q) || f.file.toLowerCase().includes(q);
    });
    const userCount = allFonts.filter((f) => f.scope === "user").length;
    const sysCount = allFonts.length - userCount;

    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          <span className="meta-chip">
            {tx("共")} {allFonts.length} {tx("项")} ({tx("系统")} {sysCount} / {tx("用户")} {userCount})
          </span>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新列表")}</button>
          <button className="btn" onClick={() => send("open")}>{tx("打开字体文件夹")}</button>
        </div>
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          <input
            className="fluent-input"
            placeholder={tx("搜索字体名称或文件名…")}
            value={fontFilter}
            onChange={(e) => setFontFilter(e.target.value)}
          />
          <button className={fontScope === "all" ? "btn btn-primary" : "btn"} onClick={() => setFontScope("all")}>
            {tx("全部")}
          </button>
          <button className={fontScope === "user" ? "btn btn-primary" : "btn"} onClick={() => setFontScope("user")}>
            {tx("用户字体")}
          </button>
          <button className={fontScope === "system" ? "btn btn-primary" : "btn"} onClick={() => setFontScope("system")}>
            {tx("系统字体")}
          </button>
        </div>
        <div className="endpoint-toolbar">
          <input
            className="fluent-input"
            placeholder={tx("自定义字体预览文本…")}
            value={fontSample}
            onChange={(e) => setFontSample(e.target.value)}
          />
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("安装用户字体（.ttf / .otf / .ttc）")}</div>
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
                send("install:" + path);
              }}
            >
              {tx("安装字体")}
            </button>
          </div>
        </div>
        {filtered.length === 0 && <div className="endpoint-empty">{tx("未找到匹配的字体")}</div>}
        <div className="endpoint-list" style={{ maxHeight: 320, overflow: "auto" }}>
          {filtered.slice(0, 120).map((font) => {
            const cssFamily = stripFontSuffix(font.name);
            return (
              <div
                className="endpoint-row"
                key={font.scope + ":" + font.name}
                style={{ flexDirection: "column", alignItems: "stretch", gap: 4 }}
              >
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: 8 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 6, minWidth: 0 }}>
                    <strong style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                      {font.name}
                    </strong>
                    <span className={"badge " + (font.scope === "user" ? "badge-native" : "badge-readonly")}>
                      {font.scope === "user" ? tx("用户") : tx("系统")}
                    </span>
                  </div>
                  {font.scope === "user" && (
                    <button
                      className="btn btn-sm"
                      onClick={() => {
                        if (!window.confirm(tx("确认卸载用户字体？\n") + font.name)) return;
                        send("confirm_uninstall:" + font.name);
                      }}
                    >
                      {tx("卸载")}
                    </button>
                  )}
                </div>
                <div
                  style={{
                    fontFamily: '"' + cssFamily + '", sans-serif',
                    fontSize: 15,
                    opacity: 0.92,
                    overflow: "hidden",
                    textOverflow: "ellipsis",
                    whiteSpace: "nowrap",
                  }}
                >
                  {fontSample || "AaBbCc 123456"}
                </div>
                {font.file && (
                  <div className="col-mono" style={{ fontSize: 11, opacity: 0.65, overflow: "hidden", textOverflow: "ellipsis" }}>
                    {font.file}
                  </div>
                )}
              </div>
            );
          })}
        </div>
      </div>
    );
  }

  // 4. In-app Disk Cleanup
  if (id === "advanced.cleanmgr") {
    const info = parseDiskCleanupV2Summary(raw);
    const toggleId = (cid: string) => {
      setSelectedCleanIds((prev) =>
        prev.includes(cid) ? prev.filter((x) => x !== cid) : [...prev, cid]
      );
    };
    const selectedBytes = info.categories
      .filter((c) => selectedCleanIds.includes(c.id))
      .reduce((acc, c) => acc + c.bytes, 0);

    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          <span className="meta-chip">
            {tx("可清理总计：")}{formatBytesHuman(info.totalBytes)}
          </span>
          <button className="btn" onClick={() => send("scan")}>{tx("扫描")}</button>
          <button
            className="btn"
            onClick={() =>
              setSelectedCleanIds(
                selectedCleanIds.length === info.categories.length
                  ? []
                  : info.categories.map((c) => c.id)
              )
            }
          >
            {selectedCleanIds.length === info.categories.length ? tx("取消全选") : tx("全选")}
          </button>
          <button
            className="btn btn-primary"
            disabled={selectedCleanIds.length === 0}
            onClick={() => send("clean:" + selectedCleanIds.join(","))}
          >
            {tx("清理所选")} ({formatBytesHuman(selectedBytes)})
          </button>
        </div>
        {info.freedBytes > 0 && (
          <div className="endpoint-hint" style={{ fontWeight: 600 }}>
            {tx("本次已释放空间：")}{formatBytesHuman(info.freedBytes)}
          </div>
        )}
        <div className="endpoint-section">
          <div className="endpoint-section-title">{tx("选择要清理的安全类别")}</div>
          <div className="endpoint-list">
            {info.categories.length === 0 ? (
              <div className="endpoint-empty">{tx("点击「扫描」统计各目录可释放空间")}</div>
            ) : (
              info.categories.map((cat) => {
                const checked = selectedCleanIds.includes(cat.id);
                return (
                  <label
                    className="endpoint-row"
                    key={cat.id}
                    style={{ cursor: "pointer", userSelect: "none" }}
                  >
                    <span style={{ display: "flex", alignItems: "center", gap: 8 }}>
                      <input
                        type="checkbox"
                        checked={checked}
                        onChange={() => toggleId(cat.id)}
                      />
                      <span>{tx(cat.label)}</span>
                      {cat.requiresAdmin && (
                        <span className="badge badge-managed">{tx("需管理员")}</span>
                      )}
                    </span>
                    <span className="meta-chip">{formatBytesHuman(cat.bytes)}</span>
                  </label>
                );
              })
            )}
          </div>
        </div>
      </div>
    );
  }

  // 5. In-app Troubleshooters
  if (id === "system.troubleshoot") {
    const info = parseTroubleshootSummary(raw);
    const activePack = selectedPack || info.pack || "network";
    const statusClass = (st: "pass" | "warn" | "fail") =>
      st === "pass" ? "badge-native" : st === "warn" ? "badge-managed" : "badge-readonly";
    const statusText = (st: "pass" | "warn" | "fail") =>
      st === "pass" ? tx("通过") : st === "warn" ? tx("警告") : tx("异常");

    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          {TROUBLESHOOT_PACKS.map((p) => (
            <button
              key={p.id}
              className={activePack === p.id ? "btn btn-primary" : "btn"}
              onClick={() => setSelectedPack(p.id)}
            >
              {tx(p.labelZh)}
            </button>
          ))}
        </div>
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 8 }}>
          <button className="btn" onClick={() => send("diagnose:" + activePack)}>
            {tx("运行诊断")}
          </button>
          <button className="btn btn-primary" onClick={() => send("repair:" + activePack)}>
            {tx("执行修复")}
          </button>
        </div>
        <div className="endpoint-section">
          <div className="endpoint-section-title">
            {tx("诊断结果")}
            {info.mode !== "idle" && (
              <span className="meta-chip" style={{ marginLeft: 8 }}>
                {info.pack} · {info.mode === "repair" ? tx("已执行修复") : tx("仅诊断")}
              </span>
            )}
          </div>
          {info.checks.length === 0 ? (
            <div className="endpoint-empty">{tx("选择一个诊断模块并点击「运行诊断」或「执行修复」。")}</div>
          ) : (
            <div className="endpoint-list">
              {info.checks.map((chk, idx) => (
                <div className="endpoint-row" key={idx}>
                  <div style={{ display: "flex", flexDirection: "column", gap: 2 }}>
                    <strong>{txBackend(chk.name)}</strong>
                    <span style={{ fontSize: 12, opacity: 0.78 }}>{txBackend(chk.detail)}</span>
                  </div>
                  <span className={"badge " + statusClass(chk.status)}>{statusText(chk.status)}</span>
                </div>
              ))}
            </div>
          )}
        </div>
      </div>
    );
  }


  // 6. In-place Startup Apps (应用 > 启动)
  if (id === "apps.startup_impact_view") {
    const allRows = parseStartupItemsSummary(raw);
    const q = startupFilter.trim().toLowerCase();
    const filtered = allRows
      .filter((r) => !q || r.name.toLowerCase().includes(q) || r.command.toLowerCase().includes(q) || r.scope.toLowerCase().includes(q))
      .sort((a, b) => {
        if (startupSort === "status" && a.enabled !== b.enabled) {
          return a.enabled ? -1 : 1;
        }
        return a.name.toLowerCase().localeCompare(b.name.toLowerCase());
      });

    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          <input
            className="fluent-input"
            placeholder={tx("搜索启动项名称或路径…")}
            value={startupFilter}
            onChange={(e) => setStartupFilter(e.target.value)}
          />
          <button
            className={startupSort === "name" ? "btn btn-primary" : "btn"}
            onClick={() => setStartupSort("name")}
          >
            {tx("按名称")}
          </button>
          <button
            className={startupSort === "status" ? "btn btn-primary" : "btn"}
            onClick={() => setStartupSort("status")}
          >
            {tx("按状态")}
          </button>
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          <span className="meta-chip">{tx("共")} {filtered.length} {tx("项")}</span>
          <span className="meta-chip">{tx("含 Run、启动文件夹、应用启动任务；计划任务只读列举。")}</span>
        </div>
        {filtered.length === 0 ? (
          <div className="endpoint-empty">{tx("未发现开机启动项，点击「刷新」读取。")}</div>
        ) : (
          <div className="endpoint-list" style={{ maxHeight: 360, overflow: "auto" }}>
            {filtered.map((row) => {
              const machine = /hklm\\|本机|所有用户|scheduled_task::|startup_task::hklm/i.test(
                row.id + (row.publisher || "") + (row.scope || "")
              );
              const impact = row.impact || "未评估";
              const impactCls = impact.includes("高")
                ? "warn"
                : impact.includes("中")
                  ? "badge-managed"
                  : "badge-readonly";
              const needsPreview = startupNeedsConfirmation(row);
              const iconUrl = startupIcons[row.command];
              return (
                <div className="endpoint-row" key={row.id} style={{ gap: 12 }}>
                  {iconUrl ? (
                    <img
                      className="startup-app-icon-img"
                      src={iconUrl}
                      alt=""
                      width={28}
                      height={28}
                      draggable={false}
                    />
                  ) : (
                    <div className="startup-app-icon" aria-hidden="true">
                      {(row.name || "?").slice(0, 1)}
                    </div>
                  )}
                  <div style={{ minWidth: 0, flex: 1 }}>
                    <div style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                      <strong style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                        {row.name}
                      </strong>
                      <span className={"badge " + impactCls}>
                        {tx("启动影响")} {txBackend(impact)}
                      </span>
                      {!row.canToggle && <span className="badge badge-readonly">{tx("只读")}</span>}
                    </div>
                    <div style={{ fontSize: 12, opacity: 0.75 }}>
                      {tx("发布者")} {txBackend(row.publisher || row.scope || "—")}
                      {machine ? " · " + tx("本机") : ""}
                    </div>
                  </div>
                  <button
                    type="button"
                    className="btn btn-sm"
                    onClick={() => void navigator.clipboard?.writeText(row.command)}
                  >
                    {tx("复制路径")}
                  </button>
                  {row.canToggle ? (
                    <button
                      type="button"
                      role="switch"
                      aria-checked={row.enabled}
                      aria-label={row.name}
                      className={"fluent-toggle " + (row.enabled ? "on" : "")}
                      onClick={() => {
                        const nextCmd = (row.enabled ? "disable:" : "enable:") + row.id;
                        const undoCmd = (row.enabled ? "enable:" : "disable:") + row.id;
                        if (needsPreview || !onQuickApply) {
                          send(nextCmd);
                          return;
                        }
                        onQuickApply(
                          id,
                          { type: "string", value: nextCmd },
                          { type: "string", value: undoCmd },
                          tx("已更新启动项") + "「" + row.name + "」"
                        );
                      }}
                    >
                      <span className="fluent-toggle-thumb" />
                    </button>
                  ) : (
                    <span className="meta-chip">{row.enabled ? tx("已启用") : tx("已禁用")}</span>
                  )}
                </div>
              );
            })}
          </div>
        )}
      </div>
    );
  }

  // 7. In-place Installed Apps (应用 > 已安装的应用)
  if (id === "apps.installed_apps_uri") {
    const allApps = parseInstalledAppsV2Summary(raw);
    const q = appFilter.trim().toLowerCase();
    const filtered = allApps.filter(
      (a) => !q || a.name.toLowerCase().includes(q) || a.publisher.toLowerCase().includes(q)
    );

    return (
      <div className="endpoint-panel">
        <div className="endpoint-toolbar" style={{ flexWrap: "wrap", gap: 6 }}>
          <input
            className="fluent-input"
            placeholder={tx("搜索已安装应用名称或发布者…")}
            value={appFilter}
            onChange={(e) => setAppFilter(e.target.value)}
          />
          <button className="btn" onClick={() => send("refresh")}>{tx("刷新")}</button>
          <span className="meta-chip">{tx("共")} {filtered.length} {tx("项")}</span>
        </div>
        {filtered.length === 0 ? (
          <div className="endpoint-empty">{tx("未读取到已安装应用，点击「刷新」枚举。")}</div>
        ) : (
          <div className="endpoint-list" style={{ maxHeight: 360, overflow: "auto" }}>
            {filtered.slice(0, 150).map((app) => (
              <div className="endpoint-row" key={app.name + "|" + app.version} style={{ gap: 10 }}>
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div style={{ display: "flex", alignItems: "center", gap: 6 }}>
                    <strong style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                      {app.name}
                    </strong>
                    {app.version && <span className="meta-chip">{app.version}</span>}
                  </div>
                  {app.publisher && (
                    <div style={{ fontSize: 12, opacity: 0.72, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                      {app.publisher}
                    </div>
                  )}
                </div>
                {app.canUninstall && (
                  <button
                    className="btn btn-sm"
                    onClick={() => {
                      if (!window.confirm(tx("确认启动卸载程序？\n") + app.name)) return;
                      send("uninstall:" + app.name);
                    }}
                  >
                    {tx("卸载")}
                  </button>
                )}
              </div>
            ))}
          </div>
        )}
      </div>
    );
  }

  return null;
};
