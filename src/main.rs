// On Windows, hide the console window for this GUI application.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod app;
mod asar;
mod detect;
mod elevate;
mod i18n;
mod patcher;

const SCRIPT_URL: &str =
    "https://luyifei2011.github.io/scratchblocks-to-scratch/scratchblocks-to-scratch.user.js";
const SCRIPT_NAME: &str = "scratchblocks-to-scratch.user.js";

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Scratch Desktop Patch Tool")
            .with_inner_size([680.0, 540.0])
            .with_min_inner_size([480.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Scratch Desktop Patch Tool",
        options,
        Box::new(|cc| Ok(Box::new(app::PatchApp::new(cc)))),
    )
}
