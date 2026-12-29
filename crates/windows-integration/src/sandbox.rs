use crate::SystemProvider;
use chrono::{DateTime, Utc};
use new_settings_catalog::SettingsCatalog;
use new_settings_domain::{
    AdvancedSnapshot, DiskInfo, DomainError, DriverItem, InstalledAppItem, IntegrationStatus,
    NetworkInterfaceInfo, ProcessItem, ProviderMode, RiskLevel, SecurityHealthSummary, ServiceItem,
    SettingValue, StartupItem, SystemOverview,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use sysinfo::{Disks, Networks, System};

#[derive(serde::Serialize, serde::Deserialize)]
struct SandboxState {
    values: BTreeMap<String, SettingValue>,
    #[serde(default)]
    absent_values: BTreeSet<String>,
    #[serde(default)]
    defaults: BTreeMap<String, SettingValue>,
    startups: Vec<StartupItem>,
    services: Vec<ServiceItem>,
}

/// Transparent sandbox provider for non-Windows hosts (Linux/macOS) and isolated tests.
/// Explicitly reports ProviderMode::SandboxSimulation so it never fakes real Windows state.
pub struct SandboxProvider {
    state_file: PathBuf,
    state: RwLock<SandboxState>,
}

impl SandboxProvider {
    pub fn new(data_dir: &Path, catalog: &SettingsCatalog) -> Result<Self, DomainError> {
        fs::create_dir_all(data_dir)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        let state_file = data_dir.join("sandbox_state.json");

        let state = if state_file.exists() {
            let text = fs::read_to_string(&state_file)
                .map_err(|e| DomainError::StorageError(e.to_string()))?;
            serde_json::from_str(&text).unwrap_or_else(|_| Self::default_state(catalog))
        } else {
            let s = Self::default_state(catalog);
            if let Ok(json) = serde_json::to_string_pretty(&s) {
                let _ = fs::write(&state_file, json);
            }
            s
        };

        Ok(Self {
            state_file,
            state: RwLock::new(state),
        })
    }

    fn default_state(catalog: &SettingsCatalog) -> SandboxState {
        let mut values = BTreeMap::new();
        let mut defaults = BTreeMap::new();
        let mut absent_values = BTreeSet::new();
        for item in catalog.all() {
            values.insert(item.id.clone(), item.default_value.clone());
            defaults.insert(item.id.clone(), item.default_value.clone());
            // Policy registry keys are absent by default on a clean Windows install
            if matches!(
                item.id.as_str(),
                "privacy.activity_history"
                    | "privacy.diagnostic_level"
                    | "system.recycle_confirm_delete"
                    | "accounts.signin_info_restart"
            ) {
                absent_values.insert(item.id.clone());
            }
        }
        SandboxState {
            values,
            absent_values,
            defaults,
            startups: vec![
                StartupItem {
                    id: "startup.clash_verge".into(),
                    name: "Clash Verge Rev".into(),
                    command: r"C:Program FilesClash Vergeclash-verge.exe --minimized".into(),
                    location: r"HKCUSoftwareMicrosoftWindowsCurrentVersionRun".into(),
                    enabled: true,
                    impact: "低".into(),
                    publisher: "Clash Verge".into(),
                    can_toggle: true,
                    source: "run".into(),
                },
                StartupItem {
                    id: "startup.steam".into(),
                    name: "Steam Client Bootstrapper".into(),
                    command: r"C:Program Files (x86)Steamsteam.exe -silent".into(),
                    location: r"HKCUSoftwareMicrosoftWindowsCurrentVersionRun".into(),
                    enabled: false,
                    impact: "高".into(),
                    publisher: "Valve Corporation".into(),
                    can_toggle: true,
                    source: "run".into(),
                },
                StartupItem {
                    id: "startup.edge_autolaunch".into(),
                    name: "Microsoft Edge AutoLaunch".into(),
                    command: r"C:Program Files (x86)MicrosoftEdgeApplicationmsedge.exe --no-startup-window".into(),
                    location: r"HKCUSoftwareMicrosoftWindowsCurrentVersionRun".into(),
                    enabled: true,
                    impact: "中".into(),
                    publisher: "Microsoft Corporation".into(),
                    can_toggle: true,
                    source: "run".into(),
                },
                StartupItem {
                    id: "startup.nvidia_overlay".into(),
                    name: "NVIDIA App / Share Overlay".into(),
                    command: r"C:Program FilesNVIDIA CorporationNVIDIA AppNVIDIA App.exe".into(),
                    location: r"HKLMSOFTWAREMicrosoftWindowsCurrentVersionRun".into(),
                    enabled: true,
                    impact: "中".into(),
                    publisher: "NVIDIA Corporation".into(),
                    can_toggle: true,
                    source: "run".into(),
                },
            ],
            services: vec![
                ServiceItem {
                    name: "wuauserv".into(),
                    display_name: "Windows Update".into(),
                    status: "Running".into(),
                    start_type: "Manual (Trigger Start)".into(),
                    risk_level: RiskLevel::Critical,
                    description_zh: "负责检测、下载并安装 Windows 安全更新（受保护服务，不建议禁用）".into(),
                },
                ServiceItem {
                    name: "WinDefend".into(),
                    display_name: "Microsoft Defender Antivirus Service".into(),
                    status: "Running".into(),
                    start_type: "Automatic".into(),
                    risk_level: RiskLevel::Critical,
                    description_zh: "系统防病毒实时保护核心服务（只读受保护）".into(),
                },
                ServiceItem {
                    name: "Spooler".into(),
                    display_name: "Print Spooler".into(),
                    status: "Running".into(),
                    start_type: "Automatic".into(),
                    risk_level: RiskLevel::Medium,
                    description_zh: "后台打印队列服务，无打印机设备时可按需设为手动".into(),
                },
                ServiceItem {
                    name: "SysMain".into(),
                    display_name: "SysMain (Superfetch)".into(),
                    status: "Running".into(),
                    start_type: "Automatic".into(),
                    risk_level: RiskLevel::Medium,
                    description_zh: "预加载常用应用以提升启动速度".into(),
                },
                ServiceItem {
                    name: "WSearch".into(),
                    display_name: "Windows Search".into(),
                    status: "Running".into(),
                    start_type: "Automatic (Delayed)".into(),
                    risk_level: RiskLevel::Medium,
                    description_zh: "为文件、邮件与系统内容提供全文索引".into(),
                },
            ],
        }
    }

    fn persist(&self, state: &SandboxState) -> Result<(), DomainError> {
        let json = serde_json::to_string_pretty(state)
            .map_err(|e| DomainError::StorageError(e.to_string()))?;
        fs::write(&self.state_file, json)
            .map_err(|e| DomainError::StorageError(e.to_string()))
    }
}


fn sandbox_command(
    provider: &SandboxProvider,
    setting_id: &str,
    value: &SettingValue,
    accepted: &[&str],
    stored: &str,
) -> Result<(), DomainError> {
    let SettingValue::String(cmd) = value else {
        return Err(DomainError::ValidationFailed(format!(
            "{setting_id} 需要明确的操作命令"
        )));
    };
    let c = cmd.trim();
    if !accepted.iter().any(|a| c.eq_ignore_ascii_case(a)) {
        return Err(DomainError::ValidationFailed(format!(
            "未知命令 '{c}'（{setting_id} 支持: {}）",
            accepted.join("|")
        )));
    }
    let mut guard = provider
        .state
        .write()
        .map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
    guard
        .values
        .insert(setting_id.to_string(), SettingValue::String(stored.to_string()));
    provider.persist(&guard)
}

impl SystemProvider for SandboxProvider {
    fn mode(&self) -> ProviderMode {
        ProviderMode::SandboxSimulation
    }

    fn read_setting(&self, setting_id: &str) -> Result<SettingValue, DomainError> {
        let guard = self.state.read().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        Ok(guard.values.get(setting_id).cloned().unwrap_or(SettingValue::None))
    }

    fn write_setting(&self, setting_id: &str, value: &SettingValue) -> Result<(), DomainError> {
        if crate::is_command_setting(setting_id) && crate::is_placeholder_executed_value(value) {
            return Err(DomainError::ValidationFailed(format!(
                "拒绝占位命令 executed_*：{} 需要明确的操作命令",
                setting_id
            )));
        }
        // Disk partitioning/format must never run against a real disk — even in sandbox,
        // only preview/list intents are accepted; blocked_execute is always rejected.
        if setting_id == "system.disk_management" {
            match value {
                SettingValue::String(op) if matches!(op.as_str(), "list" | "preview_shrink" | "preview_format") => {}
                SettingValue::String(op) if op == "blocked_execute" => {
                    return Err(DomainError::OperationNotPermitted(
                        setting_id.to_string(),
                        "沙箱与开发构建拒绝执行真实磁盘分区/格式化；仅允许预览".into(),
                    ));
                }
                SettingValue::String(op) if op.starts_with("format:") && !op.contains("VIRTUAL_DISK_SANDBOX") => {
                    return Err(DomainError::OperationNotPermitted(
                        setting_id.to_string(),
                        "拒绝格式化真实磁盘目标".into(),
                    ));
                }
                _ => {}
            }
        }
        if setting_id == "advanced.flush_dns_cache" {
            return sandbox_command(self, setting_id, value, &["flush", "flush_dns"], "dns_cache: flushed (sandbox)");
        }
        if setting_id == "advanced.restart_explorer" {
            return sandbox_command(self, setting_id, value, &["restart"], "explorer: restarted (sandbox)");
        }
        
        if setting_id == "update.windows_update_uri" {
            if let SettingValue::String(cmd) = value {
                let raw = cmd.trim();
                let lower = raw.to_ascii_lowercase();
                if lower.is_empty()
                    || lower == "refresh"
                    || lower == "idle"
                    || lower == "ready"
                {
                    // Keep whatever was last written; default handled by catalog/init.
                    return Ok(());
                }
                if lower == "check"
                    || lower == "scan"
                    || lower == "startscan"
                    || lower == "list"
                {
                    let summary = "windows_update: state=updates_available; count=2; last_check=sandbox_scanned; items=Sandbox Cumulative Update (Demo)|sandbox-wu-1|2048||Sandbox Security Update (Demo)|sandbox-wu-2|512; note=wua_com_all_pending";
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(
                        setting_id.to_string(),
                        SettingValue::String(summary.into()),
                    );
                    self.persist(&guard)?;
                    return Ok(());
                }
                if lower == "install_all" {
                    let summary = "installed_all count=2 result=2 reboot=False (sandbox) ; windows_update: state=up_to_date; count=0; last_check=sandbox_scanned; items=(none); note=wua_com_all_pending";
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary.into()));
                    self.persist(&guard)?;
                    return Ok(());
                }
                if let Some(id) = raw.strip_prefix("install:") {
                    let summary = format!(
                        "installed id={id} result=2 reboot=False (sandbox) ; windows_update: state=up_to_date; count=0; last_check=sandbox_scanned; items=(none); note=wua_com_all_pending"
                    );
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
                if lower == "open" {
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    let prev = match guard.values.get(setting_id) {
                        Some(SettingValue::String(s)) => s.clone(),
                        _ => "windows_update: state=idle; count=0; last_check=never; items=(none); note=not_checked_yet".into(),
                    };
                    let summary = format!("opened_system_windows_update_page ; {prev}");
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
            }
            return Err(DomainError::ValidationFailed(
                "未知 Windows 更新命令（sandbox 支持 check / scan / install:<id> / install_all / refresh / open）".into(),
            ));
        }
        if setting_id == "update.optional_updates" {
            if let SettingValue::String(cmd) = value {
                let raw = cmd.trim();
                let lower = raw.to_ascii_lowercase();
                if lower.is_empty()
                    || lower == "refresh"
                    || lower == "idle"
                    || lower == "ready"
                    || lower == "scan"
                    || lower == "startscan"
                    || lower == "list"
                    || lower == "open"
                {
                    let summary = "optional_updates: count=1 last_scan_clue=sandbox_scanned items=optional|Sandbox Optional Update Demo|sandbox-optional-1 ; note=wua_com_list_install";
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(
                        setting_id.to_string(),
                        SettingValue::String(summary.into()),
                    );
                    self.persist(&guard)?;
                    return Ok(());
                }
                if let Some(id) = raw.strip_prefix("install:") {
                    let summary = format!(
                        "installed id={id} result=2 reboot=False (sandbox) ; optional_updates: count=0 last_scan_clue=sandbox_scanned items=(none) ; note=wua_com_list_install"
                    );
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
            }
            return Err(DomainError::ValidationFailed(
                "未知可选更新命令（sandbox 支持 scan / list / install:<id> / refresh / open）".into(),
            ));
        }
        if setting_id == "system.recovery_reset" {
            match value {
                SettingValue::String(cmd) => {
                    let c = cmd.trim().to_ascii_lowercase();
                    if c.is_empty() || c == "idle" || c == "ready" || c == "refresh" {
                        return Ok(());
                    }
                    if c == "open" || c == "open_wizard" || c == "confirm_open" {
                        let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                        guard.values.insert(
                            setting_id.to_string(),
                            SettingValue::String("opened_system_recovery_page".into()),
                        );
                        self.persist(&guard)?;
                        return Ok(());
                    }
                    if c.contains("reset") {
                        return Err(DomainError::ValidationFailed(
                            "拒绝在应用内直接重置此电脑；仅支持 open 打开系统恢复页".into(),
                        ));
                    }
                    return Err(DomainError::ValidationFailed(format!(
                        "未知重置命令 '{}'（仅支持 open）",
                        cmd
                    )));
                }
                _ => {
                    return Err(DomainError::ValidationFailed(
                        "system.recovery_reset 需要字符串命令".into(),
                    ));
                }
            }
        }

        if setting_id == "personalization.taskbar_corner_overflow" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim().to_ascii_lowercase();
                let summary = if c.is_empty() || c == "refresh" || c == "list" || c == "idle" {
                    "tray_icons total=2 promoted=1 | pin|SandboxTray.exe|key1 || overflow|HiddenApp.exe|key2".to_string()
                } else if c == "promote_all" {
                    "tray_icons total=2 promoted=2 | pin|SandboxTray.exe|key1 || pin|HiddenApp.exe|key2".to_string()
                } else if c == "overflow_all" {
                    "tray_icons total=2 promoted=0 | overflow|SandboxTray.exe|key1 || overflow|HiddenApp.exe|key2".to_string()
                } else if c.starts_with("promote:") || c.starts_with("overflow:") {
                    format!("ok; {}; tray_icons total=2 promoted=1 | pin|SandboxTray.exe|key1 || overflow|HiddenApp.exe|key2", c)
                } else {
                    return Err(DomainError::ValidationFailed(format!("未知托盘命令 '{}'", cmd)));
                };
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "apps.video_playback" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim().to_ascii_lowercase();
                let mut enhance = 0u32;
                let mut hdr = 0u32;
                let mut lowres = 0u32;
                {
                    let guard = self.state.read().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    if let Some(SettingValue::String(prev)) = guard.values.get(setting_id) {
                        if prev.contains("enhance=1") { enhance = 1; }
                        if prev.contains("hdr=1") { hdr = 1; }
                        if prev.contains("lowres=1") { lowres = 1; }
                    }
                }
                match c.as_str() {
                    "" | "refresh" | "idle" | "ready" => {}
                    "enhance:on" => enhance = 1,
                    "enhance:off" => enhance = 0,
                    "hdr:on" => hdr = 1,
                    "hdr:off" => hdr = 0,
                    "lowres:on" => lowres = 1,
                    "lowres:off" => lowres = 0,
                    _ => return Err(DomainError::ValidationFailed(format!("未知视频播放命令 '{}'", cmd))),
                }
                let summary = format!("video_playback: enhance={enhance} hdr={hdr} lowres={lowres} (sandbox)");
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        
        if setting_id == "system.computer_name" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim();
                let lower = c.to_ascii_lowercase();
                let mut active = "SANDBOX-PC".to_string();
                let mut configured = "SANDBOX-PC".to_string();
                {
                    let guard = self.state.read().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    if let Some(SettingValue::String(prev)) = guard.values.get(setting_id) {
                        if let Some(a) = prev.split("active=").nth(1).and_then(|x| x.split(';').next()) {
                            active = a.trim().to_string();
                        }
                        if let Some(cfg) = prev.split("configured=").nth(1).and_then(|x| x.split(';').next()) {
                            configured = cfg.trim().to_string();
                        }
                    }
                }
                let summary = if lower.is_empty() || lower == "refresh" || lower == "idle" || lower == "list" {
                    let pending = if active.eq_ignore_ascii_case(&configured) { "no" } else { "yes" };
                    format!("computer_name: active={active} ; configured={configured} ; reboot_pending={pending} (sandbox)")
                } else {
                    let new_name = c.strip_prefix("rename:").unwrap_or(c).trim();
                    if new_name.is_empty() || new_name.len() > 15 {
                        return Err(DomainError::ValidationFailed("无效计算机名".into()));
                    }
                    let pending = if active.eq_ignore_ascii_case(new_name) { "no" } else { "yes" };
                    format!(
                        "ok; renamed_to={new_name}; reboot_required=yes; computer_name: active={active} ; configured={new_name} ; reboot_pending={pending} (sandbox)"
                    )
                };
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "apps.app_execution_aliases" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" {
                    let summary = "app_aliases (2): python.exe || python3.exe ; note=list_only_toggle_via_system (sandbox)".to_string();
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
                return Err(DomainError::ValidationFailed(
                    "应用执行别名目前仅支持 refresh".into(),
                ));
            }
        }

        if setting_id == "accounts.other_users" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim();
                let lower = c.to_ascii_lowercase();
                let summary = if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" {
                    "other_users (2): on|SandboxUser || off|DisabledUser (sandbox)".to_string()
                } else if let Some(user) = c.strip_prefix("disable:") {
                    format!("ok; disabled={}; other_users (2): on|SandboxUser || off|{} (sandbox)", user.trim(), user.trim())
                } else if let Some(user) = c.strip_prefix("active:").or_else(|| c.strip_prefix("enable:")) {
                    format!("ok; enabled={}; other_users (2): on|{} || off|DisabledUser (sandbox)", user.trim(), user.trim())
                } else {
                    return Err(DomainError::ValidationFailed(format!("未知其他用户命令 '{}'", cmd)));
                };
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "network.metered_connection" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim().to_ascii_lowercase();
                let mut ethernet = 1u32;
                let mut wifi = 1u32;
                {
                    let guard = self.state.read().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    if let Some(SettingValue::String(prev)) = guard.values.get(setting_id) {
                        if prev.contains("ethernet=2") { ethernet = 2; }
                        if prev.contains("wifi=2") { wifi = 2; }
                    }
                }
                match c.as_str() {
                    "" | "refresh" | "idle" => {}
                    "ethernet:metered" | "ethernet:on" => ethernet = 2,
                    "ethernet:unmetered" | "ethernet:off" => ethernet = 1,
                    "wifi:metered" | "wifi:on" => wifi = 2,
                    "wifi:unmetered" | "wifi:off" => wifi = 1,
                    _ => return Err(DomainError::ValidationFailed(format!("未知按流量计费命令 '{}'", cmd))),
                }
                let summary = format!("metered: ethernet={ethernet} wifi={wifi} 3g=2 4g=2 (sandbox)");
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "system.battery_saver" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim().to_ascii_lowercase();
                let summary = if c.is_empty() || c == "refresh" || c == "idle" {
                    "battery_saver: dc_index='0x00000032' ac_index='0x00000000' engaged=0 (sandbox)".to_string()
                } else if let Some(rest) = c.strip_prefix("threshold:") {
                    let pct: u32 = rest.parse().map_err(|_| DomainError::ValidationFailed("threshold 须为 0-100".into()))?;
                    format!("battery_saver: dc_index='0x{pct:08X}' ac_index='0x00000000' engaged=0 (sandbox)")
                } else {
                    return Err(DomainError::ValidationFailed(format!("未知节能命令 '{}'", cmd)));
                };
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }

        if setting_id == "network.advanced_sharing" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let current = match guard.values.get(setting_id) {
                    Some(SettingValue::String(s)) if s.starts_with("advanced_sharing:") => s.clone(),
                    _ => "advanced_sharing: discovery=off fileshare=on publicfolder=off password=on ; note=sandbox".to_string(),
                };
                let mut discovery = current.split_whitespace().find_map(|p| p.strip_prefix("discovery=")).unwrap_or("off").trim_matches(';').to_string();
                let mut fileshare = current.split_whitespace().find_map(|p| p.strip_prefix("fileshare=")).unwrap_or("on").trim_matches(';').to_string();
                let mut publicfolder = current.split_whitespace().find_map(|p| p.strip_prefix("publicfolder=")).unwrap_or("off").trim_matches(';').to_string();
                let mut password = current.split_whitespace().find_map(|p| p.strip_prefix("password=")).unwrap_or("on").trim_matches(';').to_string();
                if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" || lower == "ready" || lower == "open" || lower == "launch" {
                } else if let Some(rest) = lower.strip_prefix("discovery:") {
                    discovery = if rest == "on" { "on" } else { "off" }.into();
                } else if let Some(rest) = lower.strip_prefix("fileshare:").or_else(|| lower.strip_prefix("sharing:")) {
                    fileshare = if rest == "on" { "on" } else { "off" }.into();
                } else if let Some(rest) = lower.strip_prefix("publicfolder:") {
                    publicfolder = if rest == "on" { "on" } else { "off" }.into();
                } else if let Some(rest) = lower.strip_prefix("password:").or_else(|| lower.strip_prefix("pwd:")) {
                    password = if rest == "on" { "on" } else { "off" }.into();
                } else {
                    return Err(DomainError::ValidationFailed(format!("unknown advanced sharing cmd")));
                }
                let summary = format!(
                    "advanced_sharing: discovery={discovery} fileshare={fileshare} publicfolder={publicfolder} password={password} ; note=sandbox"
                );
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "privacy.search_windows" {
            if let SettingValue::String(cmd) = value {
                let raw = cmd.trim();
                let lower = raw.to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let current = match guard.values.get(setting_id) {
                    Some(SettingValue::String(s)) if s.starts_with("search_index:") => s.clone(),
                    _ => "search_index: service=running included=C:\\Users excluded=C:\\Temp ; note=sandbox".to_string(),
                };
                let mut included: Vec<String> = current
                    .split_whitespace()
                    .find_map(|p| p.strip_prefix("included="))
                    .map(|v| v.trim_matches(';').split("||").filter(|s| !s.is_empty() && *s != "(none)").map(|s| s.to_string()).collect())
                    .unwrap_or_default();
                let mut excluded: Vec<String> = current
                    .split_whitespace()
                    .find_map(|p| p.strip_prefix("excluded="))
                    .map(|v| v.trim_matches(';').split("||").filter(|s| !s.is_empty() && *s != "(none)").map(|s| s.to_string()).collect())
                    .unwrap_or_default();
                if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" || lower == "open" || lower == "launch" || lower == "rebuild" || lower == "reindex" {
                } else if let Some(path) = raw.strip_prefix("exclude:") {
                    let path = path.trim().to_string();
                    included.retain(|p| p != &path);
                    if !excluded.contains(&path) { excluded.push(path); }
                } else if let Some(path) = raw.strip_prefix("include:") {
                    let path = path.trim().to_string();
                    excluded.retain(|p| p != &path);
                    if !included.contains(&path) { included.push(path); }
                } else {
                    return Err(DomainError::ValidationFailed(format!("unknown search index cmd")));
                }
                let inc = if included.is_empty() { "(none)".into() } else { included.join("||") };
                let exc = if excluded.is_empty() { "(none)".into() } else { excluded.join("||") };
                let summary = format!("search_index: service=running included={inc} excluded={exc} ; note=sandbox");
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "personalization.fonts_installed" {
            if let SettingValue::String(cmd) = value {
                let raw = cmd.trim();
                let lower = raw.to_ascii_lowercase();
                let default_machine = vec![
                    ("Segoe UI (TrueType)".to_string(), "segoeui.ttf".to_string()),
                    ("Microsoft YaHei (TrueType)".to_string(), "msyh.ttc".to_string()),
                    ("Consolas (TrueType)".to_string(), "consola.ttf".to_string()),
                ];
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" || lower == "open" {
                    let has_summary = matches!(guard.values.get(setting_id), Some(SettingValue::String(s)) if s.starts_with("fonts_installed:"));
                    if !has_summary {
                        let summary = crate::format_fonts_detailed_summary(
                            &default_machine,
                            &[("JetBrains Mono (TrueType)".into(), r"C:\Users\demo\AppData\Local\Microsoft\Windows\Fonts\JetBrainsMono.ttf".into())],
                        );
                        guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                        self.persist(&guard)?;
                    }
                    return Ok(());
                }
                if let Some(path) = raw.strip_prefix("install:") {
                    let path = path.trim();
                    if path.is_empty() {
                        return Err(DomainError::ValidationFailed("install path empty".into()));
                    }
                    let name = std::path::Path::new(path)
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .unwrap_or("InstalledFont");
                    let display = format!("{name} (TrueType)");
                    let summary = crate::format_fonts_detailed_summary(
                        &default_machine,
                        &[(display, path.to_string())],
                    );
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
                if let Some(target) = raw.strip_prefix("confirm_uninstall:") {
                    let target = target.trim();
                    if default_machine.iter().any(|(n, _)| n.eq_ignore_ascii_case(target)) {
                        return Err(DomainError::OperationNotPermitted(
                            setting_id.to_string(),
                            format!("'{target}' 为系统字体，拒绝卸载"),
                        ));
                    }
                    let summary = crate::format_fonts_detailed_summary(&default_machine, &[]);
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
                return Err(DomainError::ValidationFailed("unknown fonts cmd".into()));
            }
        }
        if setting_id == "network.adapter_advanced" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let current = match guard.values.get(setting_id) {
                    Some(SettingValue::String(s)) if s.starts_with("adapter_bindings:") => s.clone(),
                    _ => "adapter_bindings: global6=ipv6_enabled items=Ethernet|ms_tcpip|on||Ethernet|ms_tcpip6|on ; note=sandbox".to_string(),
                };
                let mut global6 = current.split_whitespace().find_map(|p| p.strip_prefix("global6=")).unwrap_or("ipv6_enabled").trim_matches(';').to_string();
                let mut items = current
                    .split_whitespace()
                    .find_map(|p| p.strip_prefix("items="))
                    .map(|v| v.trim_matches(';').to_string())
                    .unwrap_or_else(|| "(none)".into());
                if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "idle" {
                } else if lower == "ipv6_enabled" || lower == "global6:on" {
                    global6 = "ipv6_enabled".into();
                } else if lower == "ipv6_disabled" || lower == "global6:off" {
                    global6 = "ipv6_disabled".into();
                } else if let Some(rest) = cmd.trim().strip_prefix("bind:") {
                    let parts: Vec<&str> = rest.splitn(3, ':').collect();
                    if parts.len() != 3 {
                        return Err(DomainError::ValidationFailed("bind format error".into()));
                    }
                    let want = parts[2].trim().to_ascii_lowercase();
                    let on = want == "on" || want == "1" || want == "true";
                    let key = format!("{}|{}", parts[0].trim(), parts[1].trim());
                    let rows: Vec<String> = if items == "(none)" { Vec::new() } else { items.split("||").map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect() };
                    let mut found = false;
                    let rows: Vec<String> = rows.into_iter().map(|r| {
                        let p: Vec<&str> = r.split('|').collect();
                        if p.len() >= 3 && format!("{}|{}", p[0], p[1]) == key {
                            found = true;
                            format!("{}|{}|{}", p[0], p[1], if on { "on" } else { "off" })
                        } else { r }
                    }).collect();
                    if !found {
                        return Err(DomainError::ValidationFailed(format!("missing binding {key}")));
                    }
                    items = rows.join("||");
                } else {
                    return Err(DomainError::ValidationFailed(format!("unknown adapter cmd")));
                }
                let summary = format!("adapter_bindings: global6={global6} items={items} ; note=sandbox");
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }

        if setting_id == "advanced.cleanmgr" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                let mut cats = vec![
                    crate::DiskCleanupCategory { id: "user_temp".into(), label: "用户临时文件".into(), bytes: 128 * 1024 * 1024, requires_admin: false },
                    crate::DiskCleanupCategory { id: "recycle_bin".into(), label: "回收站".into(), bytes: 256 * 1024 * 1024, requires_admin: false },
                    crate::DiskCleanupCategory { id: "thumb_cache".into(), label: "缩略图与图标缓存".into(), bytes: 35 * 1024 * 1024, requires_admin: false },
                    crate::DiskCleanupCategory { id: "win_temp".into(), label: "Windows 临时文件".into(), bytes: 42 * 1024 * 1024, requires_admin: true },
                    crate::DiskCleanupCategory { id: "wu_cache".into(), label: "Windows 更新下载缓存".into(), bytes: 512 * 1024 * 1024, requires_admin: true },
                    crate::DiskCleanupCategory { id: "do_cache".into(), label: "传递优化缓存".into(), bytes: 84 * 1024 * 1024, requires_admin: true },
                ];
                if lower == "ready" || lower == "idle" {
                    return Err(DomainError::ValidationFailed(
                        "disk cleanup ready/idle is not an executable command".into(),
                    ));
                }
                if lower.is_empty() || lower == "refresh" || lower == "list" || lower == "scan" || lower == "open" {
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    let summary = crate::format_disk_cleanup_v2_summary(&cats, 0, "in_app_disk_cleanup");
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
                if let Some(ids_raw) = lower.strip_prefix("clean:") {
                    let ids: Vec<&str> = ids_raw.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()).collect();
                    if ids.is_empty() {
                        return Err(DomainError::ValidationFailed("请至少选择一个清理类别".into()));
                    }
                    let mut freed = 0u64;
                    for id in &ids {
                        let Some(c) = cats.iter_mut().find(|c| c.id == *id) else {
                            return Err(DomainError::ValidationFailed(format!("未知清理类别 '{id}'")));
                        };
                        freed += c.bytes;
                        c.bytes = 0;
                    }
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    let summary = crate::format_disk_cleanup_v2_summary(&cats, freed, &format!("cleaned:{}", ids.join(",")));
                    guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                    self.persist(&guard)?;
                    return Ok(());
                }
                return Err(DomainError::ValidationFailed("unknown disk cleanup cmd".into()));
            }
        }
        if setting_id == "system.focus_assist" {
            if let SettingValue::String(mode) = value {
                let norm = crate::in_app_ops_format::normalize_focus_assist_mode(mode)
                    .ok_or_else(|| DomainError::ValidationFailed(format!("unsupported focus assist mode '{mode}'")))?;
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(setting_id.to_string(), SettingValue::String(norm.into()));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "system.focus_session_duration" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                let prev_dnd = match guard.values.get("system.focus_assist") {
                    Some(SettingValue::String(s)) => s.clone(),
                    _ => "off".into(),
                };
                if lower.is_empty() || lower == "refresh" || lower == "idle" {
                    if !matches!(guard.values.get(setting_id), Some(SettingValue::String(s)) if s.starts_with("focus_session:")) {
                        let s = crate::in_app_ops_format::format_focus_session_summary(25, false, 0, &prev_dnd);
                        guard.values.insert(setting_id.to_string(), SettingValue::String(s));
                        self.persist(&guard)?;
                    }
                    return Ok(());
                }
                if let Some(rest) = lower.strip_prefix("duration:") {
                    let mins = crate::in_app_ops_format::parse_focus_duration(rest)
                        .ok_or_else(|| DomainError::ValidationFailed("专注时长须在 5 至 240 分钟之间".into()))?;
                    let s = crate::in_app_ops_format::format_focus_session_summary(mins, false, 0, &prev_dnd);
                    guard.values.insert(setting_id.to_string(), SettingValue::String(s));
                    self.persist(&guard)?;
                    return Ok(());
                }
                if lower == "start" || lower.starts_with("start:") {
                    let mins = if let Some(rest) = lower.strip_prefix("start:") {
                        crate::in_app_ops_format::parse_focus_duration(rest)
                            .ok_or_else(|| DomainError::ValidationFailed("专注时长须在 5 至 240 分钟之间".into()))?
                    } else { 25 };
                    guard.values.insert("system.focus_assist".into(), SettingValue::String("priority".into()));
                    let s = crate::in_app_ops_format::format_focus_session_summary(mins, true, now + u64::from(mins) * 60, &prev_dnd);
                    guard.values.insert(setting_id.to_string(), SettingValue::String(s));
                    self.persist(&guard)?;
                    return Ok(());
                }
                if lower == "stop" {
                    let cur = match guard.values.get(setting_id) {
                        Some(SettingValue::String(s)) => s.clone(),
                        _ => String::new(),
                    };
                    let restore = cur.split(';').find_map(|p| p.trim().strip_prefix("prev_dnd=")).unwrap_or("off").to_string();
                    let dur: u32 = cur.split(';').find_map(|p| p.trim().strip_prefix("duration=").and_then(|v| v.parse().ok())).unwrap_or(25);
                    guard.values.insert("system.focus_assist".into(), SettingValue::String(restore.clone()));
                    let s = crate::in_app_ops_format::format_focus_session_summary(dur, false, 0, &restore);
                    guard.values.insert(setting_id.to_string(), SettingValue::String(s));
                    self.persist(&guard)?;
                    return Ok(());
                }
                return Err(DomainError::ValidationFailed("unknown focus session cmd".into()));
            }
        }
        if setting_id == "gaming.xbox_networking" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let summary = if lower == "fix" || lower == "repair" {
                    crate::in_app_ops_format::format_xbox_networking_summary(
                        true,
                        true,
                        "qualified",
                        "open",
                        &[("XboxNetApiSvc", "running"), ("iphlpsvc", "running"), ("XblAuthManager", "running"), ("XblGameSave", "running")],
                        "repaired_teredo_and_services",
                    )
                } else if lower.is_empty() || lower == "check" || lower == "refresh" || lower == "idle" {
                    crate::in_app_ops_format::format_xbox_networking_summary(
                        true,
                        true,
                        "dormant",
                        "moderate",
                        &[("XboxNetApiSvc", "stopped"), ("iphlpsvc", "running"), ("XblAuthManager", "running"), ("XblGameSave", "stopped")],
                        "sandbox_probe",
                    )
                } else {
                    return Err(DomainError::ValidationFailed("unknown xbox networking cmd".into()));
                };
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "system.troubleshoot" {
            if let SettingValue::String(cmd) = value {
                let lower = cmd.trim().to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                if lower.is_empty() || lower == "idle" || lower == "refresh" {
                    let s = crate::in_app_ops_format::format_troubleshoot_summary("network", "idle", &[], "ready");
                    guard.values.insert(setting_id.to_string(), SettingValue::String(s));
                    self.persist(&guard)?;
                    return Ok(());
                }
                let (mode, pack) = if let Some(p) = lower.strip_prefix("repair:") {
                    ("repair", p.trim())
                } else if let Some(p) = lower.strip_prefix("diagnose:") {
                    ("diagnose", p.trim())
                } else {
                    ("diagnose", lower.as_str())
                };
                if !matches!(pack, "network" | "audio" | "windows_update" | "bluetooth" | "print_spooler") {
                    return Err(DomainError::ValidationFailed(format!("未知疑难解答包 '{pack}'")));
                }
                let checks = vec![
                    ("pass".into(), format!("{pack} 核心服务检查"), "服务运行正常".into()),
                    (if mode == "repair" { "pass" } else { "warn" }.into(), format!("{pack} 缓存与配置"), if mode == "repair" { "已重置并恢复正常" } else { "存在可优化项" }.into()),
                ];
                let s = crate::in_app_ops_format::format_troubleshoot_summary(pack, mode, &checks, if mode == "repair" { "all_checks_passed" } else { "completed_with_warnings" });
                guard.values.insert(setting_id.to_string(), SettingValue::String(s));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "apps.startup_impact_view" {
            if let SettingValue::String(cmd) = value {
                let raw = cmd.trim();
                let lower = raw.to_ascii_lowercase();
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                if let Some(id) = raw.strip_prefix("enable:") {
                    let item = guard.startups.iter_mut().find(|s| s.id.eq_ignore_ascii_case(id.trim()))
                        .ok_or_else(|| DomainError::ValidationFailed(format!("未找到启动项 '{id}'")))?;
                    item.enabled = true;
                } else if let Some(id) = raw.strip_prefix("disable:") {
                    let item = guard.startups.iter_mut().find(|s| s.id.eq_ignore_ascii_case(id.trim()))
                        .ok_or_else(|| DomainError::ValidationFailed(format!("未找到启动项 '{id}'")))?;
                    item.enabled = false;
                } else if !(lower.is_empty() || lower == "refresh" || lower == "idle") {
                    return Err(DomainError::ValidationFailed("unknown startup cmd".into()));
                }
                let rows: Vec<(String, bool, String, String, String, String, bool)> = guard.startups.iter()
                    .map(|s| (s.id.clone(), s.enabled, s.name.clone(), s.publisher.clone(), s.command.clone(), s.impact.clone(), s.can_toggle))
                    .collect();
                let summary = crate::in_app_ops_format::format_startup_items_summary(&rows);
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "system.system_restore" {
            if let SettingValue::String(cmd) = value {
                if cmd.starts_with("restore_to:") {
                    return Err(DomainError::OperationNotPermitted(
                        setting_id.to_string(),
                        "回滚到历史还原点保持门禁，沙箱不自动执行".into(),
                    ));
                }
                if cmd.is_empty() || cmd == "idle" || cmd == "list" || cmd == "refresh" {
                    return Ok(());
                }
                if !(cmd == "create" || cmd == "create_restore_point") {
                    return Err(DomainError::ValidationFailed(format!(
                        "未知系统还原命令 '{}'（支持: list|refresh|create；restore_to: 保持门禁）",
                        cmd
                    )));
                }
                if cmd == "create" || cmd == "create_restore_point" {
                    let stamp = chrono::Utc::now().to_rfc3339();
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    let mock = format!("restore_points:\n1|{}|Rudderset sandbox", stamp);
                    guard.values.insert(setting_id.to_string(), SettingValue::String(mock));
                    self.persist(&guard)?;
                    return Ok(());
                }
            }
        }
        if setting_id == "devices.device_manager" {
            if let SettingValue::String(op) = value {
                if op == "disable_selected" || op == "enable_selected" {
                    return Err(DomainError::ValidationFailed(
                        "请改用 disable:<实例ID> 或 enable:<实例ID>（沙箱示例: enable:SANDBOX/DEV/1）".into(),
                    ));
                }
                if op == "refresh" || op == "list" || op == "idle" || op.is_empty() {
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(
                        setting_id.to_string(),
                        SettingValue::String(
                            "devices (2): on|Sandbox Audio|SANDBOX/DEV/1 || off|Sandbox Modem|SANDBOX/DEV/2".into(),
                        ),
                    );
                    self.persist(&guard)?;
                    return Ok(());
                }
                if let Some((enable, id)) = op
                    .strip_prefix("enable:")
                    .map(|id| (true, id.trim()))
                    .or_else(|| op.strip_prefix("disable:").map(|id| (false, id.trim())))
                {
                    if id.is_empty() {
                        return Err(DomainError::ValidationFailed("设备实例 ID 不能为空".into()));
                    }
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    let current = match guard.values.get(setting_id) {
                        Some(SettingValue::String(s)) if s.starts_with("devices (") => s.clone(),
                        _ => "devices (2): on|Sandbox Audio|SANDBOX/DEV/1 || off|Sandbox Modem|SANDBOX/DEV/2".to_string(),
                    };
                    let body = current.split_once("): ").map(|(_, b)| b.to_string()).unwrap_or_default();
                    let mut found = false;
                    let rows: Vec<String> = body
                        .split("||")
                        .map(|r| r.trim().to_string())
                        .filter(|r| !r.is_empty())
                        .map(|r| {
                            let parts: Vec<&str> = r.split('|').collect();
                            if parts.len() >= 3 && parts[parts.len() - 1].trim() == id {
                                found = true;
                                format!("{}|{}", if enable { "on" } else { "off" }, parts[1..].join("|"))
                            } else {
                                r
                            }
                        })
                        .collect();
                    if !found {
                        return Err(DomainError::ValidationFailed(format!("沙箱中没有设备实例 {}", id)));
                    }
                    guard.values.insert(
                        setting_id.to_string(),
                        SettingValue::String(format!("devices ({}): {}", rows.len(), rows.join(" || "))),
                    );
                    self.persist(&guard)?;
                    return Ok(());
                }
                return Err(DomainError::ValidationFailed(format!(
                    "未知设备管理命令 '{}'（支持: refresh|enable:<实例ID>|disable:<实例ID>）",
                    op
                )));
            }
        }
        if setting_id == "devices.printers_add_by_ip" {
            if let SettingValue::String(target) = value {
                let t = target.trim();
                if t.is_empty() {
                    return Err(DomainError::ValidationFailed("请输入打印机 IP 或主机名".into()));
                }
                if !t.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':') {
                    return Err(DomainError::ValidationFailed("主机名仅允许字母数字、点、冒号与连字符".into()));
                }
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                guard.values.insert(
                    setting_id.to_string(),
                    SettingValue::String(format!("added TCP_{} (sandbox)", t.replace(['.', ':'], "_"))),
                );
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "apps.installed_apps_uri" {
            let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
            let rows = vec![
                ("Visual Studio Code".into(), "1.96.0".into(), "Microsoft".into(), true),
                ("Git".into(), "2.47.1".into(), "The Git Development Community".into(), true),
                ("7-Zip".into(), "24.09".into(), "Igor Pavlov".into(), true),
            ];
            let summary = crate::in_app_ops_format::format_installed_apps_summary(&rows);
            guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
            self.persist(&guard)?;
            return Ok(());
        }
        if setting_id == "system.storage_spaces" {
            match value {
                SettingValue::String(op) if matches!(op.as_str(), "list" | "preview") => {}
                SettingValue::String(op) if op == "blocked_mutate" || op.starts_with("destroy:") || op.starts_with("format:") => {
                    return Err(DomainError::OperationNotPermitted(
                        setting_id.to_string(),
                        "沙箱拒绝创建/删除/格式化存储空间；仅允许列表与预览".into(),
                    ));
                }
                _ => {}
            }
        }

        if setting_id == "system.sound_volume_mixer" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim();
                let lower = c.to_ascii_lowercase();
                let default_summary = "mixer sessions=2 ; session pid=0 name=SystemSounds vol=100 mute=0 || session pid=4242 name=SandboxApp.exe vol=80 mute=0";
                if lower.is_empty() || lower == "refresh" || lower == "idle" || lower == "list" {
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(setting_id.to_string(), SettingValue::String(default_summary.into()));
                    self.persist(&guard)?;
                    return Ok(());
                }
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let current = match guard.values.get(setting_id) {
                    Some(SettingValue::String(s)) if s.starts_with("mixer ") => s.clone(),
                    _ => default_summary.to_string(),
                };
                let mut sessions = crate::volume_mixer_format::parse_mixer_sessions(&current);
                if let Some(rest) = c.strip_prefix("volume:") {
                    let mut parts = rest.splitn(2, ':');
                    let pid: u32 = parts
                        .next()
                        .unwrap_or("")
                        .trim()
                        .parse()
                        .map_err(|_| DomainError::ValidationFailed("volume:<pid>:<0-100>".into()))?;
                    let vol: u32 = parts
                        .next()
                        .unwrap_or("")
                        .trim()
                        .parse()
                        .map_err(|_| DomainError::ValidationFailed("volume:<pid>:<0-100>".into()))?;
                    if vol > 100 {
                        return Err(DomainError::ValidationFailed("音量须在 0–100".into()));
                    }
                    let Some(slot) = sessions.iter_mut().find(|s| s.pid == pid) else {
                        return Err(DomainError::ValidationFailed(format!("沙箱混合器没有 pid={pid}")));
                    };
                    slot.vol = vol;
                } else if let Some(rest) = c.strip_prefix("mute:") {
                    let mut parts = rest.splitn(2, ':');
                    let pid: u32 = parts
                        .next()
                        .unwrap_or("")
                        .trim()
                        .parse()
                        .map_err(|_| DomainError::ValidationFailed("mute:<pid>:<0|1>".into()))?;
                    let flag = parts.next().unwrap_or("").trim().to_ascii_lowercase();
                    let mute = matches!(flag.as_str(), "1" | "on" | "true" | "mute");
                    let Some(slot) = sessions.iter_mut().find(|s| s.pid == pid) else {
                        return Err(DomainError::ValidationFailed(format!("沙箱混合器没有 pid={pid}")));
                    };
                    slot.mute = mute;
                } else {
                    return Err(DomainError::ValidationFailed(format!(
                        "未知音量混合器命令 '{c}'"
                    )));
                }
                let summary = crate::volume_mixer_format::format_mixer_summary(&sessions);
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }
        if setting_id == "system.display_topology" {
            if let SettingValue::String(cmd) = value {
                let c = cmd.trim();
                let lower = c.to_ascii_lowercase();
                let default_summary = concat!(
                    "displays (2): Sandbox Panel (",
                    r"\\.\DISPLAY1",
                    ") 2560x1600@165 pos=0,0 ori=0* || Sandbox HDMI (",
                    r"\\.\DISPLAY2",
                    ") 1920x1080@60 pos=2560,0 ori=0 ; hdr=target1 supported=false enabled=false"
                );
                if lower.is_empty() || lower == "refresh" || lower == "idle" || lower == "list" {
                    let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                    guard.values.insert(setting_id.to_string(), SettingValue::String(default_summary.into()));
                    self.persist(&guard)?;
                    return Ok(());
                }
                let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
                let current = match guard.values.get(setting_id) {
                    Some(SettingValue::String(s)) if s.starts_with("displays ") => s.clone(),
                    _ => default_summary.to_string(),
                };
                let parsed = crate::parse_display_topology_summary(&current);
                let mut monitors = parsed.monitors;
                if monitors.is_empty() {
                    monitors = crate::parse_display_topology_summary(default_summary).monitors;
                }
                crate::apply_topology_command_in_memory(&mut monitors, c)
                    .map_err(DomainError::ValidationFailed)?;
                let summary = crate::format_display_topology_summary(
                    &monitors,
                    if parsed.hdr_suffix.is_empty() { "hdr=target1 supported=false enabled=false" } else { parsed.hdr_suffix.as_str() },
                );
                guard.values.insert(setting_id.to_string(), SettingValue::String(summary));
                self.persist(&guard)?;
                return Ok(());
            }
        }


        let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        guard.values.insert(setting_id.to_string(), value.clone());
        guard.absent_values.remove(setting_id);
        self.persist(&guard)
    }

    fn value_exists(&self, setting_id: &str) -> Result<bool, DomainError> {
        let guard = self.state.read().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        Ok(!guard.absent_values.contains(setting_id))
    }

    fn delete_setting_value(&self, setting_id: &str) -> Result<(), DomainError> {
        let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        guard.absent_values.insert(setting_id.to_string());
        if let Some(def) = guard.defaults.get(setting_id).cloned() {
            guard.values.insert(setting_id.to_string(), def);
        }
        self.persist(&guard)
    }

    fn read_all_recoverable(
        &self,
        catalog: &SettingsCatalog,
    ) -> Result<BTreeMap<String, SettingValue>, DomainError> {
        let guard = self.state.read().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        let mut map = BTreeMap::new();
        for item in catalog.all() {
            if item.recoverable {
                let v = guard
                    .values
                    .get(&item.id)
                    .cloned()
                    .unwrap_or_else(|| item.default_value.clone());
                map.insert(item.id.clone(), v);
            }
        }
        Ok(map)
    }

    fn open_ms_settings_uri(&self, uri: &str) -> Result<String, DomainError> {
        if !uri.starts_with("ms-settings:") {
            return Err(DomainError::ValidationFailed(format!(
                "非法设置 URI（仅允许 ms-settings: 协议）: {}",
                uri
            )));
        }
        Ok(format!(
            "[Sandbox 模式] 在 Windows 11 上将通过 ShellExecuteW 安全打开 {}",
            uri
        ))
    }

    fn integration_status(&self) -> IntegrationStatus {
        let read_bool = |id: &str| -> bool {
            matches!(self.read_setting(id), Ok(SettingValue::Bool(true)))
        };
        IntegrationStatus {
            // Sandbox has no keyboard hook; report the simulated switch state only.
            win_i_hotkey_enabled: read_bool("integration.win_i_hotkey"),
            protocol_registered: read_bool("integration.protocol_handler"),
            start_menu_pinned: read_bool("integration.start_menu_pin"),
            taskbar_pinned: false,
            desktop_shortcut: false,
            auto_start_tray: read_bool("integration.auto_start_tray"),
            system_settings_intact: true,
            explanation_zh: "沙箱模拟：Win+I 接管开关只模拟状态，不会安装键盘钩子。在 Windows 桌面版中，开启后 Rudderset 通过可逆的低级键盘钩子拦截 Win+I 并显示自身窗口；绝不修改系统受保护的 SystemSettings.exe，随时可一键还原默认。".to_string(),
        }
    }

    fn system_overview(
        &self,
        snapshot_count: usize,
        last_snapshot_at: Option<DateTime<Utc>>,
    ) -> SystemOverview {
        let mut sys = System::new_all();
        sys.refresh_all();

        let total_mem_mb = sys.total_memory() / (1024 * 1024);
        let used_mem_mb = sys.used_memory() / (1024 * 1024);
        let mem_pct = if total_mem_mb > 0 {
            (used_mem_mb as f32 / total_mem_mb as f32) * 100.0
        } else {
            0.0
        };

        let cpu_brand = sys
            .cpus()
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Host CPU".to_string());

        let disks = Disks::new_with_refreshed_list()
            .iter()
            .take(6)
            .map(|d| {
                let total = d.total_space() as f64 / 1_073_741_824.0;
                let avail = d.available_space() as f64 / 1_073_741_824.0;
                let used_pct = if total > 0.0 {
                    (((total - avail) / total) * 100.0) as f32
                } else {
                    0.0
                };
                DiskInfo {
                    name: d.name().to_string_lossy().to_string(),
                    mount_point: d.mount_point().to_string_lossy().to_string(),
                    file_system: d.file_system().to_string_lossy().to_string(),
                    total_gb: (total * 10.0).round() / 10.0,
                    available_gb: (avail * 10.0).round() / 10.0,
                    used_percent: (used_pct * 10.0).round() / 10.0,
                }
            })
            .collect();

        let networks = Networks::new_with_refreshed_list()
            .iter()
            .take(6)
            .map(|(name, data)| NetworkInterfaceInfo {
                name: name.clone(),
                received_mb: ((data.total_received() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                transmitted_mb: ((data.total_transmitted() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                mac_address: data.mac_address().to_string(),
            })
            .collect();

        SystemOverview {
            hostname: System::host_name().unwrap_or_else(|| "linux-sandbox".into()),
            os_name: format!(
                "{} (Sandbox Simulation for Windows 11)",
                System::name().unwrap_or_else(|| "Linux".into())
            ),
            os_version: System::os_version().unwrap_or_else(|| "unknown".into()),
            kernel_version: System::kernel_version().unwrap_or_else(|| "unknown".into()),
            cpu_brand,
            cpu_cores: sys.physical_core_count().unwrap_or_else(|| sys.cpus().len()),
            cpu_threads: sys.cpus().len(),
            cpu_usage_percent: (sys.global_cpu_usage() * 10.0).round() / 10.0,
            memory_total_mb: total_mem_mb,
            memory_used_mb: used_mem_mb,
            memory_usage_percent: (mem_pct * 10.0).round() / 10.0,
            uptime_seconds: System::uptime(),
            provider_mode: ProviderMode::SandboxSimulation,
            is_elevated: false,
            disks,
            network_interfaces: networks,
            security_health: SecurityHealthSummary {
                defender_status: "实时保护已启用 (Sandbox 模拟)".into(),
                firewall_status: "域/专用/公用防火墙已开启 (Sandbox 模拟)".into(),
                uac_level: "默认安全桌面通知".into(),
                snapshot_count,
                last_snapshot_at,
            },
            integration_status: self.integration_status(),
        }
    }

    fn advanced_snapshot(&self) -> AdvancedSnapshot {
        let guard = self.state.read().ok();
        let startups = guard.as_ref().map(|g| g.startups.clone()).unwrap_or_default();
        let services = guard.as_ref().map(|g| g.services.clone()).unwrap_or_default();

        let mut sys = System::new_all();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        let mut processes: Vec<ProcessItem> = sys
            .processes()
            .iter()
            .map(|(pid, proc_info)| ProcessItem {
                pid: pid.as_u32(),
                name: proc_info.name().to_string_lossy().to_string(),
                cpu_percent: (proc_info.cpu_usage() * 10.0).round() / 10.0,
                memory_mb: ((proc_info.memory() as f64 / 1_048_576.0) * 10.0).round() / 10.0,
                status: format!("{:?}", proc_info.status()),
            })
            .collect();
        processes.sort_by(|a, b| b.memory_mb.partial_cmp(&a.memory_mb).unwrap_or(std::cmp::Ordering::Equal));
        processes.truncate(20);

        let apps = vec![
            InstalledAppItem {
                id: "app.chrome".into(),
                name: "Google Chrome".into(),
                publisher: "Google LLC".into(),
                version: "131.0.6778.205".into(),
                install_date: "2026-10-12".into(),
                size_mb: 612.4,
            },
            InstalledAppItem {
                id: "app.pwsh".into(),
                name: "PowerShell 7".into(),
                publisher: "Microsoft Corporation".into(),
                version: "7.4.6".into(),
                install_date: "2026-11-04".into(),
                size_mb: 248.0,
            },
            InstalledAppItem {
                id: "app.vscode".into(),
                name: "Visual Studio Code".into(),
                publisher: "Microsoft Corporation".into(),
                version: "1.96.2".into(),
                install_date: "2026-12-01".into(),
                size_mb: 425.8,
            },
            InstalledAppItem {
                id: "app.clash".into(),
                name: "Clash Verge Rev".into(),
                publisher: "Clash Verge".into(),
                version: "2.1.2".into(),
                install_date: "2026-12-10".into(),
                size_mb: 98.5,
            },
        ];

        let drivers = vec![
            DriverItem {
                name: "nvlddmkm.sys".into(),
                provider: "NVIDIA".into(),
                version: "32.0.15.6636".into(),
                class_name: "Display".into(),
                signed: true,
                signature_zh: "仿真数据".into(),
                status: "Running".into(),
            },
            DriverItem {
                name: "amdkmdag.sys".into(),
                provider: "Advanced Micro Devices, Inc.".into(),
                version: "31.0.24033.1003".into(),
                class_name: "Display".into(),
                signed: true,
                signature_zh: "仿真数据".into(),
                status: "Running".into(),
            },
            DriverItem {
                name: "Netwtw10.sys".into(),
                provider: "Intel Corporation".into(),
                version: "23.80.0.7".into(),
                class_name: "Net".into(),
                signed: true,
                signature_zh: "仿真数据".into(),
                status: "Running".into(),
            },
        ];

        AdvancedSnapshot {
            startups,
            services,
            processes,
            apps,
            drivers,
            provider_mode: ProviderMode::SandboxSimulation,
        }
    }

    fn set_startup_enabled(&self, id: &str, enabled: bool) -> Result<(), DomainError> {
        let mut guard = self.state.write().map_err(|_| DomainError::ProviderError("lock poisoned".into()))?;
        let item = guard
            .startups
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or_else(|| DomainError::SettingNotFound(id.to_string()))?;
        item.enabled = enabled;
        self.persist(&guard)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use new_settings_domain::SettingValue;
    use std::time::{SystemTime, UNIX_EPOCH};

    
    #[test]
    fn windows_update_check_lists_demo_items() {
        let dir = std::env::temp_dir().join(format!("rudderset-wu-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();
        provider
            .write_setting("update.windows_update_uri", &SettingValue::String("check".into()))
            .unwrap();
        let after = provider.read_setting("update.windows_update_uri").unwrap();
        let SettingValue::String(s) = after else { panic!("expected string") };
        assert!(s.contains("state=updates_available"), "{s}");
        assert!(s.contains("sandbox-wu-1"), "{s}");
        assert!(s.contains("count=2"), "{s}");
    }

    #[test]
    fn restore_create_command_is_accepted_and_placeholder_is_rejected() {
        let dir = std::env::temp_dir().join(format!("ns-restore-{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();
        provider
            .write_setting("system.system_restore", &SettingValue::String("create".into()))
            .unwrap();
        let after = provider.read_setting("system.system_restore").unwrap();
        assert!(matches!(after, SettingValue::String(s) if s.contains("Rudderset sandbox")));
        assert!(provider
            .write_setting(
                "system.system_restore",
                &SettingValue::String("executed_123".into())
            )
            .is_err());
        provider
            .write_setting("devices.device_manager", &SettingValue::String("refresh".into()))
            .unwrap();
        provider
            .write_setting(
                "devices.device_manager",
                &SettingValue::String("disable:SANDBOX/DEV/1".into()),
            )
            .unwrap();
        let devices = provider.read_setting("devices.device_manager").unwrap();
        assert!(matches!(devices, SettingValue::String(s) if s.contains("off|Sandbox Audio|SANDBOX/DEV/1")));
        assert!(provider
            .write_setting(
                "devices.device_manager",
                &SettingValue::String("executed_9".into())
            )
            .is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn disk_management_blocked_execute_is_rejected() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("rudderset-disk-gate-{nanos}"));
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();
        let err = provider
            .write_setting(
                "system.disk_management",
                &SettingValue::String("blocked_execute".into()),
            )
            .expect_err("blocked_execute must fail");
        let msg = err.to_string();
        assert!(
            msg.contains("拒绝") || msg.contains("分区") || msg.contains("格式化") || msg.contains("disk"),
            "unexpected error: {msg}"
        );
        provider
            .write_setting(
                "system.disk_management",
                &SettingValue::String("preview_format".into()),
            )
            .expect("preview_format must be allowed");
    }

    #[test]
    fn storage_spaces_blocked_mutate_is_rejected() {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("rudderset-spaces-gate-{nanos}"));
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();
        let err = provider
            .write_setting(
                "system.storage_spaces",
                &SettingValue::String("blocked_mutate".into()),
            )
            .expect_err("blocked_mutate must fail");
        let msg = err.to_string();
        assert!(
            msg.contains("存储空间") || msg.contains("拒绝"),
            "unexpected error: {msg}"
        );
        provider
            .write_setting("system.storage_spaces", &SettingValue::String("list".into()))
            .expect("list must be allowed");
        provider
            .write_setting("system.storage_spaces", &SettingValue::String("preview".into()))
            .expect("preview must be allowed");
    }

    #[test]
    fn in_app_replacements_017_work_in_sandbox() {
        let dir = std::env::temp_dir().join(format!(
            "rudderset-017-{}",
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let catalog = SettingsCatalog::new();
        let provider = SandboxProvider::new(&dir, &catalog).unwrap();

        // 1. Focus assist & Focus session auto-DND
        provider.write_setting("system.focus_assist", &SettingValue::String("off".into())).unwrap();
        provider.write_setting("system.focus_session_duration", &SettingValue::String("start:30".into())).unwrap();
        assert_eq!(provider.read_setting("system.focus_assist").unwrap(), SettingValue::String("priority".into()));
        let fs = provider.read_setting("system.focus_session_duration").unwrap();
        assert!(matches!(fs, SettingValue::String(ref s) if s.contains("active=1") && s.contains("duration=30")));
        provider.write_setting("system.focus_session_duration", &SettingValue::String("stop".into())).unwrap();
        assert_eq!(provider.read_setting("system.focus_assist").unwrap(), SettingValue::String("off".into()));

        // 2. Xbox networking check & fix
        provider.write_setting("gaming.xbox_networking", &SettingValue::String("check".into())).unwrap();
        assert!(matches!(provider.read_setting("gaming.xbox_networking").unwrap(), SettingValue::String(s) if s.contains("teredo=dormant")));
        provider.write_setting("gaming.xbox_networking", &SettingValue::String("fix".into())).unwrap();
        assert!(matches!(provider.read_setting("gaming.xbox_networking").unwrap(), SettingValue::String(s) if s.contains("teredo=qualified") && s.contains("nat=open")));

        // 3. Disk cleanup scan & clean
        provider.write_setting("advanced.cleanmgr", &SettingValue::String("scan".into())).unwrap();
        assert!(matches!(provider.read_setting("advanced.cleanmgr").unwrap(), SettingValue::String(s) if s.contains("categories=6")));
        provider.write_setting("advanced.cleanmgr", &SettingValue::String("clean:user_temp,recycle_bin".into())).unwrap();
        assert!(matches!(provider.read_setting("advanced.cleanmgr").unwrap(), SettingValue::String(s) if s.contains("freed_bytes=402653184")));

        // 4. Troubleshoot diagnose & repair
        provider.write_setting("system.troubleshoot", &SettingValue::String("diagnose:network".into())).unwrap();
        assert!(matches!(provider.read_setting("system.troubleshoot").unwrap(), SettingValue::String(s) if s.contains("pack=network; mode=diagnose")));
        provider.write_setting("system.troubleshoot", &SettingValue::String("repair:audio".into())).unwrap();
        assert!(matches!(provider.read_setting("system.troubleshoot").unwrap(), SettingValue::String(s) if s.contains("pack=audio; mode=repair")));

        // 5. Startup apps in-app toggle
        provider.write_setting("apps.startup_impact_view", &SettingValue::String("refresh".into())).unwrap();
        let st = provider.read_setting("apps.startup_impact_view").unwrap();
        assert!(matches!(st, SettingValue::String(ref s) if s.starts_with("startup_items: count=")));

        // 6. Fonts install & refuse system font uninstall
        provider.write_setting("personalization.fonts_installed", &SettingValue::String("install:C:\\Fonts\\MyCustom.ttf".into())).unwrap();
        assert!(matches!(provider.read_setting("personalization.fonts_installed").unwrap(), SettingValue::String(s) if s.contains("MyCustom (TrueType)|user|")));
        assert!(provider.write_setting("personalization.fonts_installed", &SettingValue::String("confirm_uninstall:Segoe UI (TrueType)".into())).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
