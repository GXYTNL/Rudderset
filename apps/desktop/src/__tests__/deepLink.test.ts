import { describe, expect, it } from "vitest";
import { parseDeepLink } from "../deepLink";

describe("parseDeepLink", () => {
  it("parses category settings links", () => {
    expect(parseDeepLink("rudderset://settings/network_and_internet")).toEqual({
      kind: "view",
      view: "cat:network_and_internet",
    });
  });

  it("parses search links with query", () => {
    expect(parseDeepLink("rudderset://search?q=%E4%BB%A3%E7%90%86")).toEqual({
      kind: "search",
      query: "代理",
    });
  });

  it("parses item links", () => {
    expect(parseDeepLink("rudderset://item/privacy.diagnostic_level")).toEqual({
      kind: "item",
      settingId: "privacy.diagnostic_level",
    });
  });

  it("parses top-level views and rejects non-rudderset URLs", () => {
    expect(parseDeepLink("RUDDERSET://snapshots")).toEqual({
      kind: "view",
      view: "snapshots",
    });
    expect(parseDeepLink("https://evil.example")).toBeNull();
    expect(parseDeepLink("")).toBeNull();
  });
});
