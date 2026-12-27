import { describe, expect, it } from "vitest";
import {
  encodeDnsCustom,
  inferDnsPresetFromSummary,
  isIpv4,
  isIpv6,
  parseDnsCustom,
  selectControlValue,
  validateDnsCustomFields,
} from "../dnsProfile";

describe("dnsProfile helpers", () => {
  it("validates ipv4/ipv6", () => {
    expect(isIpv4("1.1.1.1")).toBe(true);
    expect(isIpv4("256.1.1.1")).toBe(false);
    expect(isIpv6("2606:4700:4700::1111")).toBe(true);
    expect(isIpv6("2001:4860:4860:0:0:0:0:8888")).toBe(true);
    expect(isIpv6("not-an-ip")).toBe(false);
  });

  it("encodes and parses custom payloads", () => {
    const encoded = encodeDnsCustom({
      v4Primary: "1.1.1.1",
      v4Secondary: "1.0.0.1",
      v6Primary: "2606:4700:4700::1111",
      v6Secondary: "",
    });
    expect(encoded).toBe("custom:1.1.1.1,1.0.0.1;v6:2606:4700:4700::1111");
    expect(parseDnsCustom(encoded)).toEqual({
      v4Primary: "1.1.1.1",
      v4Secondary: "1.0.0.1",
      v6Primary: "2606:4700:4700::1111",
      v6Secondary: "",
    });
  });

  it("rejects incomplete custom fields", () => {
    expect(
      validateDnsCustomFields({
        v4Primary: "",
        v4Secondary: "",
        v6Primary: "",
        v6Secondary: "",
      })
    ).toBeTruthy();
    expect(
      validateDnsCustomFields({
        v4Primary: "1.1.1.1",
        v4Secondary: "",
        v6Primary: "",
        v6Secondary: "",
      })
    ).toBeNull();
  });

  it("never returns unmatched summary as select value (garbled-select fix)", () => {
    const options = [
      { value: "dhcp" },
      { value: "alidns" },
      { value: "cloudflare" },
      { value: "google" },
      { value: "custom" },
    ];
    const summary =
      "dns_profile: Loopback Pseudo-Interface 1:[dhcp_or_none] || WLAN:[114.114.114.114,8.8.8.8]";
    const v = selectControlValue(summary, options, "dhcp");
    expect(options.some((o) => o.value === v)).toBe(true);
    expect(v).toBe("custom");
    expect(selectControlValue("dhcp", options)).toBe("dhcp");
    expect(selectControlValue("custom:9.9.9.9", options)).toBe("custom");
  });

  it("infers presets from summary", () => {
    expect(
      inferDnsPresetFromSummary("dns_profile: WLAN:[8.8.8.8,8.8.4.4]")
    ).toBe("google");
    expect(
      inferDnsPresetFromSummary("dns_profile: WLAN:[223.5.5.5,223.6.6.6]")
    ).toBe("alidns");
    expect(
      inferDnsPresetFromSummary("dns_profile: eth:[dhcp_or_none]")
    ).toBe("dhcp");
  });
});
