//! egui wizard ported from Installer.ps1 (WinForms).
//!
//! Steps: game folder, action (install/update or restore), options,
//! review, done. Files the installer replaces go to `<bin>\UnlockDE-backup`.

use crate::{core, watcher};
use eframe::egui::{self, Align2, Color32, FontId, RichText, Sense, Stroke, Vec2};
use std::path::PathBuf;

// Neon coastal-night palette

const BG: Color32 = Color32::from_rgb(7, 9, 24);
const PANEL: Color32 = Color32::from_rgb(15, 20, 42);
const CARD: Color32 = Color32::from_rgb(26, 31, 58);
const BORDER: Color32 = Color32::from_rgb(66, 69, 112);

const VIOLET: Color32 = Color32::from_rgb(255, 91, 178);
const CYAN: Color32 = Color32::from_rgb(88, 235, 239);
const GREEN: Color32 = Color32::from_rgb(112, 238, 195);
const AMBER: Color32 = Color32::from_rgb(255, 186, 111);
const DANGER: Color32 = Color32::from_rgb(248, 113, 113); // #f87171

const INK: Color32 = Color32::from_rgb(255, 243, 250);
const MUTED: Color32 = Color32::from_rgb(195, 186, 211);
const FAINT: Color32 = Color32::from_rgb(145, 137, 163);

const RADIUS: f32 = 10.0;
const CARD_RADIUS: f32 = 8.0;

const STEP_FOLDER: usize = 0;
const STEP_ACTION: usize = 1;
const STEP_OPTIONS: usize = 2;
const STEP_REVIEW: usize = 3;
const STEP_DONE: usize = 4;

const STEPS: [(&str, &str); 5] = [
    ("Game folder", "Pick the game folder or its bin folder."),
    ("Action", "Install, update or restore."),
    ("Options", "Controller, watcher and folder memory."),
    ("Review", "See what will change."),
    ("Done", "See every changed file."),
];

const PICKER_TITLE: &str =
    "Select your game folder or its bin folder (containing larp.exe), or the folder containing MiniXS.exe.";

#[derive(Clone, Copy, PartialEq)]
enum Action {
    Install,
    Restore,
}

struct Modal {
    title: String,
    body: String,
}

struct Outcome {
    ok: bool,
    lines: Vec<String>,
    backup_dir: PathBuf,
}

pub struct InstallerApp {
    step: usize,
    bin: Option<PathBuf>,
    modal: Option<Modal>,
    exe_name: Option<String>,
    runner: core::RunnerKind,
    larp_state: core::LarpExeState,
    minixs_state: core::MiniXsExeState,
    state: core::InstallState,
    /// The recorded install is no longer complete (game files changed).
    repair: bool,
    /// The game exe needs a patch that this version cannot apply.
    patch_error: Option<String>,
    controller_files: bool,
    legacy_count: usize,
    watched: bool,
    action: Action,
    with_controller: bool,
    with_watcher: bool,
    remember: bool,
    outcome: Option<Outcome>,
}

impl InstallerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = PANEL;
        visuals.window_fill = CARD;
        visuals.extreme_bg_color = BG;
        visuals.override_text_color = Some(INK);
        visuals.window_rounding = RADIUS.into();
        visuals.window_stroke = Stroke::new(1.0_f32, BORDER);
        visuals.window_shadow = egui::Shadow::NONE;
        visuals.selection.bg_fill = Color32::from_rgb(112, 48, 111);
        visuals.hyperlink_color = CYAN;
        cc.egui_ctx.set_visuals(visuals);

        let mut app = InstallerApp {
            step: STEP_FOLDER,
            bin: None,
            modal: None,
            exe_name: None,
            runner: core::RunnerKind::Unknown,
            larp_state: core::LarpExeState::NoExe,
            minixs_state: core::MiniXsExeState::Unpatched,
            state: core::InstallState::NotInstalled,
            repair: false,
            patch_error: None,
            controller_files: false,
            legacy_count: 0,
            watched: false,
            action: Action::Install,
            with_controller: false,
            with_watcher: false,
            remember: true,
            outcome: None,
        };
        // Only a folder that the user chose to remember is filled in.
        if let Some(saved) = core::load_saved_game_bin() {
            app.choose_bin(saved);
        }
        app
    }

    /// Select a game folder and set the options to what it has now.
    fn choose_bin(&mut self, bin: PathBuf) {
        self.bin = Some(bin);
        self.refresh();
        let manifest = self.bin.as_deref().and_then(core::read_manifest);
        self.with_controller = match manifest {
            Some(m) => m.controller,
            None => self.controller_files,
        };
        self.with_watcher = self.watched;
        self.action = Action::Install;
        self.outcome = None;
    }

    fn refresh(&mut self) {
        let Some(path) = self.bin.clone() else {
            return;
        };
        self.exe_name = core::detected_exe_name(&path);
        self.runner = core::classify_runner(&path);
        self.larp_state = core::larp_exe_state(&path);
        self.minixs_state = core::minixs_exe_state(&path);
        self.state = core::install_state(&path);
        self.repair = core::needs_repair(&path);
        self.patch_error = core::exe_patch_error(&path);
        self.controller_files = core::has_controller_files(&path);
        self.legacy_count = core::legacy_backups(&path).len();
        self.watched = watcher::is_watched(&path);
    }

    fn status_text(&self) -> &'static str {
        match self.runner {
            core::RunnerKind::Gimzzy => "Gimzzy runner (supported)",
            core::RunnerKind::LarpCity => match self.larp_state {
                core::LarpExeState::Patched => "LarpCity runner: larp.exe already patched",
                core::LarpExeState::Unpatched => "LarpCity runner: will patch larp.exe",
                core::LarpExeState::Other => {
                    "LarpCity runner: will patch larp.exe (unrecognised build)"
                }
                core::LarpExeState::NoExe => "LarpCity runner (exe patch unavailable)",
            },
            core::RunnerKind::Vodka => "Vodka runner: will patch vodka.exe",
            core::RunnerKind::MiniXs => match self.minixs_state {
                core::MiniXsExeState::Patched => "MiniXS/MiniVI runner: exe already patched",
                core::MiniXsExeState::Unpatched => "MiniXS/MiniVI runner: will patch exe",
                _ => "MiniXS/MiniVI runner (exe patch unavailable)",
            },
            core::RunnerKind::Unknown => match self.larp_state {
                core::LarpExeState::Patched => "LarpCity-style build: larp.exe patched",
                core::LarpExeState::Unpatched => "LarpCity-style build: will patch larp.exe",
                _ => "Unrecognised build",
            },
        }
    }

    fn state_line(&self) -> (String, Color32) {
        if let (Some(e), core::InstallState::Current) = (&self.patch_error, self.state) {
            return (
                format!("Installed, but this game build is not supported, so the exe is not patched. {e}"),
                DANGER,
            );
        }
        match self.state {
            core::InstallState::NotInstalled => ("Not installed yet.".to_string(), MUTED),
            core::InstallState::Current if self.repair => (
                "Installed by this version, but game files changed since (for example after a game or launcher update). Choose Update to patch again.".to_string(),
                AMBER,
            ),
            core::InstallState::Current => ("Installed by this version.".to_string(), GREEN),
            core::InstallState::Older => (
                "Installed by an older version. Update moves its old backups into one folder and replaces the old patches.".to_string(),
                AMBER,
            ),
        }
    }

    /// Main button text on the review step.
    fn action_label(&self) -> &'static str {
        match (self.action, self.state) {
            (Action::Restore, _) => "Restore",
            (Action::Install, core::InstallState::NotInstalled) => "Install",
            (Action::Install, _) => "Update",
        }
    }

    fn next_step(&self) -> usize {
        match self.step {
            STEP_FOLDER => STEP_ACTION,
            STEP_ACTION if self.action == Action::Restore => STEP_REVIEW,
            STEP_ACTION => STEP_OPTIONS,
            _ => STEP_REVIEW,
        }
    }

    fn previous_step(&self) -> usize {
        match self.step {
            STEP_REVIEW if self.action == Action::Restore => STEP_ACTION,
            STEP_DONE => STEP_FOLDER,
            step => step.saturating_sub(1),
        }
    }

    fn draw_sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("sidebar")
            .exact_width(270.0)
            .frame(
                egui::Frame::default()
                    .fill(Color32::from_rgb(20, 20, 47))
                    .inner_margin(egui::Margin::symmetric(22.0, 28.0)),
            )
            .show(ctx, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(226.0);
                    // Brand
                    ui.label(
                    RichText::new("VICE CITY / ULTIMATE")
                            .size(11.6)
                            .strong()
                            .color(VIOLET),
                    );
                    ui.label(
                        RichText::new("Unlocker")
                            .size(30.2)
                            .strong()
                            .color(INK),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Ultimate Edition + Vintage Vice City Pack.")
                            .size(13.3)
                            .color(MUTED),
                    );
                    ui.add_space(20.0);
                    ui.separator();
                    ui.add_space(20.0);

                    // Steps: vertical, earlier ones can be clicked
                    ui.label(
                        RichText::new("Setup")
                            .size(11.6)
                            .strong()
                            .color(MUTED),
                    );
                    ui.add_space(8.0);
                    for (i, (title, desc)) in STEPS.iter().enumerate() {
                        let current = i == self.step;
                        let done = i < self.step;

                        let fill = if current { CARD } else { Color32::TRANSPARENT };
                        let stroke = if current {
                            Stroke::new(1.0_f32, BORDER)
                        } else {
                            Stroke::NONE
                        };

                        let resp = egui::Frame::default()
                            .fill(fill)
                            .stroke(stroke)
                            .rounding(CARD_RADIUS)
                            .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                            .show(ui, |ui| {
                                ui.horizontal_top(|ui| {
                                    let (rect, _) =
                                        ui.allocate_exact_size(Vec2::new(30.0, 30.0), Sense::hover());
                                    let painter = ui.painter();
                                    let center = rect.center();
                                    if current {
                                        painter.circle_filled(center, 13.0, VIOLET);
                                    } else if done {
                                        painter.circle_filled(center, 13.0, GREEN);
                                    } else {
                                        painter.circle_stroke(center, 13.0, Stroke::new(2.0_f32, BORDER));
                                    }
                                    painter.text(
                                        center,
                                        Align2::CENTER_CENTER,
                                        (i + 1).to_string(),
                                        FontId::proportional(15.0),
                                        if current || done { Color32::WHITE } else { FAINT },
                                    );

                                    ui.add_space(10.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(*title)
                                                .size(15.1)
                                                .strong()
                                                .color(if current { VIOLET } else if done { GREEN } else { MUTED }),
                                        );
                                        ui.label(
                                            RichText::new(*desc).size(12.2).color(FAINT),
                                        );
                                    });
                                });
                            })
                            .response;

                        let skipped = i == STEP_OPTIONS && self.action == Action::Restore;
                        if resp.clicked() && i < self.step && self.step != STEP_DONE && !skipped {
                            self.step = i;
                        }
                        if i + 1 < STEPS.len() {
                            ui.add_space(10.0);
                        }
                    }

                    ui.add_space(20.0);

                    // Safe by design
                    egui::Frame::default()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0_f32, BORDER))
                        .rounding(CARD_RADIUS)
                        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Safe by design")
                                    .size(12.8)
                                    .strong()
                                    .color(VIOLET),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new("Replaced game files go to UnlockDE-backup in the game folder. Restore puts them back. Your play.cmd is never touched.")
                                    .size(12.2)
                                    .color(MUTED),
                            );
                        });

                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(format!("Installer v{}", env!("CARGO_PKG_VERSION")))
                            .size(11.6)
                            .color(FAINT),
                    );
                });
            });
    }

    fn draw_content(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(BG)
                    .inner_margin(egui::Margin::symmetric(32.0, 24.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.set_max_width(760.0);

                        // Hero banner: the neon sunset palette from the supplied mockup.
                        let hero_width = ui.available_width();
                        let (hero_rect, _) =
                            ui.allocate_exact_size(Vec2::new(hero_width, 162.0), Sense::hover());
                        let painter = ui.painter();
                        painter.rect_filled(hero_rect, 16.0, Color32::from_rgb(50, 29, 61));
                        painter.rect_stroke(
                            hero_rect,
                            16.0,
                            Stroke::new(1.0_f32, Color32::from_rgb(112, 78, 115)),
                        );
                        let art_center = egui::pos2(
                            hero_rect.right() - hero_rect.height() * 0.63,
                            hero_rect.center().y + 3.0,
                        );
                        let sun_radius = 51.0_f32.min(hero_rect.height() * 0.37);
                        painter.circle_filled(
                            art_center,
                            sun_radius,
                            Color32::from_rgb(255, 157, 145),
                        );
                        painter.circle_filled(
                            egui::pos2(art_center.x - 10.0, art_center.y - 14.0),
                            sun_radius * 0.77,
                            Color32::from_rgb(255, 190, 132),
                        );
                        for (offset, half_width) in
                            [(7.0_f32, 40.0_f32), (15.0, 34.0), (23.0, 28.0)]
                        {
                            painter.line_segment(
                                [
                                    egui::pos2(art_center.x - half_width, art_center.y + offset),
                                    egui::pos2(art_center.x + half_width, art_center.y + offset),
                                ],
                                Stroke::new(3.0_f32, Color32::from_rgb(100, 42, 91)),
                            );
                        }
                        let skyline = [
                            (0.00, 0.59),
                            (0.12, 0.59),
                            (0.12, 0.39),
                            (0.24, 0.39),
                            (0.24, 0.55),
                            (0.39, 0.55),
                            (0.39, 0.31),
                            (0.53, 0.31),
                            (0.53, 0.53),
                            (0.68, 0.53),
                            (0.68, 0.24),
                            (0.82, 0.24),
                            (0.82, 0.48),
                            (1.00, 0.48),
                        ];
                        let baseline = hero_rect.bottom() - 13.0;
                        let skyline_points: Vec<egui::Pos2> = skyline
                            .iter()
                            .map(|(x, y)| {
                                egui::pos2(art_center.x - 82.0 + x * 164.0, baseline - y * 48.0)
                            })
                            .chain([
                                egui::pos2(art_center.x + 82.0, baseline),
                                egui::pos2(art_center.x - 82.0, baseline),
                            ])
                            .collect();
                        painter.add(egui::Shape::convex_polygon(
                            skyline_points,
                            Color32::from_rgb(37, 27, 55),
                            Stroke::NONE,
                        ));
                        ui.allocate_new_ui(
                            egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(
                                hero_rect.min + Vec2::new(22.0, 17.0),
                                egui::pos2(art_center.x - 84.0, hero_rect.bottom() - 12.0),
                            )),
                            |ui| {
                                ui.label(
                                    RichText::new("VICE CITY // AFTER DARK")
                                        .size(11.6)
                                        .strong()
                                        .color(CYAN),
                                );
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new("VICE CITY").size(31.3).strong().color(VIOLET),
                                );
                                ui.add_space(5.0);
                                ui.label(
                                    RichText::new(self.status_text())
                                        .size(12.8)
                                        .strong()
                                        .color(VIOLET),
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new("ULTIMATE EDITION  /  VINTAGE PACK")
                                        .size(13.3)
                                        .color(MUTED),
                                );
                            },
                        );
                        ui.add_space(18.0);

                        ui.label(
                            RichText::new("SETUP PROGRESS")
                                .size(11.6)
                                .strong()
                                .color(MUTED),
                        );
                        ui.add_space(7.0);
                        let step_w = ui.available_width() / STEPS.len() as f32;
                        ui.horizontal(|ui| {
                            for i in 0..STEPS.len() {
                                let current = i == self.step;
                                let done = i < self.step;
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::new(step_w, 4.0), Sense::hover());
                                let color = if done {
                                    GREEN
                                } else if current {
                                    VIOLET
                                } else {
                                    BORDER
                                };
                                ui.painter().rect_filled(rect, 2.0, color);
                            }
                        });
                        ui.add_space(20.0);

                        egui::Frame::default()
                            .fill(CARD)
                            .stroke(Stroke::new(1.0_f32, BORDER))
                            .rounding(CARD_RADIUS)
                            .inner_margin(egui::Margin::symmetric(24.0, 20.0))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(format!("0{} / {}", self.step + 1, STEPS.len()))
                                        .size(11.6)
                                        .strong()
                                        .color(CYAN),
                                );
                                ui.add_space(8.0);
                                match self.step {
                                    STEP_FOLDER => self.draw_step_folder(ui),
                                    STEP_ACTION => self.draw_step_action(ui),
                                    STEP_OPTIONS => self.draw_step_options(ui),
                                    STEP_REVIEW => self.draw_step_review(ui),
                                    _ => self.draw_step_done(ui),
                                }
                            });

                        ui.add_space(20.0);
                        self.draw_navigation(ui);
                    });
                });
            });
    }

    fn draw_navigation(&mut self, ui: &mut egui::Ui) {
        let valid = self
            .bin
            .as_deref()
            .is_some_and(|b| core::get_game_bin(b).is_ok());
        let (main_label, enabled) = match self.step {
            STEP_REVIEW => (self.action_label(), valid),
            STEP_DONE => ("Close", true),
            _ => ("Continue", valid),
        };
        let back_label = if self.step == STEP_DONE {
            "Start over"
        } else {
            "Back"
        };
        let mut back_clicked = false;
        let mut main_clicked = false;
        ui.horizontal(|ui| {
            if self.step > STEP_FOLDER
                && ui
                    .add(secondary_button(back_label, Vec2::new(120.0, 40.0)))
                    .clicked()
            {
                back_clicked = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(enabled, primary_button(main_label, Vec2::new(200.0, 40.0)))
                    .clicked()
                {
                    main_clicked = true;
                }
            });
        });
        if back_clicked {
            self.step = self.previous_step();
            if self.step == STEP_FOLDER {
                self.outcome = None;
            }
        }
        if main_clicked {
            match self.step {
                STEP_REVIEW => self.run_action(),
                STEP_DONE => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
                _ => self.step = self.next_step(),
            }
        }
    }

    fn heading(ui: &mut egui::Ui, title: &str, intro: &str) {
        ui.label(RichText::new(title).size(17.4).strong().color(INK));
        ui.add_space(4.0);
        ui.label(RichText::new(intro).size(13.9).color(MUTED));
        ui.add_space(16.0);
    }

    fn note(ui: &mut egui::Ui, text: &str) {
        ui.indent("note", |ui| {
            ui.label(RichText::new(text).size(13.3).color(MUTED));
        });
        ui.add_space(10.0);
    }

    fn draw_step_folder(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Game folder",
            "Pick your game folder or its bin folder, for example ...\\Larp or ...\\Larp\\bin. MiniXS: pick the folder containing MiniXS.exe.",
        );
        let shown = self
            .bin
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| "No folder selected".to_string());
        egui::Frame::default()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .rounding(6.0)
            .inner_margin(egui::Margin::symmetric(14.0, 12.0))
            .show(ui, |ui| {
                ui.label(RichText::new(shown).size(13.9).monospace().color(INK));
            });
        ui.add_space(16.0);
        if ui
            .add(secondary_button("Browse...", Vec2::new(120.0, 40.0)))
            .clicked()
        {
            if let Some(folder) = self.pick_folder() {
                match core::get_game_bin(&folder) {
                    Ok(bin) => self.choose_bin(bin),
                    Err(e) => {
                        self.modal = Some(Modal {
                            title: "Invalid folder".to_string(),
                            body: e,
                        })
                    }
                }
            }
        }
        if self.bin.is_some() {
            ui.add_space(12.0);
            let exe = self
                .exe_name
                .clone()
                .unwrap_or_else(|| "no game executable".to_string());
            ui.label(
                RichText::new(format!("Detected {exe}. {}.", self.status_text()))
                    .size(13.9)
                    .color(if self.runner == core::RunnerKind::Unknown {
                        MUTED
                    } else {
                        GREEN
                    }),
            );
            let (text, color) = self.state_line();
            ui.add_space(4.0);
            ui.label(RichText::new(text).size(13.9).color(color));
        }
    }

    fn draw_step_action(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "What do you want to do?",
            "You can check every change on the review step first.",
        );
        let install_title = match self.state {
            core::InstallState::NotInstalled => "Install",
            core::InstallState::Current if self.repair => "Update: patch again after a game update",
            core::InstallState::Current => "Update: install again with other options",
            core::InstallState::Older => "Update from an older version",
        };
        ui.radio_value(
            &mut self.action,
            Action::Install,
            RichText::new(install_title).size(15.1).color(INK),
        );
        Self::note(
            ui,
            "Installs the unlocker DLL and patches the game exe where the runner needs it. Files from the game that are replaced are moved to UnlockDE-backup\\original in the game folder.",
        );
        let can_restore = self.state != core::InstallState::NotInstalled;
        let restore = egui::RadioButton::new(
            self.action == Action::Restore,
            RichText::new("Restore the original game files")
                .size(15.1)
                .color(INK),
        );
        if ui.add_enabled(can_restore, restore).clicked() {
            self.action = Action::Restore;
        }
        Self::note(
            ui,
            if can_restore {
                "Puts back the files from UnlockDE-backup\\original, removes the files of this installer and turns off the watcher for this folder."
            } else {
                "Not available: this folder has no install of this unlocker."
            },
        );
    }

    fn draw_step_options(&mut self, ui: &mut egui::Ui) {
        Self::heading(
            ui,
            "Options",
            "Change these at any time: run the installer again and choose Update.",
        );
        ui.checkbox(
            &mut self.with_controller,
            RichText::new("Controller support for non-Xbox controllers")
                .size(15.1)
                .color(INK),
        );
        Self::note(
            ui,
            "Installs the controller proxy as xinput1_4.dll, the unlocker as unlocker_original.dll and a slot file (joystick 0). Turn it off to remove these files again.",
        );
        ui.checkbox(
            &mut self.with_watcher,
            RichText::new("Watcher: patch again after a Vodka or other launcher update")
                .size(15.1)
                .color(INK),
        );
        Self::note(
            ui,
            "Runs in the tray and starts at login. Every 30 seconds it checks this folder. When an update replaced the game exe or the DLL, it installs again with these options. If a launcher keeps undoing the patch, the watcher pauses.",
        );
        ui.checkbox(
            &mut self.remember,
            RichText::new("Remember this game folder")
                .size(15.1)
                .color(INK),
        );
        Self::note(
            ui,
            "Saved in %APPDATA%\\UnlockDE, so the next start opens with this folder.",
        );
    }

    fn plan_lines(&self) -> Vec<String> {
        let bin = self
            .bin
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let backup = format!("{bin}\\{}", core::BACKUP_DIR);
        let mut lines = Vec::new();
        if self.legacy_count > 0 {
            lines.push(format!(
                "Move {} old backup files from the game folder into {backup}",
                self.legacy_count
            ));
        }
        if self.action == Action::Restore {
            lines.push(format!(
                "Put back the game's original files from {backup}\\original"
            ));
            lines.push(
                "Remove xinput1_4.dll, unlocker_original.dll and gimzzy_controller_slot.txt where this installer wrote them"
                    .to_string(),
            );
            if self.watched {
                lines.push("Watcher: off for this folder".to_string());
            }
            return lines;
        }
        if self.with_controller {
            lines.push("xinput1_4.dll: controller proxy".to_string());
            lines.push("unlocker_original.dll: unlocker, loaded by the proxy".to_string());
            lines.push(format!(
                "gimzzy_controller_slot.txt: joystick {} (kept if it holds another number)",
                core::DEFAULT_CONTROLLER_SLOT
            ));
        } else {
            lines.push("xinput1_4.dll: unlocker".to_string());
            if self.controller_files {
                lines.push("Remove unlocker_original.dll and gimzzy_controller_slot.txt (controller support is off)".to_string());
            }
        }
        let exe_patch = match self.runner {
            core::RunnerKind::Gimzzy => None,
            core::RunnerKind::Vodka => Some("vodka.exe: patch the license check"),
            core::RunnerKind::MiniXs => Some("MiniXS/MiniVI exe: patch the license check"),
            _ if matches!(
                self.larp_state,
                core::LarpExeState::Unpatched
                    | core::LarpExeState::Other
                    | core::LarpExeState::Patched
            ) =>
            {
                Some("larp.exe: patch the license check")
            }
            _ => None,
        };
        if let Some(text) = exe_patch {
            lines.push(format!(
                "{text} (the unpatched exe is saved to {backup}\\original first)"
            ));
        }
        lines.push(format!(
            "A file from the game that is replaced moves to {backup}\\original"
        ));
        lines.push(match (self.with_watcher, self.watched) {
            (true, _) => "Watcher: on, starts at login".to_string(),
            (false, true) => "Watcher: off for this folder".to_string(),
            (false, false) => "Watcher: not used".to_string(),
        });
        lines.push(if self.remember {
            "Remember this folder in %APPDATA%\\UnlockDE".to_string()
        } else {
            "Do not remember this folder".to_string()
        });
        lines
    }

    fn draw_step_review(&mut self, ui: &mut egui::Ui) {
        let bin = self
            .bin
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        Self::heading(ui, "Review", &format!("These changes are made in {bin}:"));
        for line in self.plan_lines() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("-").size(13.9).color(VIOLET));
                ui.label(RichText::new(line).size(13.9).color(INK));
            });
            ui.add_space(4.0);
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new("Close the game before you continue. No drivers are installed. The supplied DLLs are unsigned.")
                .size(12.2)
                .color(FAINT),
        );
    }

    fn draw_step_done(&mut self, ui: &mut egui::Ui) {
        let Some(outcome) = &self.outcome else {
            return;
        };
        let (title, color) = if outcome.ok {
            ("Done", GREEN)
        } else {
            ("Not completed", DANGER)
        };
        ui.label(RichText::new(title).size(17.4).strong().color(color));
        ui.add_space(12.0);
        egui::Frame::default()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BORDER))
            .rounding(6.0)
            .inner_margin(egui::Margin::symmetric(14.0, 12.0))
            .show(ui, |ui| {
                for line in &outcome.lines {
                    ui.label(RichText::new(line).size(12.8).monospace().color(INK));
                    ui.add_space(4.0);
                }
            });
        if outcome.backup_dir.is_dir() {
            ui.add_space(12.0);
            if ui
                .add(secondary_button(
                    "Open backup folder",
                    Vec2::new(180.0, 36.0),
                ))
                .clicked()
            {
                let _ = std::process::Command::new("explorer.exe")
                    .arg(&outcome.backup_dir)
                    .spawn();
            }
        }
    }

    fn run_action(&mut self) {
        let Some(bin) = self.bin.clone() else {
            return;
        };
        let result = match self.action {
            Action::Install => core::install(&bin, self.with_controller).map(|mut report| {
                let watch = if self.with_watcher {
                    watcher::enable(&bin).map(Some)
                } else {
                    watcher::disable(&bin)
                };
                match watch {
                    Ok(Some(line)) => report.lines.push(line),
                    Ok(None) => {}
                    Err(e) => report.lines.push(format!("Watcher: {e}")),
                }
                if self.remember {
                    core::save_game_bin(&bin);
                } else {
                    core::forget_game_bin();
                }
                report
            }),
            Action::Restore => {
                // Stop watching first, so the watcher does not repair during the restore.
                let watch = watcher::disable(&bin);
                core::restore(&bin).map(|mut report| {
                    match watch {
                        Ok(Some(line)) => report.lines.push(line),
                        Ok(None) => {}
                        Err(e) => report.lines.push(format!("Watcher: {e}")),
                    }
                    report
                })
            }
        };
        self.outcome = Some(match result {
            Ok(report) => Outcome {
                ok: true,
                lines: report.lines,
                backup_dir: report.backup_dir,
            },
            Err(e) => Outcome {
                ok: false,
                lines: vec![e],
                backup_dir: core::backup_dir(&bin),
            },
        });
        self.step = STEP_DONE;
        self.refresh();
    }

    fn draw_modal(&mut self, ctx: &egui::Context) {
        let Some(modal) = &self.modal else {
            return;
        };
        let mut close = false;
        egui::Window::new(modal.title.clone())
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .max_width(460.0)
            .frame(
                egui::Frame::window(&ctx.style())
                    .fill(CARD)
                    .stroke(Stroke::new(1.0_f32, BORDER))
                    .rounding(RADIUS),
            )
            .show(ctx, |ui| {
                ui.scope(|ui| {
                    ui.set_width(420.0);
                    ui.add_space(8.0);
                    ui.label(RichText::new(modal.body.clone()).size(15.1).color(INK));
                });
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let ok =
                        egui::Button::new(RichText::new("OK").color(Color32::WHITE).size(15.1))
                            .fill(DANGER)
                            .rounding(6.0)
                            .min_size(Vec2::new(90.0, 34.0));
                    close = ui.add(ok).clicked();
                });
            });
        if close {
            self.modal = None;
        }
    }

    fn pick_folder(&self) -> Option<PathBuf> {
        let mut dialog = rfd::FileDialog::new().set_title(PICKER_TITLE);
        if let Some(dir) = self
            .bin
            .clone()
            .or_else(|| std::env::current_exe().ok()?.parent().map(PathBuf::from))
        {
            dialog = dialog.set_directory(dir);
        }
        dialog.pick_folder()
    }
}

impl eframe::App for InstallerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw_sidebar(ctx);
        self.draw_content(ctx);
        self.draw_modal(ctx);
    }
}

fn primary_button(text: &str, size: Vec2) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_string())
            .color(Color32::from_rgb(39, 23, 42))
            .size(15.1)
            .strong(),
    )
    .fill(Color32::from_rgb(255, 174, 193))
    .rounding(6.0)
    .min_size(size)
}

fn secondary_button(text: &str, size: Vec2) -> egui::Button<'static> {
    egui::Button::new(RichText::new(text.to_string()).color(INK).size(15.1))
        .fill(CARD)
        .stroke(Stroke::new(1.0_f32, BORDER))
        .rounding(6.0)
        .min_size(size)
}

pub fn run() {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1120.0, 780.0])
        .with_min_inner_size([960.0, 680.0])
        .with_title("Ultimate + Vintage Unlocker");
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/app-icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Ultimate + Vintage Unlocker",
        options,
        Box::new(|cc| Ok(Box::new(InstallerApp::new(cc)))),
    );
    if let Err(e) = result {
        eprintln!("Failed to start installer: {e}");
        std::process::exit(1);
    }
}
