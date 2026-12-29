/** Map raw wire/select values to human labels (zh source; tx() for English). */
import { tx } from "./locale";

const VALUE_LABELS: Record<string, string> = {
  windows_and_tabs: "窗口和标签页",
  desktop: "桌面",
  sleep: "睡眠",
  hibernate: "休眠",
  shutdown: "关机",
  do_nothing: "不采取任何操作",
  medium: "中",
  low: "低",
  high: "高",
  off: "关",
  on: "开",
  never: "从不",
  unknown: "未知",
  unavailable: "不可用",
  internal: "仅电脑屏幕",
  clone: "复制",
  extend: "扩展",
  external: "仅第二屏幕",
  this_pc: "此电脑",
  home: "主页",
  onedrive: "OneDrive",
  daily: "每天",
  weekly: "每周",
  monthly: "每月",
  during_low_disk: "磁盘空间不足时",
  start_taskbar: "开始菜单和任务栏",
  taskbar_only: "仅任务栏",
  when_full: "任务栏满时合并",
  always: "始终",
  balanced: "平衡",
  power_saver: "节能",
  high_performance: "高性能",
  ultimate_performance: "卓越性能",
  cabc_probe: "内容自适应亮度由显示驱动决定，应用内仅探测，不能直接开关。",
  "(unparsed)": "未解析",
  unparsed: "未解析",
};

export function labelWireValue(raw: string): string {
  const s = raw.trim();
  if (!s) return s;
  const mapped = VALUE_LABELS[s] ?? VALUE_LABELS[s.toLowerCase()];
  return mapped ? tx(mapped) : s;
}

export function labelWireValueDeep(raw: string): string {
  // Replace known tokens inside free-form summaries.
  return raw.replace(/\b([a-z][a-z0-9_]{1,40})\b/gi, (m) => {
    const hit = VALUE_LABELS[m] ?? VALUE_LABELS[m.toLowerCase()];
    return hit ? tx(hit) : m;
  }).replace(/\(unparsed\)/gi, tx("未解析"));
}
