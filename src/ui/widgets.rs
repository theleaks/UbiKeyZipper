use egui::{Color32, CornerRadius, Ui, Vec2};

pub fn progress_bar(ui: &mut Ui, progress: f32, label: &str) {
    ui.add_space(4.0);
    let pct = (progress * 100.0).round() as u32;
    let text = format!("{} ({}%)", label, pct);
    let bar = egui::ProgressBar::new(progress).text(text).animate(true);
    ui.add(bar);
    ui.add_space(4.0);
}

pub fn primary_button(ui: &mut Ui, text: &str) -> bool {
    let button = egui::Button::new(
        egui::RichText::new(text)
            .size(16.0)
            .strong()
            .color(Color32::WHITE),
    )
    .fill(crate::ui::theme::ACCENT)
    .min_size(Vec2::new(200.0, 40.0))
    .corner_radius(CornerRadius::same(8));
    ui.add(button).clicked()
}

pub fn yubikey_touch_prompt(ui: &mut Ui) {
    let time = ui.input(|i| i.time);
    let alpha = ((time * 2.0).sin() * 0.5 + 0.5) as u8;
    let color = Color32::from_rgba_unmultiplied(230, 190, 60, 128 + alpha / 2);
    ui.horizontal(|ui| {
        ui.colored_label(color, "Touch your YubiKey...");
    });
    ui.ctx().request_repaint();
}
