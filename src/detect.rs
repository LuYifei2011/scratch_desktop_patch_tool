/// Detect Scratch 3 and TurboWarp installations by looking for
/// `<AppFolder>\resources\app.asar` in the standard Windows install directories.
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
/// standard Windows installation roots.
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

/// Returns the set of base directories to search.
/// On Windows these are %LOCALAPPDATA%\Programs, %ProgramFiles%, and
/// %ProgramFiles(x86)%.  On other platforms an empty list is returned so
/// the tool compiles and the "nothing found" code-path is exercised.
fn install_bases() -> Vec<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let mut bases: Vec<PathBuf> = Vec::new();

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

        bases
    }

    #[cfg(not(target_os = "windows"))]
    {
        vec![]
    }
}
