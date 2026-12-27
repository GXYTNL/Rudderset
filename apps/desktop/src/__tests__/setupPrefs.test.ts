import { describe, expect, it } from "vitest";
import {
  ACCENT_STORAGE_KEY,
  DENSITY_STORAGE_KEY,
  SETUP_COMPLETED_KEY,
  THEME_STORAGE_KEY,
  isFirstRun,
  loadAccent,
  loadDensityMode,
  loadThemePreference,
  markSetupCompleted,
  resolveTheme,
  saveAccent,
  saveDensityMode,
  saveThemePreference,
  type StorageLike,
} from "../uiPrefs";

function makeMemoryStorage(initial: Record<string, string> = {}): StorageLike & { dump(): Record<string, string> } {
  const map = new Map<string, string>(Object.entries(initial));
  return {
    getItem: (k) => map.get(k) ?? null,
    setItem: (k, v) => {
      map.set(k, v);
    },
    dump: () => Object.fromEntries(map.entries()),
  };
}

describe("first-run setup detection", () => {
  it("is a first run when the completion flag is absent", () => {
    expect(isFirstRun(makeMemoryStorage())).toBe(true);
  });

  it("is not a first run after setup is completed", () => {
    const s = makeMemoryStorage();
    markSetupCompleted(s);
    expect(s.dump()[SETUP_COMPLETED_KEY]).toBe("1");
    expect(isFirstRun(s)).toBe(false);
  });

  it("treats an unexpected flag value as not completed", () => {
    expect(isFirstRun(makeMemoryStorage({ [SETUP_COMPLETED_KEY]: "yes" }))).toBe(true);
  });
});

describe("appearance persistence", () => {
  it("defaults to following the Windows theme and accent", () => {
    const s = makeMemoryStorage();
    expect(loadThemePreference(s)).toBe("system");
    expect(loadAccent(s)).toBe("windows");
    expect(loadDensityMode(s)).toBe("standard");
  });

  it("round-trips theme, accent and density across a simulated restart", () => {
    const s = makeMemoryStorage();
    saveThemePreference("system", s);
    saveAccent("violet", s);
    saveDensityMode("compact", s);
    markSetupCompleted(s);

    // Simulated restart: a fresh reader over the same stored values.
    const restarted = makeMemoryStorage(s.dump());
    expect(loadThemePreference(restarted)).toBe("system");
    expect(loadAccent(restarted)).toBe("violet");
    expect(loadDensityMode(restarted)).toBe("compact");
    expect(isFirstRun(restarted)).toBe(false);
    expect(restarted.dump()[THEME_STORAGE_KEY]).toBe("system");
    expect(restarted.dump()[ACCENT_STORAGE_KEY]).toBe("violet");
    expect(restarted.dump()[DENSITY_STORAGE_KEY]).toBe("compact");
  });

  it("falls back safely on invalid stored values and ignores invalid accents", () => {
    const s = makeMemoryStorage({ [THEME_STORAGE_KEY]: "neon", [ACCENT_STORAGE_KEY]: "pink" });
    expect(loadThemePreference(s)).toBe("system");
    expect(loadAccent(s)).toBe("windows");
    saveAccent("not-a-color", s);
    expect(loadAccent(s)).toBe("windows");
  });

  it("resolves follow-system theme from the OS preference", () => {
    expect(resolveTheme("system", true)).toBe("dark");
    expect(resolveTheme("system", false)).toBe("light");
    expect(resolveTheme("light", true)).toBe("light");
    expect(resolveTheme("dark", false)).toBe("dark");
  });

  it("survives unavailable storage", () => {
    const broken: StorageLike = {
      getItem: () => {
        throw new Error("denied");
      },
      setItem: () => {
        throw new Error("denied");
      },
    };
    expect(isFirstRun(broken)).toBe(true);
    expect(loadThemePreference(broken)).toBe("system");
    expect(() => saveThemePreference("light", broken)).not.toThrow();
  });
});

describe("material style preference", () => {
  it("defaults to 柔光玻璃 when nothing is stored", async () => {
    const { loadMaterialStyle } = await import("../uiPrefs");
    expect(loadMaterialStyle(makeMemoryStorage())).toBe("soft-glass");
  });

  it("persists 轻透磨砂 and falls back on unknown values", async () => {
    const { loadMaterialStyle, saveMaterialStyle, MATERIAL_STORAGE_KEY } = await import("../uiPrefs");
    const s = makeMemoryStorage();
    saveMaterialStyle("frosted", s);
    expect(s.dump()[MATERIAL_STORAGE_KEY]).toBe("frosted");
    expect(loadMaterialStyle(s)).toBe("frosted");
    expect(loadMaterialStyle(makeMemoryStorage({ [MATERIAL_STORAGE_KEY]: "bogus" }))).toBe("soft-glass");
  });
});
