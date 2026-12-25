import { describe, expect, it } from "vitest";
import { ACTION_COMMANDS, actionCommandFor, parseDeviceSummary } from "../actionCommands";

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
