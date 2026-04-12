/// Detect Scratch 3 and TurboWarp installations by looking for
/// `<AppFolder>/resources/app.asar` in platform-specific install directories.
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct DetectedApp {
    pub name: &'static str,
    pub asar_path: PathBuf,
    pub app_type: AppType,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AppType {
    Scratch,
    TurboWarp,
}

/// Scan well-known installation roots for app.asar files.
pub fn detect_all() -> Vec<DetectedApp> {
    let mut found = Vec::new();

    let candidates: &[(&'static str, &[&str], AppType)] = &[
        ("Scratch 3", &["Scratch 3"], AppType::Scratch),
        ("TurboWarp", &["TurboWarp"], AppType::TurboWarp),
    ];

    for (name, folder_names, app_type) in candidates {
        if let Some(path) = find_asar(folder_names) {
            found.push(DetectedApp {
                name,
                asar_path: path,
                app_type: *app_type,
            });
        }
    }

    found
}

/// Return the path to `app.asar` for the first matching folder found in the
/// platform-specific installation roots.
fn find_asar(folder_names: &[&str]) -> Option<PathBuf> {
    let bases = install_bases();
    for base in &bases {
        for name in folder_names {
            let asar = base.join(name).join("resources").join("app.asar");
            if asar.exists() {
                return Some(asar);
            }
        }
    }
    None
}

/// Returns the set of base directories to search, depending on the platform.
fn install_bases() -> Vec<PathBuf> {
    let mut bases: Vec<PathBuf> = Vec::new();

    #[cfg(target_os = "windows")]
    {
        // Current-user NSIS/Squirrel install
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            bases.push(PathBuf::from(local_app_data).join("Programs"));
        }

        // All-users 64-bit
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            bases.push(PathBuf::from(pf));
        }

        // All-users 32-bit
        if let Some(pf86) = std::env::var_os("ProgramFiles(x86)") {
            bases.push(PathBuf::from(pf86));
        }
    }

    #[cfg(target_os = "linux")]
    {
        // User-level installs
        if let Some(home) = std::env::var_os("HOME") {
            let home = PathBuf::from(home);
            // Snap installs: ~/snap/<app>/current
            bases.push(home.join("snap"));
            // Flatpak user installs
            bases.push(
                home.join(".local")
                    .join("share")
                    .join("flatpak")
                    .join("app"),
            );
            // AppImage or deb user installs
            bases.push(home.join(".local").join("lib"));
            bases.push(home.join(".local").join("share"));
        }

        // System-level installs
        bases.push(PathBuf::from("/opt"));
        bases.push(PathBuf::from("/usr/lib"));
        bases.push(PathBuf::from("/usr/share"));
        bases.push(PathBuf::from("/usr/local/lib"));
        // Snap system installs
        bases.push(PathBuf::from("/snap"));
        // Flatpak system installs
        bases.push(PathBuf::from("/var/lib/flatpak/app"));
    }

    #[cfg(target_os = "macos")]
    {
        bases.push(PathBuf::from("/Applications"));
        if let Some(home) = std::env::var_os("HOME") {
            bases.push(PathBuf::from(home).join("Applications"));
        }
    }

    bases
}
