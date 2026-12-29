import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { afterEach, describe, expect, it } from "vitest";
import settings from "./fixtures/settings.json";
import type { OperationPlan, RiskLevel, SettingDetail, SettingValue } from "../types";
import { formatCurrentValueFor, formatSettingValue } from "../types";
import { formatHistoryChangeValue, formatHistoryValue } from "../uiPrefs";
import { describeChange, planNeedsConfirmation, rememberOperationSettings } from "../operationPolicy";
import { formatWifiStatus, parseWifiPayload } from "../wifiDisplay";
import { SafetyWorkflowModal } from "../components/SafetyWorkflowModal";
import { SettingCard } from "../components/SettingCard";
import { setUiLanguage } from "../locale";

const rows = settings as unknown as SettingDetail[];
rememberOperationSettings(rows);
const wifi = "wifi iface=RZ616 Wi-Fi 6E 160MHz state=connected connected=Light-XiaoMi_5G ssids=Light-XiaoMi_5G||家庭 网络 profiles=王旭东的iPhone||我是神！||Xiaomi 15";
const str = (value: string): SettingValue => ({ type: "string", value });

function plan(id: string, target: SettingValue, risk: RiskLevel = "MEDIUM", previous: SettingValue = { type: "bool", value: false }): OperationPlan {
  return {
    plan_id: "plan-test",
    created_at: "",
    stage: "PREVIEW",
    summary_zh: "修改设置",
    changes: [{
      setting_id: id,
      title_zh: rows.find((r) => r.item.id === id)?.item.title_zh ?? id,
      previous_value: previous,
      target_value: target,
      risk_level: risk,
      permission_scope: "USER",
      recoverable: true,
      registry_or_api_hint: "",
    }],
    highest_risk: risk,
    requires_admin: false,
    requires_snapshot: true,
    requires_double_confirm: false,
    double_confirm_phrase: null,
    pre_snapshot_id: null,
    warnings: [],
    provider_mode: "sandbox_simulation",
    simulate_failure: false,
  } as unknown as OperationPlan;
}

afterEach(() => setUiLanguage("zh-CN"));

describe("readable WLAN status", () => {
  it("formats connected, disconnected and unavailable networks", () => {
    setUiLanguage("zh-CN");
    expect(formatSettingValue(str(wifi))).toBe("已连接：Light-XiaoMi_5G");
    expect(formatHistoryValue(str(wifi))).toBe("已连接：Light-XiaoMi_5G");
    expect(formatCurrentValueFor({ id: "network.wifi_uri", control: { kind: "action", action_label: "刷新" } }, str(wifi))).toBe("已连接：Light-XiaoMi_5G");
    expect(formatWifiStatus("wifi iface=Adapter state=disconnected connected=(none) ssids=(none) profiles=(none)")).toBe("未连接");
    expect(formatWifiStatus("wifi: no_interfaces")).toBe("未发现无线网卡");
    expect(formatWifiStatus("wifi: wlan_api_unavailable code=5")).toBe("无法读取无线网络状态");
    expect(parseWifiPayload(wifi)[0].ssids).toEqual(["Light-XiaoMi_5G", "家庭 网络"]);
    expect(parseWifiPayload(wifi + " ;; iface=Second state=disconnected connected=(none) ssids=(none) profiles=(none)")).toHaveLength(2);
    expect(formatWifiStatus("wifi:metered")).toBeNull();
    expect(formatHistoryChangeValue(str("scan"), "network.wifi_uri", "after")).toBe("扫描附近网络");
    expect(formatWifiStatus(wifi.replace("Light-XiaoMi_5G ssids", "My Home WiFi ssids"))).toBe("已连接：My Home WiFi");
  });

  it("keeps raw WLAN data inside collapsed details", () => {
    const detail = rows.find((r) => r.item.id === "network.wifi_uri")!;
    const noop = () => {};
    const html = renderToStaticMarkup(
      <SettingCard detail={{ ...detail, current_value: str(wifi) }} onProposeChange={noop} onOpenUri={noop} onToggleFavorite={noop} />
    );
    expect(html).toContain("已连接：Light-XiaoMi_5G");
    const visible = html.replace(/<details[\s\S]*?<\/details>/g, "");
    expect(visible).not.toContain("iface=");
    expect(visible).not.toContain("profiles=");
    expect(html).toContain("iface=RZ616");
  });
});

describe("direct operation policy", () => {
  it("applies low and medium changes directly", () => {
    expect(planNeedsConfirmation(plan("personalization.app_theme", { type: "bool", value: true }, "LOW"))).toBe(false);
    expect(planNeedsConfirmation(plan("network.wifi_uri", str("disconnect"), "MEDIUM", str(wifi)))).toBe(false);
  });

  it("never confirms read-only scans, including high-risk items", () => {
    for (const [id, cmd] of [
      ["network.wifi_uri", "scan"],
      ["apps.windows_features", "refresh"],
      ["system.disk_management", "list"],
      ["devices.device_manager", "probe"],
      ["devices.bluetooth_uri", "discover"],
      ["update.windows_update_uri", "check"],
      ["system.troubleshoot", "diagnose:network"],
    ]) {
      expect(planNeedsConfirmation(plan(id, str(cmd), "HIGH"))).toBe(false);
    }
  });

  it("retains confirmation for high and critical changes", () => {
    expect(planNeedsConfirmation(plan("system.remote_desktop", { type: "bool", value: true }, "HIGH"))).toBe(true);
    expect(planNeedsConfirmation(plan("advanced.uac_prompt_policy", str("no_dim"), "CRITICAL"))).toBe(true);
    expect(planNeedsConfirmation(plan("system.computer_name", str("MyPC"), "HIGH"))).toBe(true);
  });

  it("confirms only machine-wide high-impact startup changes", () => {
    const make = (id: string, impact: string) => plan(
      "apps.startup_impact_view",
      str("disable:" + id),
      "MEDIUM",
      str("startup_items: count=1; items=" + id + "|1|安全中心|Microsoft|C:/app.exe|" + impact + "|1")
    );
    const machine = "hklm\\software\\microsoft\\windows\\currentversion\\run::SecurityHealth";
    expect(planNeedsConfirmation(make(machine, "高"))).toBe(true);
    expect(planNeedsConfirmation(make(machine, "低"))).toBe(false);
    expect(planNeedsConfirmation(make("startup.steam", "高"))).toBe(false);
    expect(describeChange(make(machine, "高").changes[0])).toBe("禁用「安全中心」的开机启动。");
  });

  it("renders a compact readable confirmation for high-risk changes", () => {
    const p = plan("network.dns_profile", str("cloudflare"), "HIGH", str("dhcp"));
    const html = renderToStaticMarkup(<SafetyWorkflowModal plan={p} result={null} executing={false} onConfirm={() => {}} onClose={() => {}} />);
    expect(html).toContain("自动获取（DHCP）");
    expect(html).toContain("Cloudflare");
    expect(html).not.toContain("快照</span><span");
    expect(html).not.toContain(">发现<");
    const visible = html.replace(/<details[\s\S]*?<\/details>/g, "");
    expect(visible).not.toContain("plan-test");

    const secret = plan("network.wifi_uri", str("join:Home" + String.fromCharCode(31) + "secret-password"), "HIGH", str(wifi));
    const secretHtml = renderToStaticMarkup(<SafetyWorkflowModal plan={secret} result={null} executing={false} onConfirm={() => {}} onClose={() => {}} />);
    expect(secretHtml).not.toContain("secret-password");
    expect(secretHtml).toContain("加入：Home");
  });
});
