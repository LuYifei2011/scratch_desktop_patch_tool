/// Core patching / restore logic.
///
/// All heavy I/O runs here; callers pass a `log` callback that receives
/// human-readable progress messages so the GUI can display them.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::detect::AppType;
use crate::i18n::Strings;
use crate::{asar, SCRIPT_NAME, SCRIPT_URL};

// ---------------------------------------------------------------------------
// Public types
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Patch,
    Restore,
}

// ---------------------------------------------------------------------------
// Entry points
// ---------------------------------------------------------------------------

/// Patch the given `app.asar` file.
///
/// Steps:
///   1. Download the userscript from the CDN.
///   2. Prepend GM_addStyle shim (and TurboWarp flag if needed).
///   3. Back up the original `app.asar`.
///   4. Extract the asar to a temporary directory.
///   5. Copy the script into the correct location inside the extracted tree.
///   6. Inject a `<script>` tag into the target HTML file.
///   7. Repack the asar and replace the original.
///   8. Clean up.
pub fn patch(
    asar_path: &Path,
    app_type: AppType,
    s: &Strings,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    // 1. Download script
    log(s.step_downloading_script());
    let mut script = download_string(SCRIPT_URL).map_err(|e| e.to_string())?;
    log(&format!("  [{}]", s.ok_label()));

    // 2. Prepend shims
    let gm_add_style = r#"window.GM_addStyle = function (style) {
    var styleElement = document.createElement('style');
    styleElement.textContent = style;
    document.head.appendChild(styleElement);
};
"#;
    if !script.contains("window.GM_addStyle") {
        script = format!("{}{}", gm_add_style, script);
    }

    if app_type == AppType::TurboWarp && !script.contains("window.__SB2S_DESKTOP_TURBOWARP__") {
        script = format!("window.__SB2S_DESKTOP_TURBOWARP__ = true;\n{}", script);
    }

    // 3. Backup
    let backup_path = PathBuf::from(format!("{}.backup", asar_path.display()));
    if backup_path.exists() {
        log(s.step_backup_exists());
    } else {
        log(s.step_backup());
        fs::copy(asar_path, &backup_path).map_err(|e| e.to_string())?;
        log(&format!("  [{}] {}", s.ok_label(), backup_path.display()));
    }

    // 4. Extract
    log(s.step_extracting());
    let extract_dir = tempfile::TempDir::new().map_err(|e| e.to_string())?;
    asar::extract(asar_path, extract_dir.path()).map_err(|e| e.to_string())?;
    log(&format!("  [{}]", s.ok_label()));

    // 5. Copy script into extracted tree
    let (script_dir, html_file) = target_paths(extract_dir.path(), app_type);

    if !script_dir.exists() {
        return Err(format!(
            "{}: {}",
            s.err_target_dir_missing(),
            script_dir.display()
        ));
    }

    let script_dest = script_dir.join(SCRIPT_NAME);
    fs::write(&script_dest, script.as_bytes()).map_err(|e| e.to_string())?;

    // 6. Inject <script> tag
    log(s.step_modifying_html());
    inject_script_tag(&html_file, s).map_err(|e| e.to_string())?;
    log(&format!("  [{}]", s.ok_label()));

    // 7. Repack
    log(s.step_packing());
    let new_asar = PathBuf::from(format!("{}.new", asar_path.display()));
    asar::pack(extract_dir.path(), &new_asar).map_err(|e| e.to_string())?;

    fs::remove_file(asar_path).map_err(|e| e.to_string())?;
    fs::rename(&new_asar, asar_path).map_err(|e| e.to_string())?;
    log(&format!("  [{}]", s.ok_label()));

    // 8. Cleanup (TempDir auto-deletes on drop)
    log(s.step_cleanup());
    drop(extract_dir);
    log(&format!("  [{}]", s.ok_label()));

    Ok(())
}

/// Restore the given `app.asar` from its backup.
pub fn restore(asar_path: &Path, s: &Strings, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    let backup_path = PathBuf::from(format!("{}.backup", asar_path.display()));

    if !backup_path.exists() {
        return Err(s.err_no_backup().to_owned());
    }

    log(s.step_restoring());
    fs::remove_file(asar_path).map_err(|e| e.to_string())?;
    fs::copy(&backup_path, asar_path).map_err(|e| e.to_string())?;
    log(&format!("  [{}]", s.ok_label()));

    Ok(())
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Returns (`script_dir`, `html_file`) for the given app type, rooted at the
/// extracted asar directory.
fn target_paths(extracted: &Path, app_type: AppType) -> (PathBuf, PathBuf) {
    match app_type {
        AppType::Scratch => (
            extracted.to_path_buf(),
            extracted.join("index.html"),
        ),
        AppType::TurboWarp => {
            let gui_dir = extracted
                .join("dist-renderer-webpack")
                .join("editor")
                .join("gui");
            let html = gui_dir.join("gui.html");
            (gui_dir, html)
        }
    }
}

/// Insert `<script src="..."></script>` just before `</body>` in the HTML file.
fn inject_script_tag(html_file: &Path, s: &Strings) -> io::Result<()> {
    let content = fs::read_to_string(html_file)?;

    let script_tag = format!(r#"<script src="{}"></script>"#, SCRIPT_NAME);
    let injection = format!("{}</body>", script_tag);

    if content.contains(&injection) {
        // Already injected — nothing to do
        return Ok(());
    }

    if !content.contains("</body>") {
        return Err(io::Error::new(io::ErrorKind::InvalidData, s.err_html_no_body()));
    }

    // Replace any existing script tag referencing the same file, or just
    // insert before </body>.
    let old_pattern = format!(r#"<script src="{}"></script></body>"#, SCRIPT_NAME);
    let new_content = if content.contains(&old_pattern) {
        content.replace(&old_pattern, &injection)
    } else {
        content.replace("</body>", &injection)
    };

    fs::write(html_file, new_content.as_bytes())
}

/// Download a URL as a UTF-8 string using ureq.
fn download_string(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let resp = ureq::get(url).call()?;
    Ok(resp.into_string()?)
}
