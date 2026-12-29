import { afterEach, describe, expect, it } from "vitest";
import { summarizeStructuredCurrent } from "../wireSummary";
import { setUiLanguage } from "../locale";

const STARTUP =
  'startup_items: count=8; items=hkcu\\run::argus|1|Argus|当前用户 Run|"C:\\Program Files\\Argus Privileged\\runtime\\dev.argus.taskmanager\\S-1-5-21-1072618784-2429106647-3811780860-1001\\argus-launcher.exe" --argus-launch dev.argus.taskmanager --hidden||hklm\\run::b|0|B|本机 Run|b.exe||hklm\\run::c|1|C|本机 Run|c.exe ; note=in_app_startup_manager';

afterEach(() => setUiLanguage("zh-CN"));

describe("structured current-value summaries", () => {
  it("summarizes startup items in Chinese and English", () => {
    setUiLanguage("zh-CN");
    const zh = summarizeStructuredCurrent(STARTUP)!;
    expect(zh).toBe("3 项启动项（已启用 2 项）");
    expect(zh).not.toContain("||");
    setUiLanguage("en-US");
    expect(summarizeStructuredCurrent(STARTUP)).toBe("3 startup items (2 enabled)");
  });

  it("summarizes the other in-app payloads without wire syntax", () => {
    setUiLanguage("zh-CN");
    const cases: Array<[string, string]> = [
      ["installed_apps: count=2; items=Visual Studio Code|1.96.0|Microsoft|1||7-Zip|24.09|Igor Pavlov|1 ; note=in_app_installed_apps", "已安装 2 个应用"],
      ["fonts_installed: machine=3 user=1 total=4 truncated=0 ; items=Segoe UI (TrueType)|system|segoeui.ttf||Arial (TrueType)|system|arial.ttf ; note=x", "已安装 4 个字体（系统 3 · 用户 1）"],
      ["disk_cleanup: categories=2 total_bytes=3145728 freed_bytes=1048576 items=user_temp|用户临时文件|1048576|0||wu_cache|Windows 更新下载缓存|2097152|1 ; note=in_app_disk_cleanup", "2 个清理类别 · 可释放 3.0 MB · 已释放 1.0 MB"],
      ["troubleshoot: pack=network; mode=diagnose; checks=pass|DNS|ok||warn|Winsock|check ; note=completed_with_warnings", "网络诊断与修复 · 通过 1 · 警告 1"],
      ["xbox_networking: internet=ok; xbox_live=ok; teredo=qualified; nat=open; services=XboxNetApiSvc:running|iphlpsvc:running; note=checked", "Internet 正常 · Xbox Live 正常 · NAT 开放"],
      ["focus_session: duration=25; active=0; end_at=0; prev_dnd=off; note=in_app_focus_session", "未开始专注 · 时长 25 分钟"],
    ];
    for (const [raw, expected] of cases) {
      expect(summarizeStructuredCurrent(raw)).toBe(expected);
    }
  });

  it("never returns pipe-delimited dumps for unknown structured payloads", () => {
    const s = summarizeStructuredCurrent("devices: count=2; items=a|1|b||c|0|d ; note=x");
    expect(s).not.toBeNull();
    expect(s!).not.toContain("||");
  });

  it("leaves ordinary values alone", () => {
    expect(summarizeStructuredCurrent("dark")).toBeNull();
    expect(summarizeStructuredCurrent("C:\\Program Files\\App\\app.exe")).toBeNull();
    expect(summarizeStructuredCurrent("https://example.com/a")).toBeNull();
  });
});
