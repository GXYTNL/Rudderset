// English-mode completeness checks.
// Renders every user-facing page with the UI language set to English and fails if
// Simplified Chinese text is still present in the rendered markup.
import { afterEach, describe, expect, it } from "vitest";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { HomeDashboard } from "../pages/HomeDashboard";
import { IntegrationCenter } from "../pages/IntegrationCenter";
import { AdvancedManagement } from "../pages/AdvancedManagement";
import { SnapshotsView } from "../pages/SnapshotsView";
import { OperationHistoryView } from "../pages/OperationHistoryView";
import { AuditLogView } from "../pages/AuditLogView";
import { GlobalSearchView } from "../pages/GlobalSearchView";
import { CategoryBrowser } from "../components/CategoryBrowser";
import { SetupDialog } from "../components/SetupDialog";
import { CommandPalette } from "../components/CommandPalette";
import { SafetyWorkflowModal } from "../components/SafetyWorkflowModal";
import { CloseConfirmDialog } from "../components/CloseConfirmDialog";
import { buildSubcategoryCards } from "../categoryNav";
import { setUiLanguage, rememberTitles, rememberSubcategories, tx, txBackend } from "../locale";
import { EN_UI } from "../locales/enUi";
import { EN_DESCRIPTIONS } from "../locales/enCatalog";
import { EN_NOTES } from "../locales/enNotes";
import type {
  AdvancedSnapshot,
  AppStateSnapshot,
  OperationPlan,
  SettingCategory,
  SettingDetail,
  SnapshotSummary,
  SystemOverview,
} from "../types";
import settingsJson from "./fixtures/settings.json";
import stateJson from "./fixtures/state.json";
import overviewJson from "./fixtures/overview.json";
import advancedJson from "./fixtures/advanced.json";
import snapshotsJson from "./fixtures/snapshots.json";

const allSettings = settingsJson as unknown as SettingDetail[];
const appState = stateJson as unknown as AppStateSnapshot;
const overview = overviewJson as unknown as SystemOverview;
const advanced = advancedJson as unknown as AdvancedSnapshot;
const snapshots = snapshotsJson as unknown as SnapshotSummary[];
const noop = () => {};
const HAN = /[\u3400-\u9fff\uf900-\ufaff]/;

function chineseSnippets(html: string): string[] {
  const text = html
    .replace(/<[^>]+>/g, "\n")
    .replace(/&quot;/g, '"')
    .replace(/&#x27;/g, "'")
    .replace(/&amp;/g, "&");
  const attrs = [...html.matchAll(/(?:title|placeholder|aria-label)="([^"]*)"/g)].map((m) => m[1]);
  return [...text.split("\n"), ...attrs].map((s) => s.trim()).filter((s) => HAN.test(s));
}

function english<T>(fn: () => T): T {
  setUiLanguage("en-US");
  rememberTitles(allSettings);
  rememberSubcategories(allSettings);
  return fn();
}

afterEach(() => setUiLanguage("zh-CN"));

const REGULAR: SettingCategory[] = [
  "system",
  "bluetooth_and_devices",
  "network_and_internet",
  "personalization",
  "apps",
  "accounts",
  "time_and_language",
  "gaming",
  "accessibility",
  "privacy_and_security",
  "windows_update",
];

describe("English UI has no leftover Simplified Chinese", () => {
  it("home dashboard", () => {
    const html = english(() =>
      renderToStaticMarkup(
        <HomeDashboard
          appState={appState}
          overview={overview}
          quickSettings={allSettings.filter((d) => d.item.tags.includes("quick")).slice(0, 6)}
          recentHistory={[]}
          onProposeChange={noop}
          onOpenUri={noop}
          onToggleFavorite={noop}
          onNavigate={noop}
          onOneClickReplace={noop}
          onCreateSnapshot={noop}
        />
      )
    );
    expect(chineseSnippets(html)).toEqual([]);
  });

  it("integration center", () => {
    const details = allSettings.filter((d) => d.item.category === "integration_center");
    const html = english(() =>
      renderToStaticMarkup(
        <IntegrationCenter
          status={appState.integration_status}
          details={details}
          onOneClickReplace={noop}
          onProposeChange={noop}
          onOpenUri={noop}
          onToggleFavorite={noop}
        />
      )
    );
    expect(chineseSnippets(html)).toEqual([]);
  });

  for (const cat of REGULAR) {
    it(`category ${cat} hub, subcategory pages and flat list`, () => {
      const settings = allSettings.filter((d) => d.item.category === cat);
      const cards = buildSubcategoryCards(settings);
      const base = {
        category: cat,
        categoryTitle: cat,
        settings,
        showFlat: false,
        focusSettingId: null,
        onSelectSubcategory: noop,
        onToggleFlat: noop,
        onToggleSection: noop,
        onProposeChange: noop,
        onOpenUri: noop,
        onToggleFavorite: noop,
      };
      const htmls = [
        english(() =>
          renderToStaticMarkup(<CategoryBrowser {...base} selectedSubcategory={null} expandedSections={{}} />)
        ),
        english(() =>
          renderToStaticMarkup(
            <CategoryBrowser {...base} selectedSubcategory={null} showFlat expandedSections={{}} />
          )
        ),
        ...cards.map((card) =>
          english(() =>
            renderToStaticMarkup(
              <CategoryBrowser
                {...base}
                selectedSubcategory={card.name}
                expandedSections={Object.fromEntries(
                  card.items.map((d) => [cat + "::" + card.name + "::" + (d.item.subcategory_zh || ""), true])
                )}
              />
            )
          )
        ),
      ];
      const leftovers = htmls.flatMap(chineseSnippets);
      expect([...new Set(leftovers)]).toEqual([]);
    });
  }

  const tabs = ["monitor", "startup", "services", "processes", "apps", "drivers", "policies"] as const;
  for (const tab of tabs) {
    it(`advanced management tab ${tab}`, () => {
      const html = english(() =>
        renderToStaticMarkup(
          <AdvancedManagement
            appMode="ADVANCED"
            overview={overview}
            advanced={advanced}
            policyDetails={allSettings.filter((d) => d.item.category === "advanced_management")}
            onSwitchMode={noop}
            onProposeChange={noop}
            onOpenUri={noop}
            onToggleFavorite={noop}
            initialTab={tab}
          />
        )
      );
      expect([...new Set(chineseSnippets(html))]).toEqual([]);
    });
  }

  it("snapshots, history, audit, search, setup, palette, close dialog", () => {
    const outs = english(() => [
      renderToStaticMarkup(
        <SnapshotsView
          snapshots={snapshots}
          activeDiff={null}
          onCreateSnapshot={noop}
          onDiffSnapshot={noop}
          onPlanRestore={noop}
        />
      ),
      renderToStaticMarkup(<OperationHistoryView entries={[]} onRestore={noop} />),
      renderToStaticMarkup(<AuditLogView logs={[]} />),
      renderToStaticMarkup(<GlobalSearchView searchHistory={[]} onNavigateSetting={noop} />),
      renderToStaticMarkup(
        <SetupDialog
          firstRun
          accents={[{ id: "blue", color: "#4cc2ff", label: tx("Windows 蓝") }]}
          initial={{ theme: "dark", accent: "blue", density: "standard", material: "soft-glass", mode: "STANDARD" }}
          onPreview={noop}
          onFinish={noop}
        />
      ),
      renderToStaticMarkup(
        <CommandPalette open searchHistory={[]} onClose={noop} onSelectSetting={noop} />
      ),
      renderToStaticMarkup(
        <CloseConfirmDialog language="en-US" onMinimizeToTray={noop} onQuitApp={noop} onCancel={noop} />
      ),
    ]);
    expect([...new Set(outs.flatMap(chineseSnippets))]).toEqual([]);
  });

  it("safety workflow modal", () => {
    const plan: OperationPlan = {
      plan_id: "plan-1",
      created_at: "2026-01-01T00:00:00Z",
      stage: "PREVIEW",
      summary_zh: "修改「" + allSettings[0].item.title_zh + "」",
      changes: [
        {
          setting_id: allSettings[0].item.id,
          title_zh: allSettings[0].item.title_zh,
          previous_value: { type: "bool", value: true },
          target_value: { type: "bool", value: false },
          risk_level: "LOW",
          permission_scope: "USER",
          recoverable: true,
          registry_or_api_hint: "",
        },
      ],
      highest_risk: "LOW",
      requires_admin: true,
      requires_snapshot: true,
      requires_double_confirm: false,
      double_confirm_phrase: null,
      pre_snapshot_id: null,
      warnings: ["包含需要管理员权限（UAC）的系统级设置项。"],
      provider_mode: "sandbox_simulation",
      simulate_failure: false,
    };
    const html = english(() =>
      renderToStaticMarkup(
        <SafetyWorkflowModal plan={plan} result={null} executing={false} onConfirm={noop} onClose={noop} />
      )
    );
    expect(chineseSnippets(html)).toEqual([]);
  });
});

describe("translation dictionaries stay complete", () => {
  it("every wrapped UI literal has an English translation", () => {
    const modules = import.meta.glob(["../*.ts", "../*.tsx", "../pages/*.tsx", "../components/*.tsx", "../api/*.ts"], { query: "?raw", import: "default", eager: true }) as Record<string, string>;
    const missing: string[] = [];
    for (const [f, src] of Object.entries(modules)) {
      for (const m of src.matchAll(/\btx\(("(?:[^"\\]|\\.)*")\)/g)) {
        const key = JSON.parse(m[1]) as string;
        if (HAN.test(key) && !(key in EN_UI)) missing.push(f.split("/").pop() + ": " + key);
      }
    }
    expect(missing).toEqual([]);
  });

  it("every catalog setting has an English description", () => {
    const missing = allSettings.filter((d) => !EN_DESCRIPTIONS[d.item.id]).map((d) => d.item.id);
    expect(missing).toEqual([]);
    const han = Object.entries(EN_DESCRIPTIONS).filter(([, v]) => HAN.test(v)).map(([k]) => k);
    expect(han).toEqual([]);
  });


  it("every catalog note shown as a warning has an English translation", () => {
    const notes = allSettings.map((d) => d.item.notes_zh).filter((n): n is string => !!n && HAN.test(n));
    const missing = notes.filter((n) => !EN_NOTES[n]);
    expect(missing).toEqual([]);
    const han = Object.entries(EN_NOTES).filter(([, v]) => HAN.test(v)).map(([k]) => k);
    expect(han).toEqual([]);
  });


  it("translates backend errors and catalog notes in English mode", () => {
    setUiLanguage("en-US");
    expect(txBackend("DNS 方案不能为空")).toBe("DNS profile cannot be empty");
    expect(txBackend("ChangeDisplaySettingsExW 失败 code=5")).toBe("ChangeDisplaySettingsExW failed code=5");
    expect(txBackend("从快照「基线」恢复 3 项配置")).toContain("snapshot");
    const note = allSettings.find((d) => d.item.notes_zh && HAN.test(d.item.notes_zh))?.item.notes_zh ?? "";
    expect(HAN.test(txBackend(note))).toBe(false);
    setUiLanguage("zh-CN");
  });

  it("Chinese mode keeps the original text", () => {
    setUiLanguage("zh-CN");
    expect(tx("创建快照")).toBe("创建快照");
  });
});
