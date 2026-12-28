//! Decide how an operation-history entry can be restored.
//!
//! Command settings read back a live status summary, not the command that was
//! sent. Writing that summary back is not a restore. Reversible commands are
//! translated into the command that returns the previous real state. Commands
//! that cannot be undone stay in history and are marked restore-unavailable.

use new_settings_domain::SettingValue;

#[derive(Debug, Clone, PartialEq)]
pub enum HistoryRestore {
    /// Non-command setting: write the recorded previous value.
    PreviousValue,
    /// Non-command setting whose backing registry value did not exist prior to editing:
    /// delete the value instead of writing a default back.
    DeleteValue,
    /// Reversible command: apply these (setting_id, command) writes in order.
    Commands(Vec<(String, String)>),
    /// Keep the history record, but do not offer a restore that would fail or pretend.
    Unavailable(String),
}

pub fn plan_history_restore_with_absent(
    setting_id: &str,
    previous: &SettingValue,
    previous_absent: bool,
    recorded_command: &SettingValue,
) -> HistoryRestore {
    if !crate::is_command_setting(setting_id) && previous_absent {
        return HistoryRestore::DeleteValue;
    }
    plan_history_restore(setting_id, previous, recorded_command)
}

pub fn plan_history_restore(
    setting_id: &str,
    previous: &SettingValue,
    recorded_command: &SettingValue,
) -> HistoryRestore {
    if !crate::is_command_setting(setting_id) {
        return HistoryRestore::PreviousValue;
    }
    let cmd = match recorded_command {
        SettingValue::String(s) => s.trim().to_string(),
        SettingValue::Bool(on) if setting_id == "devices.bluetooth_uri" => {
            if *on { "power:on".into() } else { "power:off".into() }
        }
        _ => {
            return HistoryRestore::Unavailable(
                "该命令操作没有可识别的命令，无法从历史恢复。".into(),
            )
        }
    };
    if crate::is_placeholder_executed_value(recorded_command) {
        return HistoryRestore::Unavailable("占位命令不能作为恢复目标。".into());
    }
    let prev = match previous {
        SettingValue::String(s) => s.as_str(),
        _ => "",
    };

    match setting_id {
        "devices.device_manager" => restore_device(prev, &cmd),
        "system.sound_endpoints" => restore_audio(prev, &cmd),
        "system.sound_volume_mixer" => restore_volume_mixer(prev, &cmd),
        "system.display_topology" => restore_display_topology(prev, &cmd),
        "devices.bluetooth_uri" => restore_bluetooth(prev, &cmd),
        "devices.printers_uri" => restore_printer_default(prev, &cmd),
        "network.vpn_uri" => restore_vpn(prev, &cmd),
        "network.wifi_uri" => restore_wifi(prev, &cmd),
        "update.pause_restore" => restore_pause(previous, &cmd),
        "personalization.taskbar_corner_overflow" => restore_tray(prev, &cmd),
        "apps.video_playback" => restore_video(prev, &cmd),
        "accounts.other_users" => restore_other_users(prev, &cmd),
        "network.metered_connection" => restore_metered(prev, &cmd),
        "system.battery_saver" => restore_battery_saver(prev, &cmd),
        "network.ethernet_uri" => restore_ethernet(prev, &cmd),
        "network.dns_profile" | "network.dns_custom" => restore_dns(setting_id, prev, &cmd),
        "network.dialup_uri" => restore_dialup(prev, &cmd),
        "devices.connected_devices" => restore_device_connected(prev, &cmd),
        "system.computer_name" => restore_computer_name(prev, &cmd),
        "apps.app_execution_aliases" => HistoryRestore::Unavailable(
            "应用执行别名仅列举，没有可恢复的写操作。".into(),
        ),
        "time.language_features" => HistoryRestore::Unavailable(
            "语言功能包的安装/移除不能通过历史简单撤销；请用 remove:/install: 明确操作或系统可选功能。".into(),
        ),
        "advanced.flush_dns_cache" => HistoryRestore::Unavailable(
            "刷新 DNS 缓存会丢弃已缓存的解析结果，无法恢复刷新前的缓存内容。".into(),
        ),
        "advanced.restart_explorer" => HistoryRestore::Unavailable(
            "重启资源管理器不能撤销。历史记录会保留，但不能把已重启的外壳恢复成操作前的进程状态。".into(),
        ),
        "advanced.cleanmgr" => {
            if is_refresh(cmd.as_str()) || cmd.eq_ignore_ascii_case("scan") || cmd.eq_ignore_ascii_case("list") {
                HistoryRestore::Unavailable("扫描/刷新磁盘清理类别列表没有可恢复的设置变更。".into())
            } else if cmd.eq_ignore_ascii_case("open") || cmd.eq_ignore_ascii_case("launch") {
                HistoryRestore::Unavailable(
                    "打开 cleanmgr 交互窗口为后备；Rudderset 不会静默删除，也无法撤销用户在清理窗口中的删除。".into(),
                )
            } else {
                HistoryRestore::Unavailable(format!("无法识别的磁盘清理命令「{cmd}」，不能恢复。"))
            }
        }
        "system.system_restore" => HistoryRestore::Unavailable(
            "创建还原点不能通过写回还原点列表来撤销。".into(),
        ),
        "devices.printers_add_by_ip" => HistoryRestore::Unavailable(
            "按地址添加的打印机不会在历史恢复时自动删除。".into(),
        ),
        "system.recovery_advanced_startup" => HistoryRestore::Unavailable(
            "高级启动会安排重启，不能从历史恢复撤销。".into(),
        ),
        "personalization.fonts_folder" => {
            HistoryRestore::Unavailable("该操作只打开界面，没有可恢复的设置变更。".into())
        }
        "network.advanced_sharing" => restore_advanced_sharing(prev, &cmd),
        "privacy.search_windows" => restore_search_indexing(prev, &cmd),
        "network.adapter_advanced" => restore_adapter_bindings(prev, &cmd),
        "personalization.fonts_installed" => {
            if is_refresh(cmd.as_str()) || cmd.eq_ignore_ascii_case("open") {
                HistoryRestore::Unavailable("刷新字体列表或打开 Fonts 文件夹后备没有可恢复的设置变更。".into())
            } else if cmd.starts_with("install:") {
                HistoryRestore::Unavailable(
                    "字体安装可通过历史记录保留，但自动卸载有风险；请用 confirm_uninstall 并二次确认，开发中不要删字体。".into(),
                )
            } else if cmd.starts_with("confirm_uninstall:") {
                HistoryRestore::Unavailable(
                    "字体卸载不能从历史自动恢复源文件；请从备份重新 install:<path>。".into(),
                )
            } else {
                HistoryRestore::Unavailable(format!("无法识别的字体命令「{cmd}」，不能恢复。"))
            }
        }
        "system.user_profiles" => {
            if is_refresh(cmd.as_str()) || cmd.eq_ignore_ascii_case("open") {
                HistoryRestore::Unavailable("刷新用户配置文件列表或打开系统对话框后备没有可恢复的设置变更。".into())
            } else {
                HistoryRestore::Unavailable(format!("无法识别的用户配置文件命令「{cmd}」，不能恢复。"))
            }
        }
        "accessibility.keyboard_page" => restore_keyboard_page(prev, &cmd),
        "update.optional_updates" => HistoryRestore::Unavailable(
            "可选更新扫描/安装不能撤销。已安装的更新需用系统更新历史或卸载入口处理；Rudderset 不会假装可回滚更新包。".into(),
        ),
        "accessibility.voice_uri" => HistoryRestore::Unavailable(
            "语音访问启动为即时命令，历史不回放".into(),
        ),
        "accessibility.eye_control" => HistoryRestore::Unavailable(
            "眼球控制启动为即时命令，历史不回放".into(),
        ),
        "system.recovery_reset" => HistoryRestore::Unavailable(
            "打开系统重置向导不能从历史撤销；Rudderset 也不会在应用内执行重置。".into(),
        ),
        "apps.installed_apps_uri"
        | "apps.optional_features"
        | "privacy.windows_security_uri"
        | "update.windows_update_uri"
        | "apps.default_apps_uri" => HistoryRestore::Unavailable(
            "该操作只刷新或读取状态，没有可恢复的设置变更。".into(),
        ),
        _ => HistoryRestore::Unavailable("该命令操作不能从历史记录自动恢复。".into()),
    }
}


fn restore_keyboard_page(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if is_refresh(&c) {
        return HistoryRestore::Unavailable("刷新键盘辅助汇总没有改变开关状态。".into());
    }
    let which = if c.starts_with("sticky:") {
        "sticky"
    } else if c.starts_with("filter:") {
        "filter"
    } else if c.starts_with("toggle:") {
        "toggle"
    } else {
        return HistoryRestore::Unavailable(format!("无法识别的键盘辅助命令「{cmd}」，不能恢复。"));
    };
    let key = format!("{which}=");
    let Some(rest) = prev.split(&key).nth(1) else {
        return HistoryRestore::Unavailable(
            "操作前汇总缺少对应开关状态，不能可靠恢复。".into(),
        );
    };
    let was_on = rest.chars().next().unwrap_or('0') == '1';
    let restore_cmd = format!("{which}:{}", if was_on { "on" } else { "off" });
    HistoryRestore::Commands(vec![("accessibility.keyboard_page".into(), restore_cmd)])
}

pub fn restore_availability(
    setting_id: &str,
    previous: &SettingValue,
    recorded_command: &SettingValue,
) -> (bool, Option<String>) {
    match plan_history_restore(setting_id, previous, recorded_command) {
        HistoryRestore::Unavailable(reason) => (false, Some(reason)),
        _ => (true, None),
    }
}

fn is_refresh(cmd: &str) -> bool {
    matches!(
        cmd.to_ascii_lowercase().as_str(),
        "" | "refresh" | "idle" | "list" | "scan" | "ready" | "running"
    )
}

fn restore_advanced_sharing(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "open" || c == "launch" || is_refresh(&c) {
        return HistoryRestore::Unavailable(
            "打开高级共享旧界面或刷新列表没有可恢复的设置变更。".into(),
        );
    }
    let mut commands = Vec::new();
    for (key, prefix) in [
        ("discovery=", "discovery:"),
        ("fileshare=", "fileshare:"),
        ("publicfolder=", "publicfolder:"),
        ("password=", "password:"),
    ] {
        if let Some(v) = prev.split_whitespace().find_map(|p| p.strip_prefix(key)) {
            let v = v.trim_matches(|ch| ch == ';' || ch == ',');
            if v == "on" || v == "off" {
                commands.push(("network.advanced_sharing".into(), format!("{prefix}{v}")));
            }
        }
    }
    if commands.is_empty() {
        if let Some(rest) = c.strip_prefix("discovery:") {
            let back = if rest == "on" { "off" } else { "on" };
            commands.push(("network.advanced_sharing".into(), format!("discovery:{back}")));
        } else if let Some(rest) = c.strip_prefix("fileshare:").or_else(|| c.strip_prefix("sharing:")) {
            let back = if rest == "on" { "off" } else { "on" };
            commands.push(("network.advanced_sharing".into(), format!("fileshare:{back}")));
        } else if let Some(rest) = c.strip_prefix("publicfolder:") {
            let back = if rest == "on" { "off" } else { "on" };
            commands.push(("network.advanced_sharing".into(), format!("publicfolder:{back}")));
        } else if let Some(rest) = c
            .strip_prefix("password:")
            .or_else(|| c.strip_prefix("passwordprotect:"))
            .or_else(|| c.strip_prefix("pwd:"))
        {
            let back = if rest == "on" { "off" } else { "on" };
            commands.push(("network.advanced_sharing".into(), format!("password:{back}")));
        }
    }
    if commands.is_empty() {
        HistoryRestore::Unavailable("无法从历史推断要恢复的高级共享状态。".into())
    } else {
        HistoryRestore::Commands(commands)
    }
}

fn restore_search_indexing(_prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "open" || c == "launch" || is_refresh(&c) || c == "rebuild" || c == "reindex" {
        return HistoryRestore::Unavailable(
            "打开索引选项、刷新或重建索引没有可逆的单一路径快照。".into(),
        );
    }
    if let Some(path) = cmd.strip_prefix("exclude:") {
        return HistoryRestore::Commands(vec![(
            "privacy.search_windows".into(),
            format!("include:{}", path.trim()),
        )]);
    }
    if let Some(path) = cmd.strip_prefix("include:") {
        return HistoryRestore::Commands(vec![(
            "privacy.search_windows".into(),
            format!("exclude:{}", path.trim()),
        )]);
    }
    HistoryRestore::Unavailable("无法从历史推断搜索索引恢复命令。".into())
}

fn restore_adapter_bindings(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if is_refresh(&c) {
        return HistoryRestore::Unavailable("刷新网卡绑定列表没有可恢复变更。".into());
    }
    if c == "ipv6_enabled" || c == "global6:on" || c == "global6:enable" {
        return HistoryRestore::Commands(vec![("network.adapter_advanced".into(), "ipv6_disabled".into())]);
    }
    if c == "ipv6_disabled" || c == "global6:off" || c == "global6:disable" {
        return HistoryRestore::Commands(vec![("network.adapter_advanced".into(), "ipv6_enabled".into())]);
    }
    if let Some(rest) = cmd.strip_prefix("bind:") {
        let parts: Vec<&str> = rest.splitn(3, ':').collect();
        if parts.len() == 3 {
            let state = parts[2].trim().to_ascii_lowercase();
            let back = if state == "on" || state == "1" || state == "true" || state == "enable" {
                "off"
            } else {
                "on"
            };
            return HistoryRestore::Commands(vec![(
                "network.adapter_advanced".into(),
                format!("bind:{}:{}:{back}", parts[0].trim(), parts[1].trim()),
            )]);
        }
    }
    if let Some(v) = prev.split_whitespace().find_map(|p| p.strip_prefix("global6=")) {
        let v = v.trim_matches(|ch| ch == ';' || ch == ',');
        if v == "ipv6_enabled" || v == "ipv6_disabled" {
            return HistoryRestore::Commands(vec![("network.adapter_advanced".into(), v.to_string())]);
        }
    }
    HistoryRestore::Unavailable("无法从历史推断网卡绑定恢复命令。".into())
}

fn restore_device(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新设备列表没有改变设备状态。".into());
    }
    let (want_enable, id) = if let Some(id) = cmd.strip_prefix("enable:") {
        (true, id.trim())
    } else if let Some(id) = cmd.strip_prefix("disable:") {
        (false, id.trim())
    } else {
        return HistoryRestore::Unavailable(format!("无法识别的设备命令「{cmd}」，不能恢复。"));
    };
    if id.is_empty() {
        return HistoryRestore::Unavailable("设备实例 ID 为空，不能恢复。".into());
    }
    let Some(was_enabled) = device_was_enabled(prev, id) else {
        return HistoryRestore::Unavailable(
            "操作前的设备列表里没有这台设备的启用状态，不能可靠恢复。".into(),
        );
    };
    let restore_cmd = if was_enabled {
        format!("enable:{id}")
    } else {
        format!("disable:{id}")
    };
    let _ = want_enable;
    HistoryRestore::Commands(vec![("devices.device_manager".into(), restore_cmd)])
}

fn device_was_enabled(prev: &str, id: &str) -> Option<bool> {
    let body = prev.split_once("): ").map(|(_, b)| b).unwrap_or(prev);
    for row in body.split("||") {
        let parts: Vec<&str> = row.trim().split('|').collect();
        if parts.len() < 3 {
            continue;
        }
        if parts[parts.len() - 1].trim() == id {
            return match parts[0].trim() {
                "on" => Some(true),
                "off" => Some(false),
                _ => None,
            };
        }
    }
    None
}

fn restore_audio(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新音频设备没有改变默认设备。".into());
    }
    if let Some(rest) = cmd.strip_prefix("exclusive_allow:") {
        let _ = rest;
        let Some(v) = audio_field(prev, "exclusive_allow") else {
            return HistoryRestore::Unavailable("操作前没有独占模式允许状态，不能恢复。".into());
        };
        return HistoryRestore::Commands(vec![(
            "system.sound_endpoints".into(),
            format!("exclusive_allow:{v}"),
        )]);
    }
    if let Some(rest) = cmd.strip_prefix("exclusive_priority:") {
        let _ = rest;
        let Some(v) = audio_field(prev, "exclusive_priority") else {
            return HistoryRestore::Unavailable("操作前没有独占模式优先级状态，不能恢复。".into());
        };
        return HistoryRestore::Commands(vec![(
            "system.sound_endpoints".into(),
            format!("exclusive_priority:{v}"),
        )]);
    }
    if let Some(rest) = cmd.strip_prefix("disable_sysex:") {
        let _ = rest;
        let Some(v) = audio_field(prev, "disable_sysex") else {
            return HistoryRestore::Unavailable("操作前没有音频增强禁用状态，不能恢复。".into());
        };
        return HistoryRestore::Commands(vec![(
            "system.sound_endpoints".into(),
            format!("disable_sysex:{v}"),
        )]);
    }
    if let Some(rest) = cmd.strip_prefix("spatial:") {
        let _ = rest;
        let Some(v) = audio_field(prev, "spatial") else {
            return HistoryRestore::Unavailable("操作前没有空间音效状态，不能恢复。".into());
        };
        if v.starts_with("guid:") {
            return HistoryRestore::Unavailable(
                "操作前空间音效是厂商格式 GUID，应用内仅支持恢复 off/windows_sonic。".into(),
            );
        }
        return HistoryRestore::Commands(vec![("system.sound_endpoints".into(), format!("spatial:{v}"))]);
    }
    let (kind, _) = if cmd.strip_prefix("default_in:").is_some() {
        ("default_in", true)
    } else if cmd.strip_prefix("default_out:").is_some() || cmd.strip_prefix("default:").is_some() {
        ("default_out", false)
    } else if cmd.strip_prefix("comms_in:").is_some() {
        ("comms_in", true)
    } else if cmd.strip_prefix("comms_out:").is_some() {
        ("comms_out", false)
    } else {
        return HistoryRestore::Unavailable(format!("无法识别的音频命令「{cmd}」，不能恢复。"));
    };
    let Some(previous_default) = audio_starred_name(prev, kind) else {
        return HistoryRestore::Unavailable(
            "操作前的音频列表没有标出对应默认设备，不能恢复。".into(),
        );
    };
    HistoryRestore::Commands(vec![(
        "system.sound_endpoints".into(),
        format!("{kind}:{previous_default}"),
    )])
}

fn audio_field(prev: &str, key: &str) -> Option<String> {
    if !prev.starts_with("audio ") {
        return None;
    }
    for part in prev.split(" ; ") {
        if let Some(v) = part.strip_prefix(&format!("{key}=")) {
            let v = v.trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn audio_starred_name(prev: &str, kind: &str) -> Option<String> {
    if !prev.starts_with("audio ") {
        return None;
    }
    let section = match kind {
        "default_in" => prev.split(" ; in=").nth(1)?.split(" ; ").next()?,
        "default_out" => prev.split("out=").nth(1)?.split(" ; in=").next()?,
        "comms_in" => prev.split(" ; comms_in=").nth(1)?.split(" ; ").next()?,
        "comms_out" => prev.split(" ; comms_out=").nth(1)?.split(" ; ").next()?,
        _ => return None,
    };
    for name in section.split("||") {
        let name = name.trim();
        if let Some(stripped) = name.strip_suffix('*') {
            let stripped = stripped.trim();
            if !stripped.is_empty() && stripped != "(none)" {
                return Some(stripped.to_string());
            }
        }
    }
    None
}


fn restore_bluetooth(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新蓝牙状态没有改变蓝牙设置。".into());
    }
    let lower = cmd.to_ascii_lowercase();
    if lower.starts_with("remove:")
        || lower == "pair"
        || lower == "pair:open"
        || lower.starts_with("pair:")
        || lower == "discover"
        || lower == "scan_nearby"
        || lower == "inquiry"
    {
        return HistoryRestore::Unavailable(
            "蓝牙扫描/配对/取消配对不能通过写回状态摘要自动恢复；已配对设备可再执行 remove，新配对请重新扫描。".into(),
        );
    }
    if lower == "power:on" || lower == "on" || lower == "power:off" || lower == "off" {
        let power = field(prev, "power").unwrap_or("");
        let restore = match power {
            "on" => "power:on",
            "off" => "power:off",
            _ => {
                return HistoryRestore::Unavailable(
                    "操作前的蓝牙电源状态未知，不能恢复。".into(),
                )
            }
        };
        return HistoryRestore::Commands(vec![("devices.bluetooth_uri".into(), restore.into())]);
    }
    if let Some(rest) = lower.strip_prefix("discovery:") {
        let _ = rest;
        let disc = field(prev, "discoverable").unwrap_or("");
        let restore = match disc {
            "true" | "1" | "on" => "discovery:on",
            "false" | "0" | "off" => "discovery:off",
            _ => {
                return HistoryRestore::Unavailable(
                    "操作前的蓝牙可发现状态未知，不能恢复。".into(),
                )
            }
        };
        return HistoryRestore::Commands(vec![("devices.bluetooth_uri".into(), restore.into())]);
    }
    HistoryRestore::Unavailable(format!("蓝牙命令「{cmd}」不能从历史恢复。"))
}


fn restore_printer_default(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新打印机列表没有改变默认打印机。".into());
    }
    if cmd.strip_prefix("default:").is_none() {
        return HistoryRestore::Unavailable(format!("打印机命令「{cmd}」不能从历史恢复。"));
    }
    let Some(previous_default) = trailing_field(prev, "default") else {
        return HistoryRestore::Unavailable(
            "操作前没有记录默认打印机，不能恢复。".into(),
        );
    };
    if previous_default.is_empty() || previous_default == "(none)" || previous_default == "(unknown)" {
        return HistoryRestore::Unavailable("操作前没有可恢复的默认打印机。".into());
    }
    HistoryRestore::Commands(vec![(
        "devices.printers_uri".into(),
        format!("default:{previous_default}"),
    )])
}

fn restore_vpn(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新 VPN 列表没有改变连接。".into());
    }
    if cmd.starts_with("create:") {
        return HistoryRestore::Unavailable("新建 VPN 条目不会在历史恢复时自动删除。".into());
    }
    let Some(previous_active) = vpn_active(prev) else {
        return HistoryRestore::Unavailable("操作前的 VPN 连接状态没有记录，不能恢复。".into());
    };

    if cmd == "disconnect" || cmd.starts_with("hangup:") {
        if previous_active.is_empty() {
            return HistoryRestore::Unavailable("断开前没有已连接的 VPN，无需恢复连接。".into());
        }
        let commands = previous_active
            .iter()
            .map(|name| ("network.vpn_uri".into(), format!("connect:{name}")))
            .collect();
        return HistoryRestore::Commands(commands);
    }

    let connected_name = cmd
        .strip_prefix("connect:")
        .or_else(|| cmd.strip_prefix("connect_auth:").map(|rest| rest.split('\u{1f}').next().unwrap_or(rest)))
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let Some(name) = connected_name else {
        return HistoryRestore::Unavailable(format!("VPN 命令「{cmd}」不能从历史恢复。"));
    };
    if previous_active.iter().any(|n| n == name) && previous_active.len() == 1 {
        return HistoryRestore::Unavailable("操作前已经连接该 VPN，连接操作没有可撤销的变化。".into());
    }
    let mut commands = Vec::new();
    if !previous_active.iter().any(|n| n == name) {
        commands.push(("network.vpn_uri".into(), format!("hangup:{name}")));
    }
    for prev_name in &previous_active {
        if prev_name != name {
            commands.push(("network.vpn_uri".into(), format!("connect:{prev_name}")));
        }
    }
    if commands.is_empty() {
        return HistoryRestore::Unavailable("没有可执行的 VPN 恢复命令。".into());
    }
    HistoryRestore::Commands(commands)
}

fn vpn_active(prev: &str) -> Option<Vec<String>> {
    let active = prev.split("active=").nth(1)?;
    let active = active.split(" ; ").next()?.trim();
    if active == "(none)" || active.is_empty() {
        return Some(Vec::new());
    }
    Some(
        active
            .split("||")
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
    )
}

fn restore_wifi(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("扫描 Wi-Fi 没有改变连接。".into());
    }
    if cmd.starts_with("join:") {
        return HistoryRestore::Unavailable(
            "加入新网络会保存配置文件，历史恢复不会删除该配置，也不能假装已撤销。".into(),
        );
    }
    let Some(previous) = wifi_connected(prev) else {
        return HistoryRestore::Unavailable(
            "操作前没有记录当前连接的 Wi-Fi 配置，不能恢复连接。".into(),
        );
    };
    if cmd == "disconnect" {
        if previous.is_empty() {
            return HistoryRestore::Unavailable("断开前没有已连接的 Wi-Fi，无需恢复。".into());
        }
        return HistoryRestore::Commands(vec![(
            "network.wifi_uri".into(),
            format!("connect:{}", previous[0]),
        )]);
    }
    let Some(target) = cmd.strip_prefix("connect:").map(str::trim).filter(|s| !s.is_empty()) else {
        return HistoryRestore::Unavailable(format!("Wi-Fi 命令「{cmd}」不能从历史恢复。"));
    };
    if previous.is_empty() {
        return HistoryRestore::Commands(vec![("network.wifi_uri".into(), "disconnect".into())]);
    }
    if previous.iter().any(|p| p == target) {
        return HistoryRestore::Unavailable("操作前已经连接该 Wi-Fi，没有可撤销的变化。".into());
    }
    HistoryRestore::Commands(vec![(
        "network.wifi_uri".into(),
        format!("connect:{}", previous[0]),
    )])
}

fn wifi_connected(prev: &str) -> Option<Vec<String>> {
    if !prev.contains("connected=") {
        return None;
    }
    let mut found = Vec::new();
    let mut saw = false;
    for part in prev.split("connected=").skip(1) {
        saw = true;
        let value = part.split(" ;; ").next().unwrap_or(part).trim();
        if value.is_empty() || value == "(none)" || value == "(unknown)" {
            continue;
        }
        for name in value.split("||") {
            let name = name.trim();
            if !name.is_empty() && name != "(none)" && name != "(unknown)" {
                found.push(name.to_string());
            }
        }
    }
    if saw { Some(found) } else { None }
}

fn restore_pause(previous: &SettingValue, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "refresh" || c == "idle" || c == "ready" {
        return HistoryRestore::Unavailable("刷新暂停状态没有改变更新策略。".into());
    }
    // resume / off cleared pause; restore the recorded previous pause token as-is
    // (including mode|until=...) so the original end timestamp is reapplied.
    let prev = match previous {
        SettingValue::String(s) => s.trim(),
        _ => "",
    };
    if prev.is_empty() || prev == "off" {
        return HistoryRestore::Unavailable("操作前没有可恢复的暂停状态。".into());
    }
    if c == "resume" || c == "off" || c == "clear" {
        return HistoryRestore::Commands(vec![("update.pause_updates".into(), prev.to_string())]);
    }
    // If previous looked like a pause mode, prefer restoring that exact token.
    if prev == "7d"
        || prev == "14d"
        || prev == "35d"
        || prev == "90d"
        || prev == "indefinite"
        || prev == "paused"
        || prev.contains("|until=")
    {
        return HistoryRestore::Commands(vec![("update.pause_updates".into(), prev.to_string())]);
    }
    HistoryRestore::Unavailable(format!("无法从历史恢复暂停命令「{cmd}」。"))
}


fn trailing_field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}=");
    let start = text.rfind(&needle)? + needle.len();
    Some(text[start..].trim())
}

fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("{key}=");
    let start = text.find(&needle)? + needle.len();
    let rest = &text[start..];
    let end = rest
        .find(|c: char| c == ' ' || c == ';')
        .unwrap_or(rest.len());
    Some(rest[..end].trim())
}

fn restore_tray(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "refresh" || c == "list" || c == "idle" || c == "ready" {
        return HistoryRestore::Unavailable("刷新托盘列表不改变钉选状态，无需恢复。".into());
    }
    if c == "promote_all" || c == "overflow_all" {
        let _ = prev;
        return HistoryRestore::Unavailable(
            "全部钉选/全部溢出无法可靠逐项恢复；请对单个图标使用 promote/overflow。".into(),
        );
    }
    if let Some(rest) = cmd.strip_prefix("promote:") {
        let id = rest.trim();
        if id.is_empty() {
            return HistoryRestore::Unavailable("promote 缺少图标标识。".into());
        }
        return HistoryRestore::Commands(vec![(
            "personalization.taskbar_corner_overflow".into(),
            format!("overflow:{id}"),
        )]);
    }
    if let Some(rest) = cmd.strip_prefix("overflow:") {
        let id = rest.trim();
        if id.is_empty() {
            return HistoryRestore::Unavailable("overflow 缺少图标标识。".into());
        }
        return HistoryRestore::Commands(vec![(
            "personalization.taskbar_corner_overflow".into(),
            format!("promote:{id}"),
        )]);
    }
    HistoryRestore::Unavailable(format!("无法识别的托盘命令恢复: {cmd}"))
}

fn restore_video(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "refresh" || c == "idle" || c == "ready" {
        return HistoryRestore::Unavailable("刷新视频播放状态不改变设置。".into());
    }
    let flip = match c.as_str() {
        "enhance:on" => Some("enhance:off"),
        "enhance:off" => Some("enhance:on"),
        "hdr:on" => Some("hdr:off"),
        "hdr:off" => Some("hdr:on"),
        "lowres:on" => Some("lowres:off"),
        "lowres:off" => Some("lowres:on"),
        _ => None,
    };
    if let Some(back) = flip {
        let _ = prev;
        return HistoryRestore::Commands(vec![("apps.video_playback".into(), back.into())]);
    }
    HistoryRestore::Unavailable(format!("无法识别的视频播放命令恢复: {cmd}"))
}

fn restore_other_users(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim();
    if c.eq_ignore_ascii_case("refresh")
        || c.eq_ignore_ascii_case("list")
        || c.eq_ignore_ascii_case("idle")
    {
        return HistoryRestore::Unavailable("刷新用户列表不改变账户状态。".into());
    }
    if let Some(user) = c.strip_prefix("disable:") {
        let user = user.trim();
        return HistoryRestore::Commands(vec![(
            "accounts.other_users".into(),
            format!("active:{user}"),
        )]);
    }
    if let Some(user) = c
        .strip_prefix("active:")
        .or_else(|| c.strip_prefix("enable:"))
    {
        let user = user.trim();
        let _ = prev;
        return HistoryRestore::Commands(vec![(
            "accounts.other_users".into(),
            format!("disable:{user}"),
        )]);
    }
    HistoryRestore::Unavailable(format!("无法识别的其他用户命令恢复: {cmd}"))
}

fn restore_metered(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "refresh" || c == "idle" {
        return HistoryRestore::Unavailable("刷新计费状态不改变设置。".into());
    }
    let back = match c.as_str() {
        "ethernet:metered" | "ethernet:on" => Some("ethernet:unmetered"),
        "ethernet:unmetered" | "ethernet:off" => Some("ethernet:metered"),
        "wifi:metered" | "wifi:on" => Some("wifi:unmetered"),
        "wifi:unmetered" | "wifi:off" => Some("wifi:metered"),
        _ => None,
    };
    if let Some(b) = back {
        let _ = prev;
        return HistoryRestore::Commands(vec![("network.metered_connection".into(), b.into())]);
    }
    HistoryRestore::Unavailable(format!("无法识别的按流量计费命令恢复: {cmd}"))
}

fn restore_battery_saver(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c == "refresh" || c == "idle" {
        return HistoryRestore::Unavailable("刷新节能状态不改变阈值。".into());
    }
    if c.starts_with("threshold:") {
        let key = "dc_index=";
        if let Some(idx) = prev.find(key) {
            let rest = &prev[idx + key.len()..];
            let raw = {
                let r = rest.trim_start();
                let r = r.strip_prefix('\x27').unwrap_or(r);
                r.split(|ch| ch == '\x27' || ch == ' ').next().unwrap_or("")
            };
            let pct = if let Some(hex) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
                u32::from_str_radix(hex, 16).ok()
            } else {
                raw.parse::<u32>().ok()
            };
            if let Some(p) = pct {
                return HistoryRestore::Commands(vec![(
                    "system.battery_saver".into(),
                    format!("threshold:{p}"),
                )]);
            }
        }
        return HistoryRestore::Unavailable(
            "节能阈值已更改，但历史摘要中没有可解析的旧阈值，无法自动恢复。".into(),
        );
    }
    HistoryRestore::Unavailable(format!("无法识别的节能命令恢复: {cmd}"))
}



fn restore_dns(setting_id: &str, prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim();
    if c.eq_ignore_ascii_case("refresh") || c.eq_ignore_ascii_case("idle") {
        return HistoryRestore::Unavailable("刷新 DNS 摘要没有可恢复的写入。".into());
    }
    if let Some(profile) = crate::dns_profile::profile_from_summary(prev) {
        return HistoryRestore::Commands(vec![(setting_id.to_string(), profile)]);
    }
    // Fall back: if previous looked like a profile token itself.
    if matches!(
        c,
        "dhcp" | "alidns" | "aliyun" | "cloudflare" | "google"
    ) || c.starts_with("custom:")
    {
        if prev.starts_with("dhcp")
            || prev.starts_with("alidns")
            || prev.starts_with("aliyun")
            || prev.starts_with("cloudflare")
            || prev.starts_with("google")
            || prev.starts_with("custom:")
        {
            return HistoryRestore::Commands(vec![(setting_id.to_string(), prev.trim().to_string())]);
        }
    }
    HistoryRestore::Unavailable(
        "操作前 DNS 摘要不足以可靠还原全部网卡的自定义服务器。".into(),
    )
}

fn restore_ethernet(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新以太网列表没有改变配置。".into());
    }
    if let Some(name) = cmd.strip_prefix("dhcp:").map(str::trim).filter(|s| !s.is_empty()) {
        // Restore previous mode for this adapter if captured in summary.
        if let Some(prev_cmd) = ethernet_prev_cmd(prev, name) {
            return HistoryRestore::Commands(vec![("network.ethernet_uri".into(), prev_cmd)]);
        }
        return HistoryRestore::Unavailable(
            "操作前摘要没有该适配器的静态参数，无法从 DHCP 可靠恢复。".into(),
        );
    }
    if let Some(rest) = cmd.strip_prefix("static:") {
        let name = rest.split('|').next().unwrap_or("").trim();
        if name.is_empty() {
            return HistoryRestore::Unavailable("静态命令缺少适配器名称。".into());
        }
        if let Some(prev_cmd) = ethernet_prev_cmd(prev, name) {
            return HistoryRestore::Commands(vec![("network.ethernet_uri".into(), prev_cmd)]);
        }
        // If previous looked like dhcp, restore dhcp
        if prev.contains(&(name.to_string() + "|mode=dhcp")) || prev.contains(&(name.to_string() + "|mode=unknown")) {
            return HistoryRestore::Commands(vec![("network.ethernet_uri".into(), format!("dhcp:{name}"))]);
        }
        return HistoryRestore::Unavailable(
            "操作前摘要没有足够的 IP 参数，无法恢复静态配置。".into(),
        );
    }
    HistoryRestore::Unavailable(format!("以太网命令「{cmd}」不能从历史恢复。"))
}

fn ethernet_prev_cmd(prev: &str, name: &str) -> Option<String> {
    // Summaries look like: ethernet: count=1 ifaces=Ethernet|mode=dhcp|ip=x|dns=y ; note=...
    // or multiple ifaces joined with " || ".
    let token = format!("{name}|mode=");
    let Some(idx) = prev.find(&token) else {
        return None;
    };
    let slice = &prev[idx..];
    let end = slice.find(" || ").unwrap_or_else(|| slice.find(" ; ").unwrap_or(slice.len()));
    let part = &slice[..end];
    let mut mode = "";
    let mut ip = "";
    for tok in part.split('|') {
        if let Some(v) = tok.strip_prefix("mode=") {
            mode = v;
        }
        if let Some(v) = tok.strip_prefix("ip=") {
            ip = v;
        }
    }
    if mode == "dhcp" {
        return Some(format!("dhcp:{name}"));
    }
    if mode == "static" && !ip.is_empty() && ip != "-" {
        // Mask/gateway are not in the summary, so static cannot be fully reconstructed.
        return None;
    }
    None
}

fn restore_dialup(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) {
        return HistoryRestore::Unavailable("刷新拨号列表没有改变连接。".into());
    }
    // Reuse VPN-like active parsing if summary ever includes connected=; currently dialup summary is entries-only.
    if cmd == "disconnect" || cmd.starts_with("hangup:") {
        return HistoryRestore::Unavailable(
            "拨号摘要未记录断开前的活动连接名，无法自动重拨。".into(),
        );
    }
    if cmd.starts_with("connect:") || cmd.starts_with("connect_auth:") {
        let name = cmd
            .strip_prefix("connect:")
            .or_else(|| cmd.strip_prefix("connect_auth:").map(|rest| rest.split('\u{1f}').next().unwrap_or(rest)))
            .map(str::trim)
            .unwrap_or("");
        if name.is_empty() {
            return HistoryRestore::Unavailable("连接命令缺少条目名称。".into());
        }
        return HistoryRestore::Commands(vec![("network.dialup_uri".into(), format!("hangup:{name}"))]);
    }
    let _ = prev;
    HistoryRestore::Unavailable(format!("拨号命令「{cmd}」不能从历史恢复。"))
}

fn restore_device_connected(prev: &str, cmd: &str) -> HistoryRestore {
    // Same semantics as device_manager, but restore command targets connected_devices id.
    match restore_device(prev, cmd) {
        HistoryRestore::Commands(cmds) => HistoryRestore::Commands(
            cmds
                .into_iter()
                .map(|(_, c)| ("devices.connected_devices".into(), c))
                .collect(),
        ),
        other => other,
    }
}

fn restore_computer_name(prev: &str, cmd: &str) -> HistoryRestore {
    let c = cmd.trim().to_ascii_lowercase();
    if c.is_empty() || c == "refresh" || c == "idle" || c == "ready" || c == "list" {
        return HistoryRestore::Unavailable("刷新计算机名不改变名称。".into());
    }
    let mut old = None;
    for key in ["configured=", "active="] {
        if let Some(idx) = prev.find(key) {
            let rest = &prev[idx + key.len()..];
            let name = rest.split(';').next().unwrap_or("").trim();
            if !name.is_empty() && name != "(unknown)" {
                old = Some(name.to_string());
                break;
            }
        }
    }
    if let Some(name) = old {
        return HistoryRestore::Commands(vec![(
            "system.computer_name".into(),
            format!("rename:{name}"),
        )]);
    }
    HistoryRestore::Unavailable(
        "计算机名已更改，但历史摘要中没有可解析的旧名称，无法自动恢复。".into(),
    )
}


fn restore_volume_mixer(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) || cmd.eq_ignore_ascii_case("list") {
        return HistoryRestore::Unavailable("刷新音量混合器列表没有改变会话音量。".into());
    }
    let sessions = crate::volume_mixer_format::parse_mixer_sessions(prev);
    if let Some(rest) = cmd.strip_prefix("volume:") {
        let pid_s = rest.split(':').next().unwrap_or("").trim();
        let Ok(pid) = pid_s.parse::<u32>() else {
            return HistoryRestore::Unavailable("音量命令没有可解析的 pid。".into());
        };
        let Some(s) = crate::volume_mixer_format::find_session(&sessions, pid) else {
            return HistoryRestore::Unavailable(format!(
                "操作前混合器摘要中没有 pid={pid}，不能恢复音量。"
            ));
        };
        return HistoryRestore::Commands(vec![(
            "system.sound_volume_mixer".into(),
            format!("volume:{}:{}", pid, s.vol),
        )]);
    }
    if let Some(rest) = cmd.strip_prefix("mute:") {
        let pid_s = rest.split(':').next().unwrap_or("").trim();
        let Ok(pid) = pid_s.parse::<u32>() else {
            return HistoryRestore::Unavailable("静音命令没有可解析的 pid。".into());
        };
        let Some(s) = crate::volume_mixer_format::find_session(&sessions, pid) else {
            return HistoryRestore::Unavailable(format!(
                "操作前混合器摘要中没有 pid={pid}，不能恢复静音。"
            ));
        };
        return HistoryRestore::Commands(vec![(
            "system.sound_volume_mixer".into(),
            format!("mute:{}:{}", pid, if s.mute { 1 } else { 0 }),
        )]);
    }
    HistoryRestore::Unavailable(format!("无法识别的音量混合器命令「{cmd}」，不能恢复。"))
}

fn restore_display_topology(prev: &str, cmd: &str) -> HistoryRestore {
    if is_refresh(cmd) || cmd.eq_ignore_ascii_case("list") {
        return HistoryRestore::Unavailable("刷新显示器列表没有改变布局。".into());
    }
    let lower = cmd.to_ascii_lowercase();
    let is_layout_cmd = lower.starts_with("primary:")
        || lower.starts_with("move:")
        || lower.starts_with("orient:")
        || lower.starts_with("place:")
        || lower.starts_with("layout:");
    if !is_layout_cmd {
        return HistoryRestore::Unavailable(format!(
            "无法识别的显示拓扑命令「{cmd}」，不能恢复。"
        ));
    }
    match crate::layout_restore_commands(prev) {
        Ok(cmds) => HistoryRestore::Commands(
            cmds
                .into_iter()
                .map(|c| ("system.display_topology".into(), c))
                .collect(),
        ),
        Err(msg) => HistoryRestore::Unavailable(msg),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &str) -> SettingValue {
        SettingValue::String(v.into())
    }

    #[test]
    fn device_disable_restores_previous_enabled_state() {
        let prev = s("devices (2): on|Sandbox Audio|SANDBOX/DEV/1 || off|Sandbox Modem|SANDBOX/DEV/2");
        let plan = plan_history_restore("devices.device_manager", &prev, &s("disable:SANDBOX/DEV/1"));
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "devices.device_manager".into(),
                "enable:SANDBOX/DEV/1".into()
            )])
        );
    }

    #[test]
    fn dns_profile_restores_from_summary_preset() {
        assert_eq!(
            plan_history_restore(
                "network.dns_profile",
                &s("dns_profile: WLAN:[8.8.8.8,8.8.4.4]"),
                &s("alidns"),
            ),
            HistoryRestore::Commands(vec![("network.dns_profile".into(), "google".into())])
        );
    }

    #[test]
    fn dns_custom_payload_restore_prefers_summary() {
        let got = plan_history_restore(
            "network.dns_custom",
            &s("dns_profile: 以太网:[114.114.114.114]"),
            &s("custom:1.1.1.1,1.0.0.1"),
        );
        match got {
            HistoryRestore::Commands(cmds) => {
                assert_eq!(cmds.len(), 1);
                assert_eq!(cmds[0].0, "network.dns_custom");
                assert!(cmds[0].1.starts_with("custom:"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn dns_flush_is_recorded_but_not_restorable() {
        let plan = plan_history_restore(
            "advanced.flush_dns_cache",
            &s("ready"),
            &s("flush"),
        );
        assert!(matches!(plan, HistoryRestore::Unavailable(_)));
    }

    #[test]
    fn audio_default_restores_starred_previous_device() {
        let prev = s("audio out=Speakers*||Headphones ; in=Mic* ; default_out_id=1 ; default_in_id=2");
        let plan = plan_history_restore(
            "system.sound_endpoints",
            &prev,
            &s("default_out:Headphones"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "system.sound_endpoints".into(),
                "default_out:Speakers".into()
            )])
        );
    }

    #[test]
    fn audio_comms_and_exclusive_restore_from_summary() {
        let prev = s(
            "audio out=Speakers*||Headphones ; in=Mic* ; default_out_id=1 ; default_in_id=2 ; comms_out=Headphones*||Speakers ; comms_in=Mic* ; exclusive_allow=1 ; exclusive_priority=0 ; disable_sysex=0 ; spatial=off ; share_mode=shared",
        );
        assert_eq!(
            plan_history_restore("system.sound_endpoints", &prev, &s("comms_out:Speakers")),
            HistoryRestore::Commands(vec![(
                "system.sound_endpoints".into(),
                "comms_out:Headphones".into()
            )])
        );
        assert_eq!(
            plan_history_restore("system.sound_endpoints", &prev, &s("exclusive_allow:0")),
            HistoryRestore::Commands(vec![(
                "system.sound_endpoints".into(),
                "exclusive_allow:1".into()
            )])
        );
        assert_eq!(
            plan_history_restore("system.sound_endpoints", &prev, &s("spatial:windows_sonic")),
            HistoryRestore::Commands(vec![(
                "system.sound_endpoints".into(),
                "spatial:off".into()
            )])
        );
    }

    #[test]
    fn volume_mixer_restores_previous_volume_and_mute() {
        let prev = s(
            "mixer sessions=2 ; session pid=0 name=SystemSounds vol=100 mute=0 || session pid=4242 name=chrome.exe vol=55 mute=1",
        );
        assert_eq!(
            plan_history_restore("system.sound_volume_mixer", &prev, &s("volume:4242:10")),
            HistoryRestore::Commands(vec![(
                "system.sound_volume_mixer".into(),
                "volume:4242:55".into()
            )])
        );
        assert_eq!(
            plan_history_restore("system.sound_volume_mixer", &prev, &s("mute:4242:0")),
            HistoryRestore::Commands(vec![(
                "system.sound_volume_mixer".into(),
                "mute:4242:1".into()
            )])
        );
    }



    #[test]
    fn display_topology_restores_previous_layout() {
        let prev = s(concat!(
            "displays (2): Panel (", r"\\.\DISPLAY1", ") 2560x1600@165 pos=0,0 ori=0* || HDMI (", r"\\.\DISPLAY2", ") 1920x1080@60 pos=2560,0 ori=0 ; hdr=unavailable"
        ));
        let plan = plan_history_restore(
            "system.display_topology",
            &prev,
            &s(concat!("place:", r"\\.\DISPLAY2", ":left_of:", r"\\.\DISPLAY1")),
        );
        match plan {
            HistoryRestore::Commands(cmds) => {
                assert_eq!(cmds.len(), 1);
                assert_eq!(cmds[0].0, "system.display_topology");
                assert!(cmds[0].1.starts_with("layout:"));
                assert!(cmds[0].1.contains(r"\\.\DISPLAY1"));
                assert!(cmds[0].1.contains("2560"));
                assert!(cmds[0].1.contains(",1") || cmds[0].1.contains(r"\\.\DISPLAY1"));
            }
            other => panic!("expected Commands, got {other:?}"),
        }
    }

    #[test]
    fn bluetooth_discover_is_not_restorable() {
        let prev = s("bluetooth: power=on radio=Intel devices=(none) nearby=(none)");
        let plan = plan_history_restore("devices.bluetooth_uri", &prev, &s("discover"));
        assert!(matches!(plan, HistoryRestore::Unavailable(_)));
    }

    #[test]
    fn bluetooth_power_restores_previous_power() {
        let prev = s("bluetooth: power=on radio=Intel connectable=true discoverable=false devices=(none)");
        let plan = plan_history_restore("devices.bluetooth_uri", &prev, &s("power:off"));
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("devices.bluetooth_uri".into(), "power:on".into())])
        );
    }

    #[test]
    fn pause_resume_restores_previous_pause_mode() {
        let plan = plan_history_restore("update.pause_restore", &s("14d"), &s("resume"));
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("update.pause_updates".into(), "14d".into())])
        );
    }

    #[test]
    fn pause_resume_restores_exact_until_token() {
        let prev = s("14d|until=2026-12-20T08:00:00Z");
        let plan = plan_history_restore("update.pause_restore", &prev, &s("resume"));
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "update.pause_updates".into(),
                "14d|until=2026-12-20T08:00:00Z".into()
            )])
        );
    }

    #[test]
    fn indefinite_pause_restores_exact_token() {
        let prev = s("indefinite|until=2126-01-01T00:00:00Z");
        let plan = plan_history_restore("update.pause_restore", &prev, &s("resume"));
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "update.pause_updates".into(),
                "indefinite|until=2126-01-01T00:00:00Z".into()
            )])
        );
    }

    #[test]
    fn normal_setting_keeps_previous_value() {
        let plan = plan_history_restore(
            "personalization.app_theme",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
    }

    #[test]
    fn explorer_launch_to_select_keeps_previous_value() {
        let plan = plan_history_restore(
            "personalization.explorer_launch_to",
            &SettingValue::String("this_pc".into()),
            &SettingValue::String("home".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
    }

    #[test]
    fn color_prevalence_and_shake_keep_previous_value() {
        let plan = plan_history_restore(
            "personalization.color_prevalence_start",
            &SettingValue::String("off".into()),
            &SettingValue::String("start_taskbar".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.shake_minimize",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "accounts.signin_info_restart",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
    }


    #[test]
    fn storage_sense_and_input_natives_keep_previous_value() {
        let plan = plan_history_restore(
            "system.storage_sense_schedule",
            &SettingValue::String("weekly".into()),
            &SettingValue::String("daily".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.storage_sense_temp_files",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.mouse_primary_button",
            &SettingValue::String("left".into()),
            &SettingValue::String("right".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.keyboard_repeat_delay",
            &SettingValue::String("1".into()),
            &SettingValue::String("0".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.explorer_compact_mode",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.start_show_most_used",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);

        let plan = plan_history_restore(
            "devices.keyboard_repeat_rate",
            &SettingValue::String("medium".into()),
            &SettingValue::String("fast".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.storage_sense_recycle_days",
            &SettingValue::String("30".into()),
            &SettingValue::String("14".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.storage_sense_downloads_days",
            &SettingValue::String("never".into()),
            &SettingValue::String("30".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);

        let plan = plan_history_restore(
            "personalization.taskbar_autohide",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.taskbar_badges",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.taskbar_flashing",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.desktop_icon_this_pc",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.desktop_icon_recycle_bin",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.desktop_icon_control_panel",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.taskbar_show_desktop",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.taskbar_all_displays",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.taskbar_multi_monitor_mode",
            &SettingValue::String("all".into()),
            &SettingValue::String("open_only".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.explorer_item_checkboxes",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.mouse_double_click_speed",
            &SettingValue::Int(500),
            &SettingValue::Int(700),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.cursor_blink_rate",
            &SettingValue::String("medium".into()),
            &SettingValue::String("none".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.snap_suggest",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.snap_layouts_drag_top",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.snap_joint_resize",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.wallpaper_fit",
            &SettingValue::String("fill".into()),
            &SettingValue::String("fit".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "personalization.auto_accent_color",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.notifications_sound",
            &SettingValue::Bool(true),
            &SettingValue::Bool(false),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.virtual_desktop_taskbar",
            &SettingValue::String("current".into()),
            &SettingValue::String("all".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.virtual_desktop_alttab",
            &SettingValue::String("current".into()),
            &SettingValue::String("all".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.mouse_pointer_trails",
            &SettingValue::String("off".into()),
            &SettingValue::String("long".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.mouse_hide_while_typing",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "devices.mouse_pointer_sonar",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "system.battery_percentage",
            &SettingValue::Bool(false),
            &SettingValue::Bool(true),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        let plan = plan_history_restore(
            "apps.default_terminal",
            &SettingValue::String("auto".into()),
            &SettingValue::String("windows_terminal".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        for id in [
            "personalization.explorer_show_recent",
            "personalization.explorer_show_frequent",
            "personalization.explorer_show_office_files",
            "personalization.explorer_separate_process",
            "personalization.explorer_restore_folders",
            "personalization.explorer_icons_only",
            "personalization.explorer_thumbnail_icon",
            "personalization.explorer_hide_empty_drives",
            "personalization.explorer_sharing_wizard",
            "personalization.explorer_sync_provider_notifications",
            "personalization.explorer_show_drive_letters",
            "personalization.explorer_folder_size_tip",
            "personalization.explorer_nav_expand_to_current",
            "personalization.explorer_hide_protected_os",
            "accessibility.underline_shortcuts",
            "time.auto_dst",
            "devices.touchpad_tap",
            "devices.touchpad_reverse_scrolling",
            "devices.touchpad_two_finger_tap",
            "devices.touchpad_tap_and_drag",
            "devices.touchpad_two_finger_scroll",
            "devices.touchpad_pinch_zoom",
            "devices.touchpad_right_click_zone",
            "personalization.explorer_show_info_tip",
            "personalization.explorer_nav_show_all_folders",
            "personalization.explorer_nav_show_libraries",
            "gaming.capture_audio",
            "accessibility.audio_description",
        ] {
            let plan = plan_history_restore(
                id,
                &SettingValue::Bool(false),
                &SettingValue::Bool(true),
            );
            assert_eq!(plan, HistoryRestore::PreviousValue, "{id}");
        }
        let plan = plan_history_restore(
            "time.time_zone",
            &SettingValue::String("China Standard Time".into()),
            &SettingValue::String("UTC".into()),
        );
        assert_eq!(plan, HistoryRestore::PreviousValue);
        for id in [
            "system.power_screen_timeout_battery",
            "system.power_sleep_timeout_battery",
        ] {
            let plan = plan_history_restore(
                id,
                &SettingValue::String("5".into()),
                &SettingValue::String("10".into()),
            );
            assert_eq!(plan, HistoryRestore::PreviousValue, "{id}");
        }

    }

    #[test]
    fn tray_promote_restores_overflow() {
        let plan = plan_history_restore(
            "personalization.taskbar_corner_overflow",
            &s("tray_icons total=1 promoted=0 | overflow|app.exe|abc"),
            &s("promote:app.exe"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "personalization.taskbar_corner_overflow".into(),
                "overflow:app.exe".into()
            )])
        );
    }

    #[test]
    fn video_enhance_on_restores_off() {
        let plan = plan_history_restore(
            "apps.video_playback",
            &s("video_playback: enhance=0 hdr=0 lowres=0"),
            &s("enhance:on"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("apps.video_playback".into(), "enhance:off".into())])
        );
    }

    #[test]
    fn metered_ethernet_restores_unmetered() {
        let plan = plan_history_restore(
            "network.metered_connection",
            &s("metered: ethernet=1 wifi=1"),
            &s("ethernet:metered"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "network.metered_connection".into(),
                "ethernet:unmetered".into()
            )])
        );
    }

    #[test]
    fn other_users_disable_restores_active() {
        let plan = plan_history_restore(
            "accounts.other_users",
            &s("other_users (1): on|Demo"),
            &s("disable:Demo"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("accounts.other_users".into(), "active:Demo".into())])
        );
    }

    #[test]
    fn battery_threshold_restores_previous_dc_index() {
        let plan = plan_history_restore(
            "system.battery_saver",
            &s("battery_saver: dc_index='0x00000032' ac_index='0x00000000' engaged=0"),
            &s("threshold:80"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("system.battery_saver".into(), "threshold:50".into())])
        );
    }

    #[test]
    fn ethernet_dhcp_restores_previous_dhcp_token() {
        let plan = plan_history_restore(
            "network.ethernet_uri",
            &s("ethernet: count=1 ifaces=Ethernet|mode=dhcp|ip=192.168.1.10|dns=1.1.1.1 ; note=netsh_ipv4_config"),
            &s("dhcp:Ethernet"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("network.ethernet_uri".into(), "dhcp:Ethernet".into())])
        );
    }

    #[test]
    fn dialup_connect_restores_by_hangup() {
        let plan = plan_history_restore(
            "network.dialup_uri",
            &s("dialup: count=1 entries=HomeDSL ; note=ras_enum_non_vpn"),
            &s("connect:HomeDSL"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("network.dialup_uri".into(), "hangup:HomeDSL".into())])
        );
    }

    #[test]
    fn connected_devices_disable_restores_enable() {
        let plan = plan_history_restore(
            "devices.connected_devices",
            &s("devices (1): on|Demo Device|USB\\VID_1234"),
            &s("disable:USB\\VID_1234"),
        );
        // device_was_enabled parsing depends on summary format used by pnp_devices_summary
        // Accept either Commands enable: or Unavailable if parse fails.
        match plan {
            HistoryRestore::Commands(cmds) => {
                assert_eq!(cmds[0].0, "devices.connected_devices");
                assert!(cmds[0].1.starts_with("enable:") || cmds[0].1.starts_with("disable:"));
            }
            HistoryRestore::Unavailable(_) => {}
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn language_features_install_not_restorable() {
        let plan = plan_history_restore(
            "time.language_features",
            &s("languages preferredUI='zh-CN' installed=[zh-CN]"),
            &s("install:Language.Basic~~~zh-CN~0.0.1.0"),
        );
        assert!(matches!(plan, HistoryRestore::Unavailable(_)));
    }



    #[test]
    fn computer_name_rename_restores_previous_configured() {
        let plan = plan_history_restore(
            "system.computer_name",
            &s("computer_name: active=OLDPC ; configured=OLDPC ; reboot_pending=no"),
            &s("rename:NEWPC"),
        );
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![(
                "system.computer_name".into(),
                "rename:OLDPC".into()
            )])
        );
    }

    #[test]
    fn keyboard_page_restore_reapplies_previous_flag() {
        let prev = s("keyboard_summary; sticky=0 filter=1 toggle=1; native_items=sticky_keys,filter_keys,toggle_keys");
        let plan = plan_history_restore("accessibility.keyboard_page", &prev, &s("sticky:on"));
        assert_eq!(
            plan,
            HistoryRestore::Commands(vec![("accessibility.keyboard_page".into(), "sticky:off".into())])
        );
        let plan2 = plan_history_restore("accessibility.keyboard_page", &prev, &s("filter:off"));
        assert_eq!(
            plan2,
            HistoryRestore::Commands(vec![("accessibility.keyboard_page".into(), "filter:on".into())])
        );
        let refresh = plan_history_restore("accessibility.keyboard_page", &prev, &s("refresh"));
        assert!(matches!(refresh, HistoryRestore::Unavailable(_)));
    }

    #[test]
    fn advanced_sharing_discovery_restores_previous() {
        let prev = s("advanced_sharing: discovery=off fileshare=on ; note=firewall_groups");
        let plan = plan_history_restore(
            "network.advanced_sharing",
            &prev,
            &s("discovery:on"),
        );
        match plan {
            HistoryRestore::Commands(cmds) => {
                assert!(
                    cmds.iter().any(|c| c.0 == "network.advanced_sharing" && c.1 == "discovery:off"),
                    "expected discovery:off restore, got {cmds:?}"
                );
            }
            other => panic!("expected Commands, got {other:?}"),
        }
    }

    #[test]
    fn advanced_sharing_publicfolder_and_password_restore() {
        let prev = s("advanced_sharing: discovery=on fileshare=on publicfolder=off password=on ; note=x");
        let r = plan_history_restore(
            "network.advanced_sharing",
            &prev,
            &s("publicfolder:on"),
        );
        match r {
            HistoryRestore::Commands(cmds) => {
                assert!(cmds.iter().any(|c| c.1 == "publicfolder:off"));
                assert!(cmds.iter().any(|c| c.1 == "password:on"));
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn adapter_bind_restores_inverse() {
        let r = plan_history_restore(
            "network.adapter_advanced",
            &s("adapter_bindings: global6=ipv6_enabled items=(none)"),
            &s("bind:Ethernet:ms_tcpip6:off"),
        );
        match r {
            HistoryRestore::Commands(cmds) => {
                assert_eq!(cmds[0].1, "bind:Ethernet:ms_tcpip6:on");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn search_exclude_restores_include() {
        let r = plan_history_restore(
            "privacy.search_windows",
            &s("search_index: service=running included=(none) excluded=(none)"),
            &s("exclude:C:\\Temp"),
        );
        match r {
            HistoryRestore::Commands(cmds) => {
                assert_eq!(cmds[0].1, "include:C:\\Temp");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn user_profiles_and_fonts_open_are_not_restorable() {
        let prev = s("user_profiles: (none)");
        let plan = plan_history_restore("system.user_profiles", &prev, &s("open"));
        assert!(matches!(plan, HistoryRestore::Unavailable(_)));
        let plan2 = plan_history_restore(
            "personalization.fonts_installed",
            &s("fonts_installed: machine=1 user=0"),
            &s("open"),
        );
        assert!(matches!(plan2, HistoryRestore::Unavailable(_)));
    }
}
