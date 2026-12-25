import { describe, expect, it } from "vitest";
import { ACTION_COMMANDS, actionCommandFor, parseDeviceSummary, parseMixerSummary, parseDisplayTopology } from "../actionCommands";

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
