use crate::app::UbiKeyZipperApp;
use crate::core::pipeline::EncryptConfig;
use crate::ui::{theme, widgets};
use crate::worker::WorkerCommand;
use egui::Ui;
use std::path::PathBuf;

pub fn render(ui: &mut Ui, app: &mut UbiKeyZipperApp) {
    ui.heading(egui::RichText::new("Encrypt Folder").size(22.0).strong());
    ui.add_space(16.0);

    // Folder selection
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Folder:").size(14.0));
        let folder_text = app
            .encrypt_folder
            .as_deref()
            .unwrap_or("No folder selected");
        ui.label(
            egui::RichText::new(folder_text)
                .size(13.0)
                .color(egui::Color32::GRAY),
        );
        if ui.button("Select...").clicked()
            && !app.is_working
            && let Some(folder) = rfd::FileDialog::new().pick_folder()
        {
            let folder_name = folder
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "output".into());
            app.encrypt_folder = Some(folder.display().to_string());
            app.encrypt_output = Some(format!("{}.ubk", folder_name));
        }
    });
    ui.add_space(12.0);

    // YubiKey selection
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("YubiKey:").size(14.0));
        if ui.button("Refresh").clicked() && !app.is_working {
            app.refresh_yubikeys();
        }
    });

    if app.yubikey_list.is_empty() {
        ui.label(
            egui::RichText::new("No YubiKeys detected")
                .size(12.0)
                .color(theme::WARNING),
        );
    } else {
        egui::ComboBox::from_label("")
            .selected_text(
                app.selected_yubikey
                    .and_then(|s| app.yubikey_list.iter().find(|k| k.serial == s))
                    .map(|k| k.label.as_str())
                    .unwrap_or("Select YubiKey..."),
            )
            .show_ui(ui, |ui| {
                for key in &app.yubikey_list {
                    ui.selectable_value(
                        &mut app.selected_yubikey,
                        Some(key.serial),
                        &key.label,
                    );
                }
            });
    }

    // Backup YubiKey
    ui.add_space(4.0);
    ui.checkbox(&mut app.show_backup, "Add Backup YubiKey");
    if app.show_backup && !app.yubikey_list.is_empty() {
        egui::ComboBox::from_id_salt("backup_yk")
            .selected_text(
                app.backup_yubikey
                    .and_then(|s| app.yubikey_list.iter().find(|k| k.serial == s))
                    .map(|k| k.label.as_str())
                    .unwrap_or("Select backup..."),
            )
            .show_ui(ui, |ui| {
                for key in &app.yubikey_list {
                    if Some(key.serial) != app.selected_yubikey {
                        ui.selectable_value(
                            &mut app.backup_yubikey,
                            Some(key.serial),
                            &key.label,
                        );
                    }
                }
            });
    }

    ui.add_space(16.0);

    // CPU Threads slider
    ui.label(egui::RichText::new("CPU Threads:").size(14.0));
    ui.horizontal(|ui| {
        let mut threads = app.num_threads as f32;
        ui.add(
            egui::Slider::new(&mut threads, 1.0..=(app.max_threads as f32))
                .integer()
                .text("threads"),
        );
        app.num_threads = threads as u32;
    });
    ui.add_space(8.0);

    // Compression level slider
    ui.label(egui::RichText::new("Compression Level:").size(14.0));
    ui.horizontal(|ui| {
        let level_label = match app.compression_level {
            1..=3 => "Fast",
            4..=10 => "Balanced",
            11..=18 => "High",
            _ => "Maximum",
        };
        ui.add(egui::Slider::new(&mut app.compression_level, 1..=22).text(level_label));
    });
    ui.add_space(8.0);

    // Output filename
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Save as:").size(14.0));
        if let Some(ref mut output) = app.encrypt_output {
            ui.text_edit_singleline(output);
        } else {
            ui.label(
                egui::RichText::new("Select a folder first").color(egui::Color32::GRAY),
            );
        }
    });

    ui.add_space(20.0);

    // Progress
    if app.is_working {
        widgets::progress_bar(ui, app.progress_percent, &app.progress_stage);
        if app.waiting_for_touch {
            widgets::yubikey_touch_prompt(ui);
        }
    }

    if let Some(ref err) = app.error_message {
        ui.colored_label(theme::ERROR, err);
    }
    if let Some(ref msg) = app.success_message {
        ui.colored_label(theme::SUCCESS, msg);
    }

    ui.add_space(8.0);

    // Encrypt button
    let can_encrypt =
        app.encrypt_folder.is_some() && app.selected_yubikey.is_some() && !app.is_working;
    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.add_enabled_ui(can_encrypt, |ui| {
        if widgets::primary_button(ui, "Encrypt") && can_encrypt {
            let folder = PathBuf::from(app.encrypt_folder.as_ref().unwrap());
            let output_name = app.encrypt_output.as_deref().unwrap_or("output.ubk");

            let save_path = rfd::FileDialog::new()
                .set_file_name(output_name)
                .add_filter("UbiKeyZipper", &["ubk"])
                .save_file();

            if let Some(output) = save_path {
                app.is_working = true;
                app.error_message = None;
                app.success_message = None;
                app.progress_percent = 0.0;
                let _ = app.cmd_tx.send(WorkerCommand::Encrypt {
                    folder,
                    output,
                    primary_serial: app.selected_yubikey.unwrap(),
                    backup_serial: if app.show_backup {
                        app.backup_yubikey
                    } else {
                        None
                    },
                    config: EncryptConfig {
                        compression_level: app.compression_level,
                        num_threads: app.num_threads,
                    },
                });
            }
        }
        });
    });
}
