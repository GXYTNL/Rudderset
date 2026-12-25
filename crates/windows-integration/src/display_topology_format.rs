//! Cross-platform helpers for the connected-displays / topology summary.
//!
//! Format (one row per active monitor):
//! `displays (N): Label (\\.\DISPLAY1) 2560x1600@165 pos=0,0 ori=0* || ... ; hdr=...`
//!
//! `ori` is degrees: 0 / 90 / 180 / 270. Primary rows end with `*`.
//! Absolute move, relative place, and orientation with readback — **not** a
//! full drag-canvas layout editor.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayMonitor {
    pub label: String,
    pub device: String,
    pub width: u32,
    pub height: u32,
    pub hz: u32,
    pub x: i32,
    pub y: i32,
    /// Degrees: 0, 90, 180, 270.
    pub orientation: u32,
    pub primary: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayTopologySummary {
    pub monitors: Vec<DisplayMonitor>,
    pub hdr_suffix: String,
}

impl DisplayMonitor {
    pub fn mode_string(&self) -> String {
        format!("{}x{}@{}", self.width, self.height, self.hz)
    }

    /// Width/height as laid out on the virtual desktop (orientation-aware).
    pub fn effective_size(&self) -> (u32, u32) {
        match self.orientation {
            90 | 270 => (self.height, self.width),
            _ => (self.width, self.height),
        }
    }
}

pub fn normalize_orientation_degrees(raw: u32) -> Option<u32> {
    match raw {
        0 | 90 | 180 | 270 => Some(raw),
        _ => None,
    }
}

#[allow(dead_code)]
pub fn orientation_from_dmdo(dmdo: u32) -> u32 {
    match dmdo {
        1 => 90,
        2 => 180,
        3 => 270,
        _ => 0,
    }
}

#[allow(dead_code)]
pub fn dmdo_from_orientation(degrees: u32) -> Option<u32> {
    match degrees {
        0 => Some(0),
        90 => Some(1),
        180 => Some(2),
        270 => Some(3),
        _ => None,
    }
}

pub fn format_display_topology_summary(monitors: &[DisplayMonitor], hdr_suffix: &str) -> String {
    let n = monitors.len();
    let hdr = if hdr_suffix.is_empty() {
        "hdr=unavailable".to_string()
    } else {
        hdr_suffix.to_string()
    };
    if n == 0 {
        return format!("displays (0): (none) ; {hdr}");
    }
    let body = monitors
        .iter()
        .map(|m| {
            let star = if m.primary { "*" } else { "" };
            format!(
                "{} ({}) {} pos={},{} ori={}{}",
                sanitize_token(&m.label),
                m.device.trim(),
                m.mode_string(),
                m.x,
                m.y,
                m.orientation,
                star
            )
        })
        .collect::<Vec<_>>()
        .join(" || ");
    format!("displays ({n}): {body} ; {hdr}")
}

fn sanitize_token(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '|' | ';' | '=' | '\n' | '\r' => '_',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(64)
        .collect()
}

pub fn parse_display_topology_summary(raw: &str) -> DisplayTopologySummary {
    let s = raw.trim();
    let mut hdr_suffix = String::new();
    let list_part = if let Some((left, right)) = s.split_once(" ; ") {
        hdr_suffix = right.trim().to_string();
        left
    } else {
        s
    };
    let body = if let Some(idx) = list_part.find("): ") {
        &list_part[idx + 3..]
    } else if let Some(idx) = list_part.find(':') {
        &list_part[idx + 1..]
    } else {
        return DisplayTopologySummary {
            monitors: Vec::new(),
            hdr_suffix,
        };
    };
    let body = body.trim();
    if body.is_empty() || body == "(none)" {
        return DisplayTopologySummary {
            monitors: Vec::new(),
            hdr_suffix,
        };
    }
    let monitors = body
        .split("||")
        .filter_map(|row| parse_one_monitor(row.trim()))
        .collect();
    DisplayTopologySummary {
        monitors,
        hdr_suffix,
    }
}

fn parse_one_monitor(row: &str) -> Option<DisplayMonitor> {
    if row.is_empty() {
        return None;
    }
    let primary = row.ends_with('*');
    let base = if primary {
        row[..row.len() - 1].trim()
    } else {
        row
    };
    let open = base.rfind('(')?;
    let close = base.rfind(')')?;
    if open >= close {
        return None;
    }
    let label = base[..open].trim().to_string();
    let device = base[open + 1..close].trim().to_string();
    let rest = base[close + 1..].trim();
    let mut width = 0u32;
    let mut height = 0u32;
    let mut hz = 0u32;
    let mut x = 0i32;
    let mut y = 0i32;
    let mut orientation = 0u32;
    for part in rest.split_whitespace() {
        if let Some((w, rest2)) = part.split_once('x') {
            if let Some((h, hz_s)) = rest2.split_once('@') {
                width = w.parse().unwrap_or(0);
                height = h.parse().unwrap_or(0);
                hz = hz_s.parse().unwrap_or(0);
                continue;
            }
        }
        if let Some(v) = part.strip_prefix("pos=") {
            if let Some((xs, ys)) = v.split_once(',') {
                x = xs.parse().unwrap_or(0);
                y = ys.parse().unwrap_or(0);
            }
        } else if let Some(v) = part.strip_prefix("ori=") {
            orientation = normalize_orientation_degrees(v.parse().unwrap_or(0)).unwrap_or(0);
        }
    }
    Some(DisplayMonitor {
        label: if label.is_empty() {
            device.clone()
        } else {
            label
        },
        device,
        width,
        height,
        hz,
        x,
        y,
        orientation,
        primary,
    })
}

#[allow(dead_code)]
pub fn find_monitor<'a>(monitors: &'a [DisplayMonitor], want: &str) -> Option<&'a DisplayMonitor> {
    let want = want.trim().trim_matches('"');
    monitors.iter().find(|m| {
        m.device.eq_ignore_ascii_case(want)
            || m.label.eq_ignore_ascii_case(want)
            || m.device.to_ascii_lowercase().ends_with(&want.to_ascii_lowercase())
    })
}

#[allow(dead_code)]
pub fn find_monitor_mut<'a>(
    monitors: &'a mut [DisplayMonitor],
    want: &str,
) -> Option<&'a mut DisplayMonitor> {
    let want_l = want.trim().trim_matches('"').to_ascii_lowercase();
    monitors.iter_mut().find(|m| {
        m.device.eq_ignore_ascii_case(&want_l)
            || m.label.eq_ignore_ascii_case(&want_l)
            || m.device.to_ascii_lowercase().ends_with(&want_l)
    })
}

/// Shift all monitors so the primary sits at (0,0). No-op if none is primary.
pub fn normalize_primary_origin(monitors: &mut [DisplayMonitor]) {
    let Some(primary) = monitors.iter().find(|m| m.primary) else {
        return;
    };
    let dx = primary.x;
    let dy = primary.y;
    if dx == 0 && dy == 0 {
        return;
    }
    for m in monitors.iter_mut() {
        m.x -= dx;
        m.y -= dy;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceSide {
    LeftOf,
    RightOf,
    Above,
    Below,
}

impl PlaceSide {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "left_of" | "left" | "leftof" => Some(Self::LeftOf),
            "right_of" | "right" | "rightof" => Some(Self::RightOf),
            "above" | "top_of" | "top" => Some(Self::Above),
            "below" | "bottom_of" | "bottom" => Some(Self::Below),
            _ => None,
        }
    }
}

/// Compute new (x,y) for target placed relative to reference.
pub fn place_relative(
    target: &DisplayMonitor,
    reference: &DisplayMonitor,
    side: PlaceSide,
) -> (i32, i32) {
    let (tw, th) = target.effective_size();
    let (rw, rh) = reference.effective_size();
    match side {
        PlaceSide::RightOf => (reference.x + rw as i32, reference.y),
        PlaceSide::LeftOf => (reference.x - tw as i32, reference.y),
        PlaceSide::Below => (reference.x, reference.y + rh as i32),
        PlaceSide::Above => (reference.x, reference.y - th as i32),
    }
}

fn device_matches(m: &DisplayMonitor, want: &str) -> bool {
    let want = want.trim().trim_matches('"');
    m.device.eq_ignore_ascii_case(want)
        || m.label.eq_ignore_ascii_case(want)
        || m.device
            .to_ascii_lowercase()
            .ends_with(&want.to_ascii_lowercase())
}

/// Apply an in-memory topology command. Returns Err message on validation failure.
pub fn apply_topology_command_in_memory(
    monitors: &mut Vec<DisplayMonitor>,
    cmd: &str,
) -> Result<(), String> {
    let c = cmd.trim();
    if c.is_empty()
        || c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("idle")
        || c.eq_ignore_ascii_case("list")
    {
        return Ok(());
    }
    if let Some(target) = c.strip_prefix("primary:") {
        let want = target.trim();
        let Some(idx) = monitors.iter().position(|m| device_matches(m, want)) else {
            return Err(format!("未找到活动显示器 '{want}'"));
        };
        for (i, m) in monitors.iter_mut().enumerate() {
            m.primary = i == idx;
        }
        let (nx, ny) = (monitors[idx].x, monitors[idx].y);
        for m in monitors.iter_mut() {
            m.x -= nx;
            m.y -= ny;
        }
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("move:") {
        let Some((dev, coords)) = rest.rsplit_once(':') else {
            return Err("move: 格式为 move:<设备>:X,Y".into());
        };
        let Some((xs, ys)) = coords.split_once(',') else {
            return Err("move: 坐标须为 X,Y".into());
        };
        let x: i32 = xs
            .trim()
            .parse()
            .map_err(|_| "move: 无效 X".to_string())?;
        let y: i32 = ys
            .trim()
            .parse()
            .map_err(|_| "move: 无效 Y".to_string())?;
        let Some(m) = find_monitor_mut(monitors, dev) else {
            return Err(format!("未找到活动显示器 '{dev}'"));
        };
        if m.primary && (x != 0 || y != 0) {
            return Err("主显示器位置固定为 (0,0)；请移动其他显示器，或先切换主屏".into());
        }
        m.x = x;
        m.y = y;
        normalize_primary_origin(monitors);
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("orient:") {
        let Some((dev, ori_s)) = rest.rsplit_once(':') else {
            return Err("orient: 格式为 orient:<设备>:0|90|180|270".into());
        };
        let degrees: u32 = ori_s
            .trim()
            .parse()
            .map_err(|_| "orient: 无效角度".to_string())?;
        let Some(degrees) = normalize_orientation_degrees(degrees) else {
            return Err("orient: 仅支持 0/90/180/270".into());
        };
        let Some(m) = find_monitor_mut(monitors, dev) else {
            return Err(format!("未找到活动显示器 '{dev}'"));
        };
        m.orientation = degrees;
        normalize_primary_origin(monitors);
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("place:") {
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() != 3 {
            return Err(
                "place: 格式为 place:<设备>:left_of|right_of|above|below:<参照设备>".into(),
            );
        }
        let (dev, side_s, ref_dev) = (parts[0], parts[1], parts[2]);
        let Some(side) = PlaceSide::parse(side_s) else {
            return Err(format!("未知相对位置 '{side_s}'"));
        };
        if find_monitor(monitors, dev).is_none() {
            return Err(format!("未找到活动显示器 '{dev}'"));
        }
        if find_monitor(monitors, ref_dev).is_none() {
            return Err(format!("未找到参照显示器 '{ref_dev}'"));
        }
        if find_monitor(monitors, dev)
            .map(|m| m.primary)
            .unwrap_or(false)
        {
            return Err("不能对主显示器做相对放置；主屏固定在 (0,0)".into());
        }
        let target_snapshot = find_monitor(monitors, dev).cloned().unwrap();
        let reference_snapshot = find_monitor(monitors, ref_dev).cloned().unwrap();
        if target_snapshot
            .device
            .eq_ignore_ascii_case(&reference_snapshot.device)
        {
            return Err("参照显示器不能是自身".into());
        }
        let (nx, ny) = place_relative(&target_snapshot, &reference_snapshot, side);
        if let Some(m) = find_monitor_mut(monitors, dev) {
            m.x = nx;
            m.y = ny;
        }
        normalize_primary_origin(monitors);
        return Ok(());
    }
    if let Some(rest) = c.strip_prefix("layout:") {
        let mut next = monitors.clone();
        for chunk in rest.split('|') {
            let chunk = chunk.trim();
            if chunk.is_empty() {
                continue;
            }
            let Some((dev, coords)) = chunk.split_once(':') else {
                return Err("layout: 每段须为 设备:x,y,ori".into());
            };
            let bits: Vec<&str> = coords.split(',').collect();
            if bits.len() < 3 {
                return Err("layout: 须含 x,y,ori".into());
            }
            let x: i32 = bits[0]
                .trim()
                .parse()
                .map_err(|_| "layout: 无效 x".to_string())?;
            let y: i32 = bits[1]
                .trim()
                .parse()
                .map_err(|_| "layout: 无效 y".to_string())?;
            let ori: u32 = bits[2]
                .trim()
                .parse()
                .map_err(|_| "layout: 无效 ori".to_string())?;
            let Some(ori) = normalize_orientation_degrees(ori) else {
                return Err("layout: ori 仅支持 0/90/180/270".into());
            };
            let mark_primary = bits
                .get(3)
                .map(|b| matches!(b.trim(), "1" | "primary" | "*"))
                .unwrap_or(false);
            let Some(m) = find_monitor_mut(&mut next, dev) else {
                return Err(format!("layout: 未找到显示器 '{dev}'"));
            };
            m.x = x;
            m.y = y;
            m.orientation = ori;
            if mark_primary {
                let device = m.device.clone();
                for n in next.iter_mut() {
                    n.primary = n.device == device;
                }
            }
        }
        normalize_primary_origin(&mut next);
        *monitors = next;
        return Ok(());
    }
    Err(format!(
        "未知显示拓扑命令 '{c}'（支持 refresh、primary:<设备>、move:<设备>:X,Y、orient:<设备>:0|90|180|270、place:<设备>:left_of|right_of|above|below:<参照>；不是拖拽画布编辑器）"
    ))
}

/// Build restore commands that re-apply a previous summary's layout.
pub fn layout_restore_commands(prev_summary: &str) -> Result<Vec<String>, String> {
    let parsed = parse_display_topology_summary(prev_summary);
    if parsed.monitors.is_empty() {
        return Err("操作前没有显示器列表，不能恢复布局。".into());
    }
    let layout_body = parsed
        .monitors
        .iter()
        .map(|m| {
            format!(
                "{}:{},{},{}{}",
                m.device,
                m.x,
                m.y,
                m.orientation,
                if m.primary { ",1" } else { "" }
            )
        })
        .collect::<Vec<_>>()
        .join("|");
    Ok(vec![format!("layout:{layout_body}")])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<DisplayMonitor> {
        vec![
            DisplayMonitor {
                label: "Panel".into(),
                device: r"\\.\DISPLAY1".into(),
                width: 2560,
                height: 1600,
                hz: 165,
                x: 0,
                y: 0,
                orientation: 0,
                primary: true,
            },
            DisplayMonitor {
                label: "HDMI".into(),
                device: r"\\.\DISPLAY2".into(),
                width: 1920,
                height: 1080,
                hz: 60,
                x: 2560,
                y: 0,
                orientation: 0,
                primary: false,
            },
        ]
    }

    #[test]
    fn roundtrip_summary_with_pos_ori() {
        let s = format_display_topology_summary(&sample(), "hdr=unavailable");
        assert!(s.contains("pos=0,0"));
        assert!(s.contains("pos=2560,0"));
        assert!(s.contains("ori=0*"));
        let parsed = parse_display_topology_summary(&s);
        assert_eq!(parsed.monitors.len(), 2);
        assert!(parsed.monitors[0].primary);
        assert_eq!(parsed.monitors[1].x, 2560);
    }

    #[test]
    fn place_left_of_primary() {
        let mut m = sample();
        apply_topology_command_in_memory(
            &mut m,
            concat!("place:", r"\\.\DISPLAY2", ":left_of:", r"\\.\DISPLAY1"),
        )
        .unwrap();
        let secondary = find_monitor(&m, r"\\.\DISPLAY2").unwrap();
        assert_eq!(secondary.x, -1920);
        assert_eq!(secondary.y, 0);
        assert_eq!(find_monitor(&m, r"\\.\DISPLAY1").unwrap().x, 0);
    }

    #[test]
    fn reject_move_primary_off_origin() {
        let mut m = sample();
        let err = apply_topology_command_in_memory(
            &mut m,
            concat!("move:", r"\\.\DISPLAY1", ":100,0"),
        )
        .unwrap_err();
        assert!(err.contains("主显示器"));
    }

    #[test]
    fn orient_and_restore_layout() {
        let mut m = sample();
        apply_topology_command_in_memory(
            &mut m,
            concat!("orient:", r"\\.\DISPLAY2", ":90"),
        )
        .unwrap();
        assert_eq!(find_monitor(&m, r"\\.\DISPLAY2").unwrap().orientation, 90);
        let summary = format_display_topology_summary(&m, "hdr=unavailable");
        let cmds = layout_restore_commands(&summary).unwrap();
        assert_eq!(cmds.len(), 1);
        assert!(cmds[0].starts_with("layout:"));
        assert!(cmds[0].contains("90"));
    }

    #[test]
    fn primary_switch_recenters() {
        let mut m = sample();
        apply_topology_command_in_memory(
            &mut m,
            concat!("primary:", r"\\.\DISPLAY2"),
        )
        .unwrap();
        let p = find_monitor(&m, r"\\.\DISPLAY2").unwrap();
        assert!(p.primary);
        assert_eq!((p.x, p.y), (0, 0));
        let old = find_monitor(&m, r"\\.\DISPLAY1").unwrap();
        assert!(!old.primary);
        assert_eq!(old.x, -2560);
    }

    #[test]
    fn parses_legacy_summary_without_pos() {
        let s = concat!(
            "displays (2): Panel (",
            r"\\.\DISPLAY1",
            ") 2560x1600@165* || HDMI (",
            r"\\.\DISPLAY2",
            ") 1920x1080@60 ; hdr=unavailable"
        );
        let parsed = parse_display_topology_summary(s);
        assert_eq!(parsed.monitors.len(), 2);
        assert!(parsed.monitors[0].primary);
        assert_eq!(parsed.monitors[0].x, 0);
        assert_eq!(parsed.monitors[1].width, 1920);
    }
}
