use crate::ui::theme;
use crate::worker::{self, WorkerCommand, WorkerMessage};
use crossbeam_channel::{Receiver, Sender};
use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tab {
    Encrypt,
    Decrypt,
}

pub struct UbiKeyZipperApp {
    pub current_tab: Tab,
    pub cmd_tx: Sender<WorkerCommand>,
    pub msg_rx: Receiver<WorkerMessage>,

    // Encrypt state
    pub encrypt_folder: Option<String>,
    pub encrypt_output: Option<String>,
    pub compression_level: i32,
    pub num_threads: u32,
    pub max_threads: u32,
    pub selected_yubikey: Option<u32>,
    pub backup_yubikey: Option<u32>,
    pub show_backup: bool,
    pub yubikey_list: Vec<crate::yubikey::detect::YubiKeyInfo>,

    // Decrypt state
    pub decrypt_file: Option<String>,
    pub decrypt_output: Option<String>,
    pub decrypt_yubikey: Option<u32>,
    pub decrypt_pin: String,

    // UI preferences
    pub dark_mode: bool,

    // Shared state
    pub is_working: bool,
    pub progress_stage: String,
    pub progress_percent: f32,
    pub error_message: Option<String>,
    pub success_message: Option<String>,
    pub waiting_for_touch: bool,
}

impl UbiKeyZipperApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let (cmd_tx, msg_rx) = worker::spawn_worker();
        let max_threads = num_cpus::get() as u32;

        Self {
            current_tab: Tab::Encrypt,
            cmd_tx,
            msg_rx,
            encrypt_folder: None,
            encrypt_output: None,
            compression_level: 7,
            num_threads: max_threads,
            max_threads,
            selected_yubikey: None,
            backup_yubikey: None,
            show_backup: false,
            yubikey_list: Vec::new(),
            decrypt_file: None,
            decrypt_output: None,
            decrypt_yubikey: None,
            decrypt_pin: String::new(),
            dark_mode: true,
            is_working: false,
            progress_stage: String::new(),
            progress_percent: 0.0,
            error_message: None,
            success_message: None,
            waiting_for_touch: false,
        }
    }

    fn poll_worker(&mut self) {
        while let Ok(msg) = self.msg_rx.try_recv() {
            match msg {
                WorkerMessage::Progress(p) => {
                    self.progress_stage = p.stage.to_string();
                    self.progress_percent = p.percent;
                    self.waiting_for_touch = p.stage.contains("touch");
                }
                WorkerMessage::Done => {
                    self.is_working = false;
                    self.waiting_for_touch = false;
                    self.success_message = Some("Operation completed successfully!".into());
                    self.error_message = None;
                }
                WorkerMessage::Error(e) => {
                    self.is_working = false;
                    self.waiting_for_touch = false;
                    self.error_message = Some(e);
                    self.success_message = None;
                }
            }
        }
    }

    pub fn refresh_yubikeys(&mut self) {
        match crate::yubikey::detect::list_yubikeys() {
            Ok(keys) => self.yubikey_list = keys,
            Err(e) => {
                self.yubikey_list.clear();
                self.error_message = Some(format!("YubiKey scan failed: {:#}", e));
            }
        }
    }
}

impl eframe::App for UbiKeyZipperApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_worker();

        if self.is_working {
            ui.ctx().request_repaint();
        }

        // Handle dropped files
        let dropped: Vec<_> = ui.ctx().input(|i| i.raw.dropped_files.clone());
        for file in &dropped {
            if let Some(path) = &file.path {
                if path.is_dir() {
                    self.current_tab = Tab::Encrypt;
                    let folder_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "output".into());
                    self.encrypt_folder = Some(path.display().to_string());
                    self.encrypt_output = Some(format!("{}.ubk", folder_name));
                } else if path.extension().is_some_and(|e| e == "ubk") {
                    self.current_tab = Tab::Decrypt;
                    self.decrypt_file = Some(path.display().to_string());
                } else if path.is_file() {
                    // Single file -> encrypt tab
                    self.current_tab = Tab::Encrypt;
                    let file_name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "output".into());
                    self.encrypt_folder = Some(path.display().to_string());
                    self.encrypt_output = Some(format!("{}.ubk", file_name));
                }
            }
        }

        // Keyboard shortcuts
        if ui.ctx().input(|i| i.key_pressed(egui::Key::E) && i.modifiers.ctrl) {
            self.current_tab = Tab::Encrypt;
        }
        if ui.ctx().input(|i| i.key_pressed(egui::Key::D) && i.modifiers.ctrl) {
            self.current_tab = Tab::Decrypt;
        }

        egui::Panel::left("sidebar")
            .exact_size(140.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::SIDEBAR_BG)
                    .inner_margin(16.0),
            )
            .show_inside(ui, |ui| {
                ui.add_space(20.0);
                ui.heading(
                    egui::RichText::new("UbiKeyZipper")
                        .size(16.0)
                        .strong()
                        .color(theme::ACCENT),
                );
                ui.add_space(30.0);

                if ui
                    .selectable_label(
                        self.current_tab == Tab::Encrypt,
                        egui::RichText::new("Encrypt").size(14.0),
                    )
                    .clicked()
                {
                    self.current_tab = Tab::Encrypt;
                    self.error_message = None;
                    self.success_message = None;
                }
                ui.add_space(8.0);
                if ui
                    .selectable_label(
                        self.current_tab == Tab::Decrypt,
                        egui::RichText::new("Decrypt").size(14.0),
                    )
                    .clicked()
                {
                    self.current_tab = Tab::Decrypt;
                    self.error_message = None;
                    self.success_message = None;
                }

                ui.add_space(20.0);
                ui.separator();
                ui.add_space(8.0);
                ui.label(egui::RichText::new("Theme").size(12.0).color(egui::Color32::GRAY));
                if ui
                    .selectable_label(!self.dark_mode, "Light")
                    .clicked()
                {
                    self.dark_mode = false;
                    ui.ctx().set_visuals(egui::Visuals::light());
                }
                if ui
                    .selectable_label(self.dark_mode, "Dark")
                    .clicked()
                {
                    self.dark_mode = true;
                    ui.ctx().set_visuals(theme::dark_theme());
                }
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::dark_theme().panel_fill)
                    .inner_margin(24.0),
            )
            .show_inside(ui, |ui| match self.current_tab {
                Tab::Encrypt => crate::ui::encrypt_tab::render(ui, self),
                Tab::Decrypt => crate::ui::decrypt_tab::render(ui, self),
            });
    }
}
