// Server-side render smoke tests for every user-facing page.
// These verify that each view produces content (not a blank area) for the data the
// backend returns, and that loading / error / empty states show an honest message.
// They do NOT replace a click-through on real Windows.
import { describe, expect, it } from "vitest";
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
import { buildSubcategoryCards } from "../categoryNav";
import type {
  AdvancedSnapshot,
  AppStateSnapshot,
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
const text = (html: string) => html.replace(/<[^>]+>/g, " ").replace(/\s+/g, " ").trim();

describe("系统概览", () => {
  it("renders metrics, quick settings and categories", () => {
    const html = renderToStaticMarkup(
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
    );
    const t = text(html);
    expect(t).toContain("处理器负载");
    expect(t).toContain("高频快捷开关");
    expect(t).toContain("暂无变更记录");
    expect((html.match(/setting-card/g) ?? []).length).toBeGreaterThan(0);
  });

  it("shows a message instead of a gap when overview is missing", () => {
    const t = text(
      renderToStaticMarkup(
        <HomeDashboard
          appState={appState}
          overview={null}
          quickSettings={[]}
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
    expect(t).toContain("系统概览信息尚未加载");
    expect(t).toContain("暂无可显示的快捷开关");
  });
});

describe("一键替代 Win11 设置", () => {
  it("renders integration status and item controls", () => {
    const details = allSettings.filter((d) => d.item.category === "integration_center");
    expect(details.length).toBeGreaterThan(0);
    const html = renderToStaticMarkup(
      <IntegrationCenter
        status={appState.integration_status}
        details={details}
        onOneClickReplace={noop}
        onProposeChange={noop}
        onOpenUri={noop}
        onToggleFavorite={noop}
      />
    );
    expect(text(html)).toContain("一键替代 Windows 11 原生设置中心");
    expect((html.match(/class="setting-card/g) ?? []).length).toBe(details.length);
  });
});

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

describe("左侧 Windows 11 分类（二级子分类与三级页面）", () => {
  for (const cat of REGULAR) {
    it(`${cat}: hub lists subcategories and every subcategory page has settings`, () => {
      const settings = allSettings.filter((d) => d.item.category === cat);
      expect(settings.length).toBeGreaterThan(0);
      const cards = buildSubcategoryCards(settings);
      expect(cards.length).toBeGreaterThan(0);
      const hub = text(
        renderToStaticMarkup(
          <CategoryBrowser
            category={cat}
            categoryTitle={cat}
            settings={settings}
            selectedSubcategory={null}
            showFlat={false}
            expandedSections={{}}
            focusSettingId={null}
            onSelectSubcategory={noop}
            onToggleFlat={noop}
            onToggleSection={noop}
            onProposeChange={noop}
            onOpenUri={noop}
            onToggleFavorite={noop}
          />
        )
      );
      for (const card of cards) expect(hub).toContain(card.name);
      for (const card of cards) {
        const page = renderToStaticMarkup(
          <CategoryBrowser
            category={cat}
            categoryTitle={cat}
            settings={settings}
            selectedSubcategory={card.name}
            showFlat={false}
            expandedSections={Object.fromEntries(
              card.items.map((d) => [cat + "::" + card.name + "::" + (d.item.subcategory_zh || ""), true])
            )}
            focusSettingId={null}
            onSelectSubcategory={noop}
            onToggleFlat={noop}
            onToggleSection={noop}
            onProposeChange={noop}
            onOpenUri={noop}
            onToggleFavorite={noop}
          />
        );
        expect((page.match(/id="setting-/g) ?? []).length, `${cat} / ${card.name}`).toBeGreaterThan(0);
      }
    });
  }

  it("shows an honest message for an empty category or unknown subcategory", () => {
    const empty = text(
      renderToStaticMarkup(
        <CategoryBrowser
          category="system"
          categoryTitle="系统"
          settings={[]}
          selectedSubcategory={null}
          showFlat={false}
          expandedSections={{}}
          focusSettingId={null}
          onSelectSubcategory={noop}
          onToggleFlat={noop}
          onToggleSection={noop}
          onProposeChange={noop}
          onOpenUri={noop}
          onToggleFavorite={noop}
        />
      )
    );
    expect(empty).toContain("暂时没有可显示的设置项");
    const unknown = text(
      renderToStaticMarkup(
        <CategoryBrowser
          category="system"
          categoryTitle="系统"
          settings={allSettings.filter((d) => d.item.category === "system")}
          selectedSubcategory="不存在的子分类"
          showFlat={false}
          expandedSections={{}}
          focusSettingId={null}
          onSelectSubcategory={noop}
          onToggleFlat={noop}
          onToggleSection={noop}
          onProposeChange={noop}
          onOpenUri={noop}
          onToggleFavorite={noop}
        />
      )
    );
    expect(unknown).toContain("暂时没有可显示的设置项");
  });
});

describe("高级系统管理", () => {
  const render = (props: Partial<React.ComponentProps<typeof AdvancedManagement>> = {}) =>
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
        {...props}
      />
    );

  it("renders all seven tabs and the default monitor tab content", () => {
    const t = text(render());
    for (const label of ["系统监控与磁盘网络", "开机启动项", "Windows 服务", "实时进程", "已安装软件", "系统驱动", "高级策略与演练"]) {
      expect(t).toContain(label);
    }
    expect(t).toContain("磁盘存储卷");
  });

  const tabs = ["startup", "services", "processes", "apps", "drivers"] as const;
  for (const tab of tabs) {
    it(`tab ${tab} renders rows from the snapshot`, () => {
      const html = render({ initialTab: tab });
      expect((html.match(/<tr/g) ?? []).length).toBeGreaterThan(1);
      expect(text(html)).toContain("共 ");
    });
    it(`tab ${tab} shows loading / error / empty messages instead of blank`, () => {
      expect(text(render({ initialTab: tab, advanced: null, advancedLoading: true }))).toContain("正在读取系统信息");
      expect(text(render({ initialTab: tab, advanced: null, advancedError: "boom" }))).toContain("读取失败");
      expect(text(render({ initialTab: tab, advanced: null }))).toContain("尚未读取到数据");
      const empty = { ...advanced, startups: [], services: [], processes: [], apps: [], drivers: [] };
      expect(text(render({ initialTab: tab, advanced: empty }))).toMatch(/未发现|未读取到/);
    });
  }

  it("policies tab renders drill and policy cards in advanced mode", () => {
    const t = text(render({ initialTab: "policies" }));
    expect(t).toContain("演练故障自动回滚");
    expect(t).toContain("刷新 DNS" );
  });

  it("monitor tab explains when overview is missing", () => {
    expect(text(render({ overview: null }))).toContain("系统概览尚未加载");
  });

  it("sandbox snapshot fixture has content for each list", () => {
    expect(advanced.startups.length).toBeGreaterThan(0);
    expect(advanced.services.length).toBeGreaterThan(0);
    expect(advanced.processes.length).toBeGreaterThan(0);
    expect(advanced.apps.length).toBeGreaterThan(0);
    expect(advanced.drivers.length).toBeGreaterThan(0);
  });

  it("advanced policies exist in advanced mode", () => {
    expect(allSettings.filter((d) => d.item.category === "advanced_management").length).toBeGreaterThan(0);
  });
});

describe("配置快照与恢复 / 操作历史 / 安全审计日志", () => {
  it("snapshots render list and empty message", () => {
    const props = { activeDiff: null, onCreateSnapshot: noop, onDiffSnapshot: noop, onPlanRestore: noop };
    expect(text(renderToStaticMarkup(<SnapshotsView snapshots={snapshots} {...props} />))).toContain("恢复此快照");
    expect(text(renderToStaticMarkup(<SnapshotsView snapshots={[]} {...props} />))).toContain("还没有配置快照");
  });

  it("history renders empty message", () => {
    expect(text(renderToStaticMarkup(<OperationHistoryView entries={[]} onRestore={noop} />))).toContain("还没有操作记录");
  });

  it("audit renders empty message", () => {
    expect(text(renderToStaticMarkup(<AuditLogView logs={[]} />))).toContain("尚无系统变更记录");
  });
});

describe("全局智能搜索", () => {
  it("renders search controls", () => {
    const t = text(renderToStaticMarkup(<GlobalSearchView searchHistory={[]} onNavigateSetting={noop} />));
    expect(t).toContain("全部实现状态");
  });
});

describe("首次启动初始化设置", () => {
  it("renders theme, accent, mode and density options", () => {
    const t = text(
      renderToStaticMarkup(
        <SetupDialog
          firstRun
          accents={[
            { id: "blue", color: "#4cc2ff", label: "Windows 蓝" },
            { id: "amber", color: "#f7c948", label: "琥珀金" },
          ]}
          initial={{ theme: "dark", accent: "blue", density: "standard", material: "soft-glass", mode: "STANDARD" }}
          onPreview={noop}
          onFinish={noop}
        />
      )
    );
    for (const label of ["欢迎使用 Rudderset", "浅色", "深色", "跟随 Windows", "Windows 蓝", "标准模式", "高级模式", "紧凑", "材质风格", "柔光玻璃", "轻透磨砂", "完成设置并开始使用"]) {
      expect(t).toContain(label);
    }
    expect(t).toContain("不会自动提升管理员权限");
  });
});
