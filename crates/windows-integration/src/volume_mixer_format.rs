//! Cross-platform helpers for the per-app volume mixer summary string.
//!
//! Format:
//! `mixer sessions=N ; session pid=1234 name=App vol=80 mute=0 || session pid=0 name=SystemSounds vol=100 mute=0`

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MixerSession {
    pub pid: u32,
    pub name: String,
    pub vol: u32,
    pub mute: bool,
}

pub fn format_mixer_summary(sessions: &[MixerSession]) -> String {
    if sessions.is_empty() {
        return "mixer sessions=0 ; session=(none)".into();
    }
    let body = sessions
        .iter()
        .map(|s| {
            format!(
                "session pid={} name={} vol={} mute={}",
                s.pid,
                sanitize_name(&s.name),
                s.vol.min(100),
                if s.mute { 1 } else { 0 }
            )
        })
        .collect::<Vec<_>>()
        .join(" || ");
    format!("mixer sessions={} ; {}", sessions.len(), body)
}

fn sanitize_name(name: &str) -> String {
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

pub fn parse_mixer_sessions(summary: &str) -> Vec<MixerSession> {
    let s = summary.trim();
    if !s.starts_with("mixer ") {
        return Vec::new();
    }
    let body = if let Some(idx) = s.find(" ; ") {
        &s[idx + 3..]
    } else {
        return Vec::new();
    };
    if body.trim() == "session=(none)" || body.trim().is_empty() {
        return Vec::new();
    }
    body.split("||")
        .filter_map(|row| parse_one_session(row.trim()))
        .collect()
}

fn parse_one_session(row: &str) -> Option<MixerSession> {
    if !row.starts_with("session ") {
        return None;
    }
    let mut pid: Option<u32> = None;
    let mut name = String::new();
    let mut vol: u32 = 100;
    let mut mute = false;
    for part in row.split_whitespace() {
        if let Some(v) = part.strip_prefix("pid=") {
            pid = v.parse().ok();
        } else if let Some(v) = part.strip_prefix("name=") {
            name = v.to_string();
        } else if let Some(v) = part.strip_prefix("vol=") {
            vol = v.parse().unwrap_or(100).min(100);
        } else if let Some(v) = part.strip_prefix("mute=") {
            mute = matches!(v, "1" | "true" | "on");
        }
    }
    let pid = pid?;
    if name.is_empty() {
        name = format!("pid:{pid}");
    }
    Some(MixerSession { pid, name, vol, mute })
}

pub fn find_session<'a>(sessions: &'a [MixerSession], pid: u32) -> Option<&'a MixerSession> {
    sessions.iter().find(|s| s.pid == pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_mixer_summary() {
        let sessions = vec![
            MixerSession {
                pid: 0,
                name: "SystemSounds".into(),
                vol: 100,
                mute: false,
            },
            MixerSession {
                pid: 4242,
                name: "chrome.exe".into(),
                vol: 55,
                mute: true,
            },
        ];
        let s = format_mixer_summary(&sessions);
        assert!(s.starts_with("mixer sessions=2"));
        let parsed = parse_mixer_sessions(&s);
        assert_eq!(parsed, sessions);
    }

    #[test]
    fn empty_mixer() {
        let s = format_mixer_summary(&[]);
        assert_eq!(s, "mixer sessions=0 ; session=(none)");
        assert!(parse_mixer_sessions(&s).is_empty());
    }

    #[test]
    fn find_by_pid() {
        let sessions = parse_mixer_sessions(
            "mixer sessions=1 ; session pid=7 name=Demo vol=40 mute=0",
        );
        assert_eq!(find_session(&sessions, 7).unwrap().vol, 40);
        assert!(find_session(&sessions, 1).is_none());
    }
}
