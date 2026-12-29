import { isEnglishUi } from "./locale";

export interface WifiInterface {
  iface: string;
  state: string;
  connected: string;
  ssids: string[];
  profiles: string[];
}

export function isWifiPayload(raw: string): boolean {
  return /^wifi(?:\s+iface=|:\s)/i.test(raw.trim());
}

function splitList(s: string | undefined): string[] {
  if (!s || s.trim() === "(none)") return [];
  return s.split("||").map((x) => x.trim()).filter(Boolean);
}

export function parseWifiPayload(raw: string): WifiInterface[] {
  const s = raw.trim();
  if (!/^wifi\s+iface=/i.test(s)) return [];
  return s.replace(/^wifi\s+/i, "").split(/\s+;;\s+(?=iface=)/i).map((part) => {
    const m = /^iface=([\s\S]*?)\s+state=([a-z_]+)(?:\s+connected=([\s\S]*?))?(?:\s+ssids=([\s\S]*?))?(?:\s+profiles=([\s\S]*))?$/i.exec(part);
    if (!m) return { iface: "", state: "unknown", connected: "", ssids: [], profiles: [] };
    return {
      iface: (m[1] ?? "").trim(),
      state: (m[2] ?? "unknown").toLowerCase(),
      connected: (m[3] ?? "").trim(),
      ssids: splitList(m[4]),
      profiles: splitList(m[5]),
    };
  });
}

function oneStatus(w: WifiInterface): string {
  const en = isEnglishUi();
  switch (w.state) {
    case "connected":
      if (w.connected && w.connected !== "(unknown)" && w.connected !== "(none)") {
        return en ? "Connected: " + w.connected : "已连接：" + w.connected;
      }
      return en ? "Connected" : "已连接";
    case "disconnected":
      return en ? "Not connected" : "未连接";
    case "associating":
    case "authenticating":
      return en ? "Connecting" : "正在连接";
    case "disconnecting":
      return en ? "Disconnecting" : "正在断开";
    case "discovering":
      return en ? "Searching for networks" : "正在搜索网络";
    case "not_ready":
      return en ? "Wireless adapter not ready" : "无线网卡未就绪";
    case "ad_hoc":
      return en ? "Connected to an ad hoc network" : "已连接临时无线网络";
    default:
      return en ? "Wireless status unknown" : "无线网络状态未知";
  }
}

export function formatWifiStatus(raw: string): string | null {
  const s = raw.trim();
  if (!isWifiPayload(s)) return null;
  const en = isEnglishUi();
  if (/^wifi:/i.test(s)) {
    if (/no_interfaces/i.test(s)) return en ? "No wireless adapter found" : "未发现无线网卡";
    return en ? "Unable to read wireless network status" : "无法读取无线网络状态";
  }
  const all = parseWifiPayload(s);
  const connected = all.filter((w) => w.state === "connected");
  if (connected.length) return connected.map(oneStatus).join(" · ");
  return all.length ? oneStatus(all[0]) : en ? "Wireless status unknown" : "无线网络状态未知";
}

/** Display label for Wi-Fi commands recorded as target values. */
export function wifiActionLabel(raw: string): string | null {
  const s = raw.trim();
  const lower = s.toLowerCase();
  const en = isEnglishUi();
  if (lower === "scan") return en ? "Scan for nearby networks" : "扫描附近网络";
  if (lower === "disconnect") return en ? "Disconnect Wi-Fi" : "断开无线网络";
  if (s.startsWith("connect:")) return (en ? "Connect to: " : "连接：") + s.slice(8);
  if (s.startsWith("join:")) return (en ? "Join: " : "加入：") + s.slice(5).split(String.fromCharCode(31))[0].split(String.fromCharCode(10))[0];
  if (s.startsWith("import_profile:")) return en ? "Import Wi-Fi profile" : "导入无线网络配置";
  return null;
}
