use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=pulse.manifest");
    // Defer optional panels, file inspection and shell integration until first use.
    println!("cargo:rustc-link-lib=delayimp");
    for dll in [
        "shell32.dll",
        "ole32.dll",
        "combase.dll",
        "iphlpapi.dll",
        "comdlg32.dll",
        "rstrtmgr.dll",
        "pdh.dll",
        "wintrust.dll",
        "crypt32.dll",
        "bcrypt.dll",
        "version.dll",
    ] {
        println!("cargo:rustc-link-arg-bin=pulse=/DELAYLOAD:{dll}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sdk = PathBuf::from(env::var_os("ProgramFiles(x86)").unwrap()).join(r"Windows Kits\10\bin");
    let rc = fs::read_dir(sdk)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path().join("x64/rc.exe"))
        .filter(|p| p.is_file())
        .max()
        .unwrap_or_else(|| "rc.exe".into());
    let mut icon = vec![0, 0, 1, 0, 1, 0, 64, 64, 0, 0, 1, 0, 32, 0];
    for x in [
        40u32 + 64 * 64 * 4 + 512,
        22,
        40,
        64,
        128,
        0x200001,
        0,
        0,
        0,
        0,
        0,
        0,
    ] {
        icon.extend(x.to_le_bytes());
    }
    for y in (0i32..64).rev() {
        for x in 0i32..64 {
            let dx = (x - 32).abs().saturating_sub(17).max(0);
            let dy = (y - 32).abs().saturating_sub(17).max(0);
            let px = if dx * dx + dy * dy > 14 * 14 {
                [0, 0, 0, 0]
            } else if (13..22).contains(&x) && (30..48).contains(&y)
                || (27..36).contains(&x) && (15..48).contains(&y)
                || (41..50).contains(&x) && (23..48).contains(&y)
            {
                if x < 24 {
                    [184, 235, 99, 255]
                } else {
                    [253, 253, 249, 255]
                }
            } else {
                [94, 91, 7, 255]
            };
            icon.extend(px);
        }
    }
    icon.extend([0u8; 512]);
    fs::write(out.join("pulse.ico"), icon).unwrap();
    println!("cargo:rerun-if-changed=src/ui/launch.rc");
    println!("cargo:rerun-if-changed=src/ui/tree.rc");
    // Explorer and Pulse's own file inspector can distinguish portable builds
    // without starting them. Cargo supplies both numeric and text versions.
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    let description = if env::var_os("CARGO_FEATURE_STARTUP_TRACE").is_some() {
        "Pulse Task Manager (startup diagnostics)"
    } else {
        "Pulse Task Manager"
    };
    let info = format!(
        r#"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "FileDescription", "{description}\0"
            VALUE "FileVersion", "{version}\0"
            VALUE "InternalName", "Pulse\0"
            VALUE "OriginalFilename", "Pulse.exe\0"
            VALUE "ProductName", "Pulse\0"
            VALUE "ProductVersion", "{version}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );
    let controls = concat!(
        "101 ICON \"pulse.ico\"\n",
        include_str!("src/ui/launch.rc"),
        "\n",
        include_str!("src/ui/tree.rc")
    );
    fs::write(out.join("pulse.rc"), format!("{controls}\n{info}")).unwrap();
    assert!(Command::new(rc)
        .current_dir(&out)
        .args(["/nologo", "pulse.rc"])
        .status()
        .expect("Windows SDK resource compiler")
        .success());
    println!("cargo:rustc-link-arg={}", out.join("pulse.res").display());
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!(
        "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
        fs::canonicalize("pulse.manifest").unwrap().display()
    );
}
