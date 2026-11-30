use rust_glass::prelude::*;

use super::section;

pub struct State {
    airplane_mode: bool,
    wifi: bool,
    bluetooth: bool,
    volume: f32,
    text_size: i32,
}

impl Default for State {
    fn default() -> Self {
        Self { airplane_mode: false, wifi: true, bluetooth: true, volume: 0.6, text_size: 3 }
    }
}

pub fn show(state: &mut State, ui: &mut Ui) {
    section(ui, "General", |ui| {
        ui.spacing = 4.0;
        SettingsRow::new("Airplane Mode").icon(Icon::Plane, Color::ORANGE).show(ui, |ui| {
            ui.add(Toggle::new(&mut state.airplane_mode));
        });
        ui.separator();
        SettingsRow::new("Wi-Fi").icon(Icon::Wifi, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new(&mut state.wifi));
        });
        ui.separator();
        SettingsRow::new("Bluetooth").icon(Icon::Bluetooth, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new(&mut state.bluetooth));
        });
        ui.separator();
        SettingsRow::new("Volume").icon(Icon::Volume, Color::PINK).show(ui, |ui| {
            ui.add(Slider::new(&mut state.volume, 0.0..=1.0).width(180.0).tint(Color::PINK));
        });
        ui.separator();
        SettingsRow::new("Text Size").icon(Icon::Sun, Color::INDIGO).show(ui, |ui| {
            ui.add(Stepper::new(&mut state.text_size, 0..=10));
        });
    });

    // These rows change the real theme of the showcase.
    let mut theme = ui.ctx.theme.clone();
    section(ui, "Accessibility", |ui| {
        ui.spacing = 4.0;
        SettingsRow::new("Reduce Transparency").icon(Icon::Eye, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new(&mut theme.reduce_transparency));
        });
        ui.separator();
        SettingsRow::new("Reduce Motion").icon(Icon::Flash, Color::GREEN).show(ui, |ui| {
            ui.add(Toggle::new(&mut theme.reduce_motion));
        });
        ui.separator();
        SettingsRow::new("Increase Contrast").icon(Icon::Moon, Color::gray(0.35)).show(ui, |ui| {
            ui.add(Toggle::new(&mut theme.increase_contrast));
        });
        ui.separator();
        SettingsRow::new("Adapt Glass to Background").icon(Icon::Drop, Color::TEAL).show(ui, |ui| {
            ui.add(Toggle::new(&mut theme.adaptive));
        });
    });
    section(ui, "Platform", |ui| {
        ui.spacing = 4.0;
        SettingsRow::new("Conventions").icon(Icon::Gear, Color::gray(0.45)).show(ui, |ui| {
            const PLATFORMS: [Platform; 3] = [Platform::Windows, Platform::MacOs, Platform::Linux];
            let mut i = PLATFORMS.iter().position(|p| *p == theme.platform).unwrap_or(0);
            if ui.add(Segmented::new(&mut i, &["Windows", "macOS", "Linux"]).width(270.0)).changed() {
                theme.set_platform(PLATFORMS[i]);
            }
        });
        ui.separator();
        SettingsRow::new("Input").icon(Icon::Phone, Color::INDIGO).show(ui, |ui| {
            let mut i = (theme.idiom == Idiom::Touch) as usize;
            if ui.add(Segmented::new(&mut i, &["Desktop", "Touch"]).width(200.0)).changed() {
                theme.idiom = if i == 1 { Idiom::Touch } else { Idiom::Desktop };
            }
        });
    });
    ui.ctx.theme = theme;
}
