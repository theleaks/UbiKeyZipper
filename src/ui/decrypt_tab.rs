use crate::app::UbiKeyZipperApp;
use crate::ui::{theme, widgets};
use crate::worker::WorkerCommand;
use egui::Ui;
use std::path::PathBuf;
use zeroize::Zeroize;

pub fn render(ui: &mut Ui, app: &mut UbiKeyZipperApp) {
    ui.heading(egui::RichText::new("Decrypt & Export").size(22.0).strong());
    ui.add_space(16.0);

    // File selection
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("File:").size(14.0));
        let file_text = app.decrypt_file.as_deref().unwrap_or("No file selected");
        ui.label(
            egui::RichText::new(file_text)
                .size(13.0)
                .color(egui::Color32::GRAY),
        );
        if ui.button("Select .ubk...").clicked()
            && !app.is_working
            && let Some(file) = rfd::FileDialog::new()
                .add_filter("UbiKeyZipper", &["ubk"])
                .pick_file()
        {
            app.decrypt_file = Some(file.display().to_string());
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
        egui::ComboBox::from_id_salt("decrypt_yk")
            .selected_text(
                app.decrypt_yubikey
                    .and_then(|s| app.yubikey_list.iter().find(|k| k.serial == s))
                    .map(|k| k.label.as_str())
                    .unwrap_or("Select YubiKey..."),
            )
            .show_ui(ui, |ui| {
                for key in &app.yubikey_list {
                    ui.selectable_value(
                        &mut app.decrypt_yubikey,
                        Some(key.serial),
                        &key.label,
                    );
                }
            });
    }
    ui.add_space(12.0);

    // PIN input
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("PIN:").size(14.0));
        ui.add(egui::TextEdit::singleline(&mut app.decrypt_pin).password(true).desired_width(120.0));
    });
    let pin_len = app.decrypt_pin.len();
    if !app.decrypt_pin.is_empty() && !(6..=8).contains(&pin_len) {
        ui.label(
            egui::RichText::new("PIN must be 6-8 characters")
                .size(11.0)
                .color(theme::WARNING),
        );
    }
    ui.add_space(12.0);

    // CPU Threads slider
    ui.label(egui::RichText::new("CPU Threads:").size(14.0));
    ui.horizontal(|ui| {
        let mut threads = app.num_threads as f32;
        ui.add(egui::Slider::new(&mut threads, 1.0..=(app.max_threads as f32)).integer().text("threads"));
        app.num_threads = threads as u32;
    });
    ui.add_space(12.0);

    // Export location
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Export to:").size(14.0));
        let dir_text = app
            .decrypt_output
            .as_deref()
            .unwrap_or("No folder selected");
        ui.label(
            egui::RichText::new(dir_text)
                .size(13.0)
                .color(egui::Color32::GRAY),
        );
        if ui.button("Select...").clicked()
            && !app.is_working
            && let Some(folder) = rfd::FileDialog::new().pick_folder()
        {
            app.decrypt_output = Some(folder.display().to_string());
        }
    });

    ui.add_space(20.0);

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

    let can_decrypt = app.decrypt_file.is_some()
        && app.decrypt_yubikey.is_some()
        && app.decrypt_output.is_some()
        && !app.decrypt_pin.is_empty()
        && !app.is_working;
    ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
        ui.add_enabled_ui(can_decrypt, |ui| {
            if widgets::primary_button(ui, "Decrypt & Export") && can_decrypt {
                app.is_working = true;
                app.error_message = None;
                app.success_message = None;
                app.progress_percent = 0.0;
                let _ = app.cmd_tx.send(WorkerCommand::Decrypt {
                    ubk_path: PathBuf::from(app.decrypt_file.as_ref().unwrap()),
                    output_dir: PathBuf::from(app.decrypt_output.as_ref().unwrap()),
                    serial: app.decrypt_yubikey.unwrap(),
                    pin: app.decrypt_pin.clone(),
                    num_threads: app.num_threads,
                });
                // Zeroize the PIN in the UI after sending to worker
                app.decrypt_pin.zeroize();
            }
        });
    });
}
