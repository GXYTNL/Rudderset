import { afterEach, describe, expect, it } from "vitest";
import React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { InAppFeaturePanel } from "../components/InAppFeaturePanels";
import { setUiLanguage } from "../locale";
import type { SettingDetail } from "../types";

const HAN = /[\u3400-\u9fff\uf900-\ufaff]/;

function makeDetail(id: string, value: string): SettingDetail {
  return {
    item: {
      id,
      title_zh: id,
      title_en: id,
      description_zh: "",
      category: "system",
      subcategory_zh: "test",
      subcategory_en: "test",
      aliases: [],
      pinyin: "",
      pinyin_initials: "",
      tags: [],
      status: "MANAGED",
      risk_level: "LOW",
      permission_level: "USER",
      recoverable: false,
      requires_confirmation: false,
      advanced_only: false,
      control: { kind: "action", action_label: "run" } as any,
      default_value: { type: "string", value: "refresh" },
      registry_or_api_hint: "",
    },
    current_value: { type: "string", value },
    is_favorite: false,
  } as unknown as SettingDetail;
}

afterEach(() => setUiLanguage("zh-CN"));

const CASES: Array<[string, string, string]> = [
  ["system.focus_session_duration", "focus_session: duration=25; active=0; end_at=0; prev_dnd=off; note=in_app_focus_session", "25:00"],
  ["gaming.xbox_networking", "xbox_networking: internet=ok; xbox_live=ok; teredo=qualified; nat=open; services=XboxNetApiSvc:running|iphlpsvc:running; note=checked", "XboxNetApiSvc"],
  ["personalization.fonts_installed", "fonts_installed: machine=1 user=1 total=2 truncated=0 ; items=Segoe UI (TrueType)|system|segoeui.ttf||JetBrains Mono (TrueType)|user|JetBrainsMono.ttf ; names=Segoe UI (TrueType)||JetBrains Mono (TrueType) ; note=in_app_font_manager", "JetBrains Mono"],
  ["advanced.cleanmgr", "disk_cleanup: categories=2 total_bytes=3145728 freed_bytes=1048576 items=user_temp|用户临时文件|1048576|0||wu_cache|Windows 更新下载缓存|2097152|1 ; note=in_app_disk_cleanup", "3.0 MB"],
  ["system.troubleshoot", "troubleshoot: pack=network; mode=diagnose; checks=pass|DNS|ok||warn|Winsock|check ; note=completed_with_warnings", "DNS"],
  ["apps.startup_impact_view", "startup_items: count=2; items=hkcu\\run::edge|1|Microsoft Edge|HKCU Run|msedge.exe||hkcu\\run::steam|0|Steam|HKCU Run|steam.exe ; note=in_app_startup_manager", "Microsoft Edge"],
  ["apps.installed_apps_uri", "installed_apps: count=2; items=Visual Studio Code|1.96.0|Microsoft|1||7-Zip|24.09|Igor Pavlov|1 ; note=in_app_installed_apps", "Visual Studio Code"],
];

describe("InAppFeaturePanel (0.1.7)", () => {
  for (const [id, raw, expected] of CASES) {
    it(`renders ${id} in Chinese and English with no leftover Chinese in en-US`, () => {
      setUiLanguage("zh-CN");
      const zhHtml = renderToStaticMarkup(
        <InAppFeaturePanel detail={makeDetail(id, raw)} onProposeChange={() => {}} />
      );
      expect(zhHtml).toContain(expected);

      setUiLanguage("en-US");
      const enHtml = renderToStaticMarkup(
        <InAppFeaturePanel detail={makeDetail(id, raw)} onProposeChange={() => {}} />
      );
      expect(enHtml).toContain(expected);
      // Exclude the customizable font sample text input value which intentionally contains bilingual preview text
      const stripped = enHtml.replace(/The quick brown fox 123456 — 敏捷的棕色狐狸/g, "");
      const textOnly = stripped.replace(/<[^>]+>/g, " ");
      expect(HAN.test(textOnly), `leftover Chinese in ${id}: ${textOnly}`).toBe(false);
    });
  }
});
