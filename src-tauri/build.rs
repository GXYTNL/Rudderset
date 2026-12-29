use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    // Recompile in a child process and discard its Cargo directives.
    // Tauri already emits the directive that links this same resource file.
    if env::var_os("RUDDERSET_RECOMPILE_WINDOWS_RESOURCE").is_some() {
        let rc_path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("resource.rc");
        embed_resource::compile_for_everything(&rc_path, embed_resource::NONE)
            .manifest_required()
            .expect("failed to compile Windows version resource");
        return;
    }
    tauri_build::try_build(
        tauri_build::Attributes::new().windows_attributes(tauri_build::WindowsAttributes::new()),
    )
    .expect("failed to run Tauri build script");

    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=tauri.conf.json");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=icons");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        complete_windows_version_info();
    }
}

// Tauri emits only a partial version resource and always writes a three-part
// FileVersion string. Replace just that resource, preserving Tauri's icon and
// application manifest, and recompile it under the same name for GNU and MSVC.
fn complete_windows_version_info() {
    let version = env!("CARGO_PKG_VERSION");
    let config: serde_json::Value = serde_json::from_str(
        &fs::read_to_string("tauri.conf.json").expect("failed to read tauri.conf.json"),
    )
    .expect("invalid tauri.conf.json");
    assert_eq!(
        config["version"].as_str(),
        Some(version),
        "tauri.conf.json version must match src-tauri/Cargo.toml"
    );

    let core = version.split(['-', '+']).next().unwrap();
    let parts: Vec<u16> = core
        .split('.')
        .map(|p| p.parse().expect("Windows version components must be 16-bit numbers"))
        .collect();
    assert_eq!(parts.len(), 3, "expected a major.minor.patch version");
    let file_version = format!("{}.{}.{}.0", parts[0], parts[1], parts[2]);
    let rc_version = format!("{}, {}, {}, 0", parts[0], parts[1], parts[2]);

    let rc_path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("resource.rc");
    let original = fs::read_to_string(&rc_path).expect("Tauri did not generate Windows resources");

    let start = original
        .find("1 VERSIONINFO\n")
        .expect("Tauri resource has no version information");
    // Tauri writes the application icon immediately after the version resource.
    let icon_start = original[start..]
        .lines()
        .scan(start, |offset, line| {
            let current = *offset;
            *offset += line.len() + 1;
            Some((current, line))
        })
        .find(|(_, line)| line.contains(" ICON \""))
        .map(|(offset, _)| offset)
        .expect("Tauri resource has no application icon");

    let fields = [
        ("CompanyName", "GXYTNL"),
        ("FileDescription", "Rudderset - Windows 11 Settings"),
        ("FileVersion", file_version.as_str()),
        ("InternalName", "Rudderset"),
        (
            "LegalCopyright",
            "Copyright (c) 2026 GXYTNL (MIT OR Apache-2.0)",
        ),
        ("OriginalFilename", "Rudderset.exe"),
        ("ProductName", "Rudderset"),
        ("ProductVersion", version),
    ];
    let mut values = String::new();
    for (name, value) in fields {
        let escaped = value.replace('\\', "\\\\").replace('"', "\"\"");
        values.push_str(&format!("VALUE \"{name}\", \"{escaped}\"\n"));
    }

    let replacement = format!(
        "1 VERSIONINFO\nFILEVERSION {rc_version}\nPRODUCTVERSION {rc_version}\nFILEOS 0x40004\nFILETYPE 0x1\nFILESUBTYPE 0x0\nFILEFLAGSMASK 0x3f\nFILEFLAGS 0x0\n{{\nBLOCK \"StringFileInfo\"\n{{\nBLOCK \"080404b0\"\n{{\n{values}}}\n}}\nBLOCK \"VarFileInfo\" {{\nVALUE \"Translation\", 0x804, 0x04b0\n}}\n}}\n"
    );
    let updated = format!(
        "{}{}{}",
        &original[..start],
        replacement,
        &original[icon_start..]
    );
    fs::write(&rc_path, updated).expect("failed to write Windows version resource");
    let status = std::process::Command::new(env::current_exe().unwrap())
        .env("RUDDERSET_RECOMPILE_WINDOWS_RESOURCE", "1")
        .stdout(std::process::Stdio::null())
        .status()
        .expect("failed to start Windows resource compilation");
    assert!(status.success(), "failed to compile Windows version resource");
}
