/// egui/eframe-based GUI for the Scratch Desktop patch tool.
use std::sync::{Arc, Mutex};
use std::thread;

use crate::detect::{self, DetectedApp};
use crate::elevate;
use crate::i18n::{Language, Strings};
use crate::patcher::{self, Action};

// ---------------------------------------------------------------------------
// Worker message types
// ---------------------------------------------------------------------------

enum WorkerMsg {
    Log(String),
    Done(Result<(), String>),
}

// ---------------------------------------------------------------------------
// App state
// ---------------------------------------------------------------------------

#[derive(PartialEq)]
enum Phase {
    Ready,
    Working,
    Finished,
}

pub struct PatchApp {
    lang: Language,
    detected: Vec<DetectedApp>,
    selected_idx: usize, // index into `detected`
    action: Action,
    phase: Phase,
    log: Vec<String>,
    // Channel from the worker thread
    rx: Option<Arc<Mutex<std::sync::mpsc::Receiver<WorkerMsg>>>>,
}

impl PatchApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        load_cjk_fonts(&cc.egui_ctx);
        let detected = detect::detect_all();
        PatchApp {
            lang: Language::Chinese,
            detected,
            selected_idx: 0,
            action: Action::Patch,
            phase: Phase::Ready,
            log: Vec::new(),
            rx: None,
        }
    }
}

// ---------------------------------------------------------------------------
// Font loading (platform CJK fonts)
// ---------------------------------------------------------------------------

fn load_cjk_fonts(ctx: &egui::Context) {
    let font_paths = cjk_font_candidates();

    let mut fonts = egui::FontDefinitions::default();

    for path in &font_paths {
        if let Ok(data) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), egui::FontData::from_owned(data));
            // Insert CJK font as fallback for all families
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts
                    .families
                    .entry(family)
                    .or_default()
                    .push("cjk".to_owned());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
    // If no CJK font is found, the default fonts will be used.
    let _ = ctx;
}

/// Returns a list of candidate CJK font paths for the current platform.
fn cjk_font_candidates() -> Vec<&'static str> {
    let mut paths = Vec::new();

    #[cfg(target_os = "windows")]
    {
        paths.push("C:\\Windows\\Fonts\\msyh.ttc"); // Microsoft YaHei
        paths.push("C:\\Windows\\Fonts\\simsun.ttc"); // SimSun
    }

    #[cfg(target_os = "linux")]
    {
        paths.push("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc");
        paths.push("/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc");
        paths.push("/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc");
        paths.push("/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc");
        paths.push("/usr/share/fonts/truetype/wqy/wqy-microhei.ttc");
    }

    #[cfg(target_os = "macos")]
    {
        paths.push("/System/Library/Fonts/STHeiti Light.ttc");
        paths.push("/System/Library/Fonts/PingFang.ttc");
    }

    paths
}

// ---------------------------------------------------------------------------
// eframe::App implementation
// ---------------------------------------------------------------------------

impl eframe::App for PatchApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll worker messages — collect them first to avoid borrow conflicts
        let mut done = false;
        if let Some(rx_arc) = &self.rx {
            let msgs: Vec<WorkerMsg> = {
                let rx = rx_arc.lock().unwrap();
                let mut buf = Vec::new();
                loop {
                    match rx.try_recv() {
                        Ok(m) => buf.push(m),
                        Err(_) => break,
                    }
                }
                buf
            };
            for msg in msgs {
                match msg {
                    WorkerMsg::Log(line) => self.log.push(line),
                    WorkerMsg::Done(result) => {
                        let s = Strings::new(self.lang);
                        match result {
                            Ok(()) => {
                                let text = match self.action {
                                    Action::Patch => s.patch_complete(),
                                    Action::Restore => s.restore_complete(),
                                };
                                self.log.push(text.to_owned());
                            }
                            Err(e) => self.log.push(format!("ERROR: {}", e)),
                        }
                        done = true;
                        ctx.request_repaint();
                    }
                }
            }
        }
        if done {
            self.phase = Phase::Finished;
            self.rx = None;
        }

        let s = Strings::new(self.lang);

        egui::CentralPanel::default().show(ctx, |ui| {
            // ----- Top bar: title + language toggle -----
            ui.horizontal(|ui: &mut egui::Ui| {
                ui.heading(s.window_title());
                ui.with_layout(
                    egui::Layout::right_to_left(egui::Align::Center),
                    |ui: &mut egui::Ui| {
                        if ui.button(self.lang.button_label()).clicked() {
                            self.lang = self.lang.toggle();
                        }
                    },
                );
            });

            ui.label(s.app_description());
            ui.separator();

            // ----- Detection results -----
            ui.label(egui::RichText::new(s.select_target()).strong());

            // Always show all candidates with found/not-found status
            let candidate_names: &[(&str, &str)] =
                &[("Scratch 3", "scratch"), ("TurboWarp", "turbowarp")];

            for (name, _) in candidate_names {
                let found_app = self
                    .detected
                    .iter()
                    .enumerate()
                    .find(|(_, a)| a.name == *name);

                if let Some((i, app)) = found_app {
                    let label =
                        format!("[{}] {} — {}", s.found(), app.name, app.asar_path.display());
                    ui.radio_value(
                        &mut self.selected_idx,
                        i,
                        egui::RichText::new(label).color(egui::Color32::from_rgb(0, 160, 0)),
                    );
                } else {
                    ui.horizontal(|ui: &mut egui::Ui| {
                        ui.label(
                            egui::RichText::new(format!("[{}] {}", s.not_found(), name))
                                .color(egui::Color32::GRAY),
                        );
                        ui.label(
                            egui::RichText::new(s.not_found_hint())
                                .color(egui::Color32::GRAY)
                                .small(),
                        );
                    });
                }
            }

            if self.detected.is_empty() {
                ui.colored_label(egui::Color32::RED, s.no_app_found());
            }

            ui.separator();

            // ----- Action selector -----
            ui.label(egui::RichText::new(s.select_action()).strong());
            ui.horizontal(|ui: &mut egui::Ui| {
                ui.radio_value(&mut self.action, Action::Patch, s.patch());
                ui.radio_value(&mut self.action, Action::Restore, s.restore());
            });

            ui.separator();

            // ----- Execute button -----
            let can_execute = !self.detected.is_empty() && self.phase != Phase::Working;
            ui.add_enabled_ui(can_execute, |ui: &mut egui::Ui| {
                if ui
                    .button(egui::RichText::new(s.execute()).size(16.0))
                    .clicked()
                {
                    self.start_work(ctx);
                }
            });

            if self.phase == Phase::Working {
                ui.spinner();
                ui.label(s.working());
            }

            ui.separator();

            // ----- Log area -----
            ui.label(egui::RichText::new(s.log_label()).strong());
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .stick_to_bottom(true)
                .max_height(ui.available_height() - 80.0)
                .show(ui, |ui: &mut egui::Ui| {
                    for line in &self.log {
                        ui.monospace(line);
                    }
                });

            ui.separator();

            // ----- About section -----
            ui.horizontal_wrapped(|ui: &mut egui::Ui| {
                ui.label(egui::RichText::new(s.about_label()).strong());
                ui.label(" | ");
                ui.label(format!("{}: Lu Yifei", s.about_author()));
                ui.label(" | ");
                ui.hyperlink_to(
                    s.about_project_repo(),
                    "https://github.com/LuYifei2011/scratch_desktop_patch_tool",
                );
                ui.label(" | ");
                ui.hyperlink_to(
                    s.about_sb2s_repo(),
                    "https://github.com/LuYifei2011/scratchblocks-to-scratch",
                );
                ui.label(" | ");
                ui.label(format!("{}: MIT", s.about_license()));
            });
        });

        // Keep repainting while the worker is running
        if self.phase == Phase::Working {
            ctx.request_repaint();
        }
    }
}

impl PatchApp {
    fn start_work(&mut self, ctx: &egui::Context) {
        if self.detected.is_empty() {
            return;
        }

        let app = self.detected[self.selected_idx].clone();

        // Check write permissions; request elevation if needed
        if !elevate::can_write(&app.asar_path) {
            let s = Strings::new(self.lang);
            if elevate::request_elevation() {
                // Elevation requested — this process should exit,
                // a new elevated process will take over.
                std::process::exit(0);
            } else {
                self.log.push(s.err_no_permission().to_owned());
                return;
            }
        }

        self.phase = Phase::Working;
        self.log.clear();

        let action = self.action;
        let lang = self.lang;

        let (tx, rx) = std::sync::mpsc::channel::<WorkerMsg>();
        let rx_arc = Arc::new(Mutex::new(rx));
        self.rx = Some(rx_arc);

        let ctx_clone = ctx.clone();

        thread::spawn(move || {
            let s = Strings::new(lang);
            let mut log_fn = |msg: &str| {
                let _ = tx.send(WorkerMsg::Log(msg.to_owned()));
                ctx_clone.request_repaint();
            };

            let result = match action {
                Action::Patch => patcher::patch(&app.asar_path, app.app_type, &s, &mut log_fn),
                Action::Restore => patcher::restore(&app.asar_path, &s, &mut log_fn),
            };

            let _ = tx.send(WorkerMsg::Done(result));
            ctx_clone.request_repaint();
        });
    }
}
