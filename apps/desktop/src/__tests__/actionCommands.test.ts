import { describe, expect, it } from "vitest";
import { ACTION_COMMANDS, actionCommandFor, parseDeviceSummary, parseMixerSummary, parseDisplayTopology, parseWindowsUpdateSummary, parseUpdateHistorySummary, windowsUpdateStateLabel, updateHistoryResultLabel } from "../actionCommands";

describe("action commands", () => {
  it("sends create for the restore point button", () => {
    expect(actionCommandFor("system.system_restore")).toBe("create");
  });

  it("sends refresh for installed apps and optional features", () => {
    expect(actionCommandFor("apps.installed_apps_uri")).toBe("refresh");
    expect(actionCommandFor("apps.optional_features")).toBe("refresh");
    expect(actionCommandFor("privacy.windows_security_uri")).toBe("refresh");
  });

  it("sends the confirmed reboot command for advanced startup", () => {
    expect(actionCommandFor("system.recovery_advanced_startup")).toBe("confirm_reboot_winre");
  });

  it("never maps a button to an executed_ placeholder", () => {
    for (const v of Object.values(ACTION_COMMANDS)) {
      expect(v.startsWith("executed_")).toBe(false);
    }
  });

  it("sends the backend commands for DNS flush, Explorer restart, and disk cleanup", () => {
    expect(actionCommandFor("advanced.flush_dns_cache")).toBe("flush");
    expect(actionCommandFor("advanced.restart_explorer")).toBe("restart");
    expect(actionCommandFor("advanced.cleanmgr")).toBe("scan");
  });

  it("sends scan/open for optional updates and reset wizard", () => {
    expect(actionCommandFor("update.optional_updates")).toBe("scan");
    expect(actionCommandFor("system.recovery_reset")).toBe("open");
  });
});

describe("device summary parsing", () => {
  it("parses sandbox rows with instance ids", () => {
    const rows = parseDeviceSummary(
      "devices (2): on|Sandbox Audio|SANDBOX/DEV/1 || off|Sandbox Modem|SANDBOX/DEV/2"
    );
    expect(rows).toEqual([
      { enabled: true, name: "Sandbox Audio", instanceId: "SANDBOX/DEV/1" },
      { enabled: false, name: "Sandbox Modem", instanceId: "SANDBOX/DEV/2" },
    ]);
  });

  it("keeps pipes inside device names", () => {
    const rows = parseDeviceSummary("devices (1): on|A|B|PCI\\VEN_1");
    expect(rows[0].name).toBe("A|B");
    expect(rows[0].instanceId).toBe("PCI\\VEN_1");
  });

  it("returns no rows for a non-list value", () => {
    expect(parseDeviceSummary("refresh")).toEqual([]);
  });
});

describe("mixer and display topology parsing", () => {
  it("parses mixer sessions", () => {
    const rows = parseMixerSummary(
      "mixer sessions=2 ; session pid=0 name=SystemSounds vol=100 mute=0 || session pid=4242 name=chrome.exe vol=55 mute=1"
    );
    expect(rows).toEqual([
      { pid: 0, name: "SystemSounds", vol: 100, mute: false },
      { pid: 4242, name: "chrome.exe", vol: 55, mute: true },
    ]);
  });

  it("parses display topology with primary marker", () => {
    const rows = parseDisplayTopology(
      "displays (2): Panel (\\\\.\\DISPLAY1) 2560x1600@165 pos=0,0 ori=0* || HDMI (\\\\.\\DISPLAY2) 1920x1080@60 pos=2560,0 ori=90 ; hdr=unavailable"
    );
    expect(rows[0]).toEqual({
      label: "Panel",
      device: "\\\\.\\DISPLAY1",
      mode: "2560x1600@165",
      x: 0,
      y: 0,
      orientation: 0,
      primary: true,
    });
    expect(rows[1]).toMatchObject({ primary: false, x: 2560, y: 0, orientation: 90 });
  });

  it("maps refresh for mixer and topology", () => {
    expect(actionCommandFor("system.sound_volume_mixer")).toBe("refresh");
    expect(actionCommandFor("system.display_topology")).toBe("refresh");
  });
});

describe("windows update summary parsing", () => {
  it("maps check for the main Windows Update action", () => {
    expect(actionCommandFor("update.windows_update_uri")).toBe("check");
  });

  it("parses updates_available with items", () => {
    const s = parseWindowsUpdateSummary(
      "windows_update: state=updates_available; count=2; last_check=2026-12-28T14:00:00Z; items=Cumulative Update|abc-1|2048||Security Update|abc-2|512; note=wua_com_all_pending"
    );
    expect(s.state).toBe("updates_available");
    expect(s.count).toBe(2);
    expect(s.items).toEqual([
      { title: "Cumulative Update", updateId: "abc-1", sizeKb: 2048 },
      { title: "Security Update", updateId: "abc-2", sizeKb: 512 },
    ]);
    expect(windowsUpdateStateLabel(s.state, s.count)).toBe("有 2 个更新");
  });

  it("parses idle and up_to_date", () => {
    expect(parseWindowsUpdateSummary("windows_update: state=idle; count=0; last_check=never; items=(none); note=not_checked_yet").state).toBe("idle");
    expect(windowsUpdateStateLabel("up_to_date", 0)).toBe("已是最新");
    expect(windowsUpdateStateLabel("idle", 0)).toBe("未检查");
  });

  it("parses update history rows", () => {
    const h = parseUpdateHistorySummary(
      "update_history: total=10; recent=2026-01-01|2|Cumulative Update||2026-01-02|4|Failed Patch; note=wua_queryhistory_readonly"
    );
    expect(h.total).toBe(10);
    expect(h.items).toEqual([
      { date: "2026-01-01", result: "2", title: "Cumulative Update" },
      { date: "2026-01-02", result: "4", title: "Failed Patch" },
    ]);
    expect(updateHistoryResultLabel("2")).toBe("成功");
    expect(updateHistoryResultLabel("4")).toBe("失败");
  });
});
