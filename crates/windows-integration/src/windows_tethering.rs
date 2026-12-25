//! Mobile hotspot via WinRT NetworkOperatorTetheringManager.
//! Start/stop with TetheringOperationalState readback. No fake registry toggles.

#![cfg_attr(not(windows), allow(dead_code))]

use new_settings_domain::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotspotState {
    Unknown,
    On,
    Off,
    InTransition,
}

impl HotspotState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::On => "on",
            Self::Off => "off",
            Self::InTransition => "in_transition",
        }
    }

    pub fn is_on(self) -> bool {
        matches!(self, Self::On)
    }
}

#[cfg(windows)]
mod win {
    use super::HotspotState;
    use new_settings_domain::DomainError;
    use windows::Networking::Connectivity::NetworkInformation;
    use windows::Networking::NetworkOperators::{
        NetworkOperatorTetheringManager, TetheringCapability, TetheringOperationalState,
        TetheringOperationStatus,
    };

    fn map_state(state: TetheringOperationalState) -> HotspotState {
        match state {
            TetheringOperationalState::On => HotspotState::On,
            TetheringOperationalState::Off => HotspotState::Off,
            TetheringOperationalState::InTransition => HotspotState::InTransition,
            _ => HotspotState::Unknown,
        }
    }

    fn capability_name(cap: TetheringCapability) -> &'static str {
        match cap {
            TetheringCapability::Enabled => "enabled",
            TetheringCapability::DisabledByGroupPolicy => "disabled_by_group_policy",
            TetheringCapability::DisabledByHardwareLimitation => "disabled_by_hardware",
            TetheringCapability::DisabledByOperator => "disabled_by_operator",
            TetheringCapability::DisabledBySku => "disabled_by_sku",
            TetheringCapability::DisabledByRequiredAppNotInstalled => "disabled_by_required_app",
            TetheringCapability::DisabledDueToUnknownCause => "disabled_unknown",
            TetheringCapability::DisabledBySystemCapability => "disabled_by_system_capability",
            _ => "unknown",
        }
    }

    fn manager() -> Result<(NetworkOperatorTetheringManager, TetheringCapability), DomainError> {
        let profile = NetworkInformation::GetInternetConnectionProfile().map_err(|e| {
            DomainError::ProviderError(format!(
                "无可用 Internet 连接配置（GetInternetConnectionProfile）: {e}"
            ))
        })?;
        let cap = NetworkOperatorTetheringManager::GetTetheringCapabilityFromConnectionProfile(&profile)
            .map_err(|e| {
                DomainError::ProviderError(format!(
                    "GetTetheringCapabilityFromConnectionProfile 失败: {e}"
                ))
            })?;
        if cap != TetheringCapability::Enabled {
            return Err(DomainError::OperationNotPermitted(
                "network.mobile_hotspot".into(),
                format!(
                    "移动热点能力不可用（{}）；硬件、策略或运营商可能禁用了共享",
                    capability_name(cap)
                ),
            ));
        }
        let mgr = NetworkOperatorTetheringManager::CreateFromConnectionProfile(&profile).map_err(
            |e| DomainError::ProviderError(format!("CreateFromConnectionProfile 失败: {e}")),
        )?;
        Ok((mgr, cap))
    }

    fn access_point_bits(mgr: &NetworkOperatorTetheringManager) -> String {
        match mgr.GetCurrentAccessPointConfiguration() {
            Ok(cfg) => {
                let ssid = cfg
                    .Ssid()
                    .ok()
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "(ssid?)".into());
                let has_pass = cfg
                    .Passphrase()
                    .ok()
                    .map(|p| !p.is_empty())
                    .unwrap_or(false);
                format!("ssid='{ssid}' passphrase_set={has_pass}")
            }
            Err(_) => "ssid=(unreadable)".into(),
        }
    }

    pub fn read_state() -> Result<(HotspotState, String), DomainError> {
        let (mgr, cap) = manager()?;
        let state = map_state(
            mgr.TetheringOperationalState()
                .map_err(|e| DomainError::ProviderError(format!("TetheringOperationalState: {e}")))?,
        );
        let clients = mgr.ClientCount().unwrap_or(0);
        let max_clients = mgr.MaxClientCount().unwrap_or(0);
        let ap = access_point_bits(&mgr);
        let summary = format!(
            "hotspot: state={} cap={} clients={}/{} {} source=NetworkOperatorTetheringManager",
            state.as_str(),
            capability_name(cap),
            clients,
            max_clients,
            ap
        );
        Ok((state, summary))
    }

    pub fn apply(on: bool) -> Result<String, DomainError> {
        let (mgr, _cap) = manager()?;
        let before = map_state(
            mgr.TetheringOperationalState()
                .map_err(|e| DomainError::ProviderError(format!("TetheringOperationalState: {e}")))?,
        );
        if before == HotspotState::InTransition {
            return Err(DomainError::ProviderError(
                "移动热点正在切换中，请稍后再试".into(),
            ));
        }
        if on && before.is_on() {
            let (_, summary) = read_state()?;
            return Ok(format!("ok; already_on; {summary}"));
        }
        if !on && before == HotspotState::Off {
            let (_, summary) = read_state()?;
            return Ok(format!("ok; already_off; {summary}"));
        }

        let op = if on {
            mgr.StartTetheringAsync()
                .map_err(|e| DomainError::ProviderError(format!("StartTetheringAsync: {e}")))?
        } else {
            mgr.StopTetheringAsync()
                .map_err(|e| DomainError::ProviderError(format!("StopTetheringAsync: {e}")))?
        };
        let result = op
            .get()
            .map_err(|e| DomainError::ProviderError(format!("tethering async get: {e}")))?;
        let status = result
            .Status()
            .map_err(|e| DomainError::ProviderError(format!("tethering Status: {e}")))?;
        if status != TetheringOperationStatus::Success {
            return Err(DomainError::ProviderError(format!(
                "移动热点操作未成功（TetheringOperationStatus={:?}）",
                status
            )));
        }

        // Brief settle + readback verify
        std::thread::sleep(std::time::Duration::from_millis(400));
        let (after, summary) = read_state()?;
        if on && !after.is_on() {
            return Err(DomainError::ProviderError(format!(
                "已请求开启移动热点，但回读状态为 {}；{summary}",
                after.as_str()
            )));
        }
        if !on && after.is_on() {
            return Err(DomainError::ProviderError(format!(
                "已请求关闭移动热点，但回读仍为开启；{summary}"
            )));
        }
        Ok(format!(
            "ok; verified={} before={} ; {summary}",
            after.as_str(),
            before.as_str()
        ))
    }

}

#[cfg(windows)]
pub fn hotspot_state() -> Result<HotspotState, DomainError> {
    Ok(win::read_state()?.0)
}

#[cfg(windows)]
pub fn hotspot_is_on() -> Result<bool, DomainError> {
    Ok(hotspot_state()?.is_on())
}

#[cfg(windows)]
pub fn hotspot_summary() -> String {
    match win::read_state() {
        Ok((_, s)) => s,
        Err(e) => format!("hotspot: unavailable err={e} ; source=NetworkOperatorTetheringManager"),
    }
}

#[cfg(windows)]
pub fn hotspot_apply(on: bool) -> Result<String, DomainError> {
    win::apply(on)
}

#[cfg(not(windows))]
pub fn hotspot_state() -> Result<HotspotState, DomainError> {
    Ok(HotspotState::Off)
}

#[cfg(not(windows))]
pub fn hotspot_is_on() -> Result<bool, DomainError> {
    Ok(false)
}

#[cfg(not(windows))]
pub fn hotspot_summary() -> String {
    "hotspot: state=off source=sandbox".into()
}

#[cfg(not(windows))]
pub fn hotspot_apply(on: bool) -> Result<String, DomainError> {
    Ok(format!(
        "ok; sandbox hotspot on={on} ; {}",
        hotspot_summary()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotspot_state_labels() {
        assert_eq!(HotspotState::On.as_str(), "on");
        assert!(HotspotState::On.is_on());
        assert!(!HotspotState::Off.is_on());
        assert!(!HotspotState::InTransition.is_on());
    }

    #[test]
    fn sandbox_summary_mentions_source() {
        let s = hotspot_summary();
        assert!(s.contains("hotspot:"), "{s}");
    }
}
