import { describe, expect, it } from "vitest";
import {
  DENSITY_STORAGE_KEY,
  filterOperationHistory,
  formatHistoryValue,
  groupSettingsBySubcategory,
  isEntryRestorable,
  loadDensityMode,
  pickDefaultSplitCategory,
  needsAdminPermission,
  saveDensityMode,
  statusBadgeMeta,
  type StorageLike,
} from "../uiPrefs";
import type { CategorySummary, OperationHistoryEntry, SettingDetail } from "../types";

function makeMemoryStorage(initial: Record<string, string> = {}): StorageLike {
  const map = new Map<string, string>(Object.entries(initial));
  return {
    getItem: (k) => map.get(k) ?? null,
    setItem: (k, v) => {
      map.set(k, v);
    },
  };
}

function makeEntry(overrides: Partial<OperationHistoryEntry> = {}): OperationHistoryEntry {
  return {
    id: "h-1",
    plan_id: "plan-1",
    timestamp: "2026-12-25T14:00:00Z",
    setting_id: "personalization.dark_mode",
    title_zh: "深色模式",
    previous_value: { type: "bool", value: false },
    new_value: { type: "bool", value: true },
    verified_value: { type: "bool", value: true },
    risk_level: "LOW",
    success: true,
    rolled_back: false,
    restored_from_history: false,
    snapshot_id: null,
    provider_mode: "windows_native",
    restore_available: true,
    details_zh: "已写入并回读",
    ...overrides,
  };
}

describe("density mode persistence", () => {
  it("defaults to standard and persists compact mode", () => {
    const store = makeMemoryStorage();
    expect(loadDensityMode(store)).toBe("standard");
    saveDensityMode("compact", store);
    expect(store.getItem(DENSITY_STORAGE_KEY)).toBe("compact");
    expect(loadDensityMode(store)).toBe("compact");
  });

  it("falls back to standard on invalid stored values", () => {
    const store = makeMemoryStorage({ [DENSITY_STORAGE_KEY]: "ultra" });
    expect(loadDensityMode(store)).toBe("standard");
  });
});

describe("split view category selection", () => {
  const cats: CategorySummary[] = [
    {
      id: "integration_center",
      category: "integration_center",
      title_zh: "一键替代",
      title_en: "Integration",
      description_zh: "",
      total_count: 1,
      native_count: 0,
      managed_count: 1,
      uri_count: 0,
      read_only_count: 0,
      planned_count: 0,
      unsupported_count: 0,
      app_preference_count: 0,
    },
    {
      id: "system",
      category: "system",
      title_zh: "系统",
      title_en: "System",
      description_zh: "",
      total_count: 20,
      native_count: 18,
      managed_count: 2,
      uri_count: 0,
      read_only_count: 0,
      planned_count: 0,
      unsupported_count: 0,
      app_preference_count: 0,
    },
    {
      id: "personalization",
      category: "personalization",
      title_zh: "个性化",
      title_en: "Personalization",
      description_zh: "",
      total_count: 15,
      native_count: 15,
      managed_count: 0,
      uri_count: 0,
      read_only_count: 0,
      planned_count: 0,
      unsupported_count: 0,
      app_preference_count: 0,
    },
  ];

  it("picks a regular category distinct from primary", () => {
    expect(pickDefaultSplitCategory("system", cats)).toBe("personalization");
    expect(pickDefaultSplitCategory("personalization", cats)).toBe("system");
  });
});

describe("groupSettingsBySubcategory", () => {
  it("groups items preserving subcategory order and defaults missing to 其他", () => {
    const mk = (id: string, sub: string) =>
      ({ item: { id, subcategory_zh: sub } } as unknown as SettingDetail);
    const grouped = groupSettingsBySubcategory([
      mk("a", "显示"),
      mk("b", ""),
      mk("c", "显示"),
    ]);
    expect(grouped.map(([k, v]) => [k, v.map((x) => x.item.id)])).toEqual([
      ["显示", ["a", "c"]],
      ["其他", ["b"]],
    ]);
  });
});

describe("operation history filtering", () => {
  const entries: OperationHistoryEntry[] = [
    makeEntry({ id: "1", title_zh: "深色模式", setting_id: "personalization.dark_mode" }),
    makeEntry({
      id: "2",
      title_zh: "鼠标速度",
      setting_id: "devices.mouse_speed",
      previous_value: { type: "int", value: 10 },
      new_value: { type: "int", value: 14 },
      rolled_back: true,
    }),
    makeEntry({
      id: "3",
      title_zh: "刷新 DNS",
      setting_id: "network.dns_flush",
      restore_available: false,
      restore_unavailable_reason_zh: "一次性动作无法回滚",
    }),
    makeEntry({
      id: "4",
      title_zh: "远程桌面",
      setting_id: "system.remote_desktop",
      success: false,
      details_zh: "需要管理员权限",
    }),
  ];

  it("identifies restorable entries accurately", () => {
    expect(isEntryRestorable(entries[0])).toBe(true);
    expect(isEntryRestorable(entries[1])).toBe(false);
    expect(isEntryRestorable(entries[2])).toBe(false);
    expect(isEntryRestorable(entries[3])).toBe(false);
  });

  it("filters by query across title, id, details, and formatted values", () => {
    expect(
      filterOperationHistory(entries, { query: "mouse_speed", onlyRestorable: false }).map((e) => e.id)
    ).toEqual(["2"]);
    expect(
      filterOperationHistory(entries, { query: "管理员", onlyRestorable: false }).map((e) => e.id)
    ).toEqual(["4"]);
    expect(formatHistoryValue({ type: "bool", value: true })).toBe("开启");
  });

  it("filters by onlyRestorable and status tabs", () => {
    expect(
      filterOperationHistory(entries, { query: "", onlyRestorable: true }).map((e) => e.id)
    ).toEqual(["1"]);
    expect(
      filterOperationHistory(entries, { query: "", onlyRestorable: false, status: "rolled_back" }).map(
        (e) => e.id
      )
    ).toEqual(["2"]);
    expect(
      filterOperationHistory(entries, { query: "", onlyRestorable: false, status: "failed" }).map(
        (e) => e.id
      )
    ).toEqual(["4"]);
  });
});

describe("search badge helpers", () => {
  it("maps implementation statuses to distinct badge classes", () => {
    expect(statusBadgeMeta("NATIVE").cls).toBe("badge-native");
    expect(statusBadgeMeta("MANAGED").cls).toBe("badge-managed");
    expect(statusBadgeMeta("URI").cls).toBe("badge-uri");
    expect(statusBadgeMeta("APP_PREFERENCE").cls).toBe("badge-apppref");
    expect(statusBadgeMeta("READ_ONLY").cls).toBe("badge-readonly");
  });

  it("identifies ADMIN permission scope accurately", () => {
    expect(needsAdminPermission("ADMIN")).toBe(true);
    expect(needsAdminPermission("USER")).toBe(false);
    expect(needsAdminPermission("READ_ONLY")).toBe(false);
  });
});
