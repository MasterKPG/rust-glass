//! Glass Studio: a slider for every number of a material and the theme
//! settings, a live preview on real controls and a lens over the wallpaper,
//! and the result as Rust to drop into a project.

pub mod export;
mod file;

use std::path::Path;

use example_support::{MUSIC_TABS, page_title};
use rust_glass::prelude::*;

use export::{GROUPS, MATERIALS, Settings};
use file::{Chosen, Dialogs};

/// Width of the settings panel.
const PANEL_WIDTH: f32 = 390.0;
/// Narrowest page with the panel beside the preview.
const STACKED: f32 = 640.0;
/// Gap between the window edge, the panel and the preview.
const MARGIN: f32 = 14.0;

pub struct State {
    /// The theme material the sliders edit, an index into
    /// [`export::MATERIALS`]. The lens shows it.
    pub editing: usize,
    /// Center of the lens.
    pub position: Vec2,
    /// Height of the lens. It is 1.7 times as wide.
    pub size: f32,
    pub dialogs: Dialogs,
    /// Why the last file could not be saved or loaded: a title and a message.
    problem: (String, String),
    problem_open: bool,
    // The controls of the preview.
    on: bool,
    level: f32,
    segment: usize,
    tab: usize,
    choice: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            editing: 1,
            position: vec2(620.0, 520.0),
            size: 170.0,
            dialogs: Dialogs::default(),
            problem: Default::default(),
            problem_open: false,
            on: true,
            level: 0.6,
            segment: 1,
            tab: 0,
            choice: 0,
        }
    }
}

/// Shows the studio in `area`. `appearance` is the light and dark setting of
/// the app, which the Dark switch sets.
pub fn show(state: &mut State, appearance: &mut usize, ctx: &mut Context, info: &FrameInfo, area: Rect) {
    let inner = Rect { min: area.min + vec2(0.0, MARGIN), max: area.max - vec2(MARGIN, MARGIN) };
    let stacked = inner.width() < STACKED;
    // The preview is beside the panel, or above it in a narrow window.
    let (preview, panel) = if stacked {
        let split = inner.min.y + (inner.height() * 0.36).max(190.0);
        (
            Rect { min: inner.min, max: vec2(inner.max.x, split) },
            Rect { min: vec2(inner.min.x, split + MARGIN), max: inner.max },
        )
    } else {
        let split = inner.max.x - PANEL_WIDTH;
        (
            Rect { min: inner.min, max: vec2(split - MARGIN, inner.max.y) },
            Rect { min: vec2(split, inner.min.y), max: inner.max },
        )
    };
    controls(state, ctx, preview, stacked);
    lens(state, ctx, preview);
    Panel::new("studio panel", panel).padding(16.0).show(ctx, |ui| settings(state, appearance, ui, info));
}

/// Real controls drawn with the theme as it is edited.
fn controls(state: &mut State, ctx: &mut Context, area: Rect, short: bool) {
    region(ctx, "studio preview", area, |ui| {
        ui.spacing = 16.0;
        page_title(ui, "Glass Studio");
        ui.horizontal(|ui| {
            ui.add(Button::new("Glass"));
            ui.prominent_button("Prominent");
            ui.add(Button::icon_only(Icon::Heart));
            ui.add(Button::icon_only(Icon::Share));
        });
        if short {
            return;
        }
        ui.horizontal(|ui| {
            ui.add(Toggle::new(&mut state.on));
            ui.add(Slider::new(&mut state.level, 0.0..=1.0).width(220.0));
        });
        ui.horizontal(|ui| {
            ui.add(Segmented::new(&mut state.segment, &["Day", "Week", "Month"]));
            ComboBox::new(&mut state.choice, &["Sunrise", "Noon", "Sunset"]).width(150.0).show(ui);
        });
        let space = ui.allocate(vec2(ui.available_width(), 70.0));
        let center = vec2(space.min.x + (space.width() * 0.5).min(200.0), space.center().y);
        TabBar::new(&mut state.tab, &MUSIC_TABS).max_width(space.width()).show_at(
            ui.ctx,
            Id::new("studio tab bar"),
            center,
        );
    });
}

/// The lens follows the pointer on springs and stretches with its speed.
fn lens(state: &mut State, ctx: &mut Context, area: Rect) {
    let material = theme_material(&ctx.theme, state.editing);
    let layer = ctx.layer(Id::new("studio lens"), Order::Content);
    // Resizing the window keeps the lens in the preview.
    let tall = state.size.min(area.height() * 0.5).min(area.width() * 0.5);
    let size = vec2(tall * 1.7, tall);
    let room = area.shrink2(size * 0.5);
    state.position = state.position.max(room.min).min(room.max);
    let rect = Rect::from_center_size(state.position, size);
    let response = ctx.interact(Id::new("lens"), rect, Rect::EVERYTHING, layer, Sense::Drag);
    if response.held {
        state.position = (state.position + response.delta).max(room.min).min(room.max);
        ctx.request_repaint();
    }
    // Liquid glass trails the pointer on a looser spring and stretches more
    // with its speed. At 0 it follows like a rigid piece.
    let liquidity = material.liquidity.clamp(0.0, 1.0);
    let mix = |a: f32, b: f32| a + (b - a) * liquidity;
    let tuning = Tuning::new(mix(0.14, 0.30), mix(1.0, 0.38));
    let motion = ctx.animate_vec2(Id::new("lens position"), state.position, tuning);
    let velocity = motion.velocity();
    let give = 2.0 * liquidity;
    let limit = 0.1 + 0.2 * liquidity;
    let stretch =
        vec2((velocity.x.abs() / 5000.0 * give).min(limit), (velocity.y.abs() / 5000.0 * give).min(limit));
    let body = Rect::from_center_size(
        motion.value(),
        vec2(size.x * (1.0 + stretch.x - stretch.y * 0.6), size.y * (1.0 + stretch.y - stretch.x * 0.6)),
    );
    let mut glass = Glass::new(body, Corner::Radius(tall * 0.36), material);
    glass.light_bend = (velocity.x / 2500.0).clamp(-0.5, 0.5);
    let backdrop = ctx.prepare_glass(Id::new("lens"), &mut glass, true);
    let label = ctx.text.layout("Drag me", &TextStyle::new(17.0).weight(Weight::Semibold));
    let mut painter = ctx.painter(layer, Rect::EVERYTHING);
    painter.glass(&glass);
    painter.text_centered(body, &label, backdrop.surface().text_color(), 1.0);
}

fn theme_material(theme: &Theme, which: usize) -> Material {
    [theme.regular, theme.clear, theme.thick, theme.lens][which.min(3)]
}

fn theme_material_mut(theme: &mut Theme, which: usize) -> &mut Material {
    match which {
        0 => &mut theme.regular,
        1 => &mut theme.clear,
        2 => &mut theme.thick,
        _ => &mut theme.lens,
    }
}

/// The settings panel: the material to edit, the theme, every number of
/// the material, and export.
fn settings(state: &mut State, appearance: &mut usize, ui: &mut Ui, info: &FrameInfo) {
    ui.spacing = 8.0;
    ui.bottom(|ui| {
        ui.spacing = 8.0;
        ui.separator();
        ui.horizontal(|ui| {
            // One dialog at a time.
            ui.add_enabled(!state.dialogs.is_open(), |ui| {
                if ui.prominent_button("Export as Rust…").clicked() {
                    state.dialogs.save(ui.ctx, source(state, ui.ctx));
                }
            });
            if ui.button("Copy").clicked() {
                let code = source(state, ui.ctx);
                ui.ctx.copy_text(code);
                ui.ctx.toast(Some(Icon::Copy), "Copied as Rust");
            }
            ui.add_enabled(!state.dialogs.is_open(), |ui| {
                if ui.button("Load from File…").clicked() {
                    state.dialogs.open(ui.ctx);
                }
            });
        });
        ui.caption(&frame_stats(info));
    });
    ui.horizontal(|ui| {
        ui.subheading("Material");
        if ui.add(Button::new("Reset").small()).clicked() {
            let keep_dark = ui.ctx.theme.dark;
            Settings { dark: keep_dark, ..Settings::default() }.apply(&mut ui.ctx.theme);
        }
    });
    let names = ["Regular", "Clear", "Thick", "Lens"];
    let width = ui.available_width();
    ui.add(Segmented::new(&mut state.editing, &names).width(width));
    ScrollArea::new().id("studio settings").fade(0.0, 24.0).show(ui, |ui| {
        ui.max_rect.max.x -= 12.0;
        ui.spacing = 6.0;
        theme_settings(appearance, ui);
        tint(state.editing, ui);
        let mut m = theme_material(&ui.ctx.theme, state.editing);
        for (group, fields) in GROUPS {
            ui.space(6.0);
            ui.strong(group);
            for f in fields.iter() {
                let mut v = (f.get)(&m);
                if row(ui, f.label, |ui, width| {
                    ui.add(Slider::new(&mut v, f.range.0..=f.range.1).width(width))
                })
                .changed()
                {
                    (f.set)(&mut m, v);
                }
            }
        }
        ui.space(6.0);
        ui.strong("Preview");
        row(ui, "Lens size", |ui, width| ui.add(Slider::new(&mut state.size, 60.0..=260.0).width(width)));
        *theme_material_mut(&mut ui.ctx.theme, state.editing) = m;
    });
}

/// A label and a control that takes the rest of the row.
fn row(ui: &mut Ui, label: &str, control: impl FnOnce(&mut Ui, f32) -> Response) -> Response {
    ui.horizontal(|ui| {
        let width = ui.max_rect.width();
        ui.vertical(118.0, |ui| ui.caption(label));
        control(ui, (width - 128.0).max(80.0))
    })
}

/// The settings of the theme that are not part of a material.
fn theme_settings(appearance: &mut usize, ui: &mut Ui) {
    ui.strong("Theme");
    let t = &mut ui.ctx.theme;
    let (mut tint, mut accent) = (t.glass_tint, t.accent);
    let (mut contrast, mut solid, mut calm) = (t.increase_contrast, t.reduce_transparency, t.reduce_motion);
    let mut dark = t.dark;
    row(ui, "Clear to tinted", |ui, width| ui.add(Slider::new(&mut tint, 0.0..=1.0).width(width)));
    row(ui, "Accent", |ui, _| ui.add(ColorPicker::new(&mut accent)));
    if ui.toggle(&mut dark, "Dark").changed() {
        *appearance = if dark { 2 } else { 1 };
    }
    ui.toggle(&mut contrast, "Increase contrast");
    ui.toggle(&mut solid, "Reduce transparency");
    ui.toggle(&mut calm, "Reduce motion");
    let t = &mut ui.ctx.theme;
    (t.glass_tint, t.accent) = (tint, accent);
    (t.increase_contrast, t.reduce_transparency, t.reduce_motion) = (contrast, solid, calm);
}

/// Colored glass: on or off, and its color.
fn tint(editing: usize, ui: &mut Ui) {
    let m = theme_material_mut(&mut ui.ctx.theme, editing);
    let mut on = m.tint.is_some();
    let mut color = m.tint.unwrap_or(Color::rgba(0.0, 0.48, 1.0, 0.25));
    ui.toggle(&mut on, "Tinted");
    if on {
        row(ui, "Tint", |ui, _| ui.add(ColorPicker::new(&mut color)));
    }
    theme_material_mut(&mut ui.ctx.theme, editing).tint = on.then_some(color);
}

/// Leaves the numbers out of the frame line, for renders that must come out
/// the same every time. They describe the frame before, so a line that
/// changes is drawn again and changes the next one.
pub(crate) static STILL_STATS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn frame_stats(info: &FrameInfo) -> String {
    if STILL_STATS.load(std::sync::atomic::Ordering::Relaxed) {
        return "Last frame: not shown while measuring".to_string();
    }
    let gpu = info.gpu.gpu_ms.map_or("not measured".to_string(), |ms| format!("{ms:.1} ms"));
    let quality = match info.gpu.quality {
        Quality::Reduced => ", reduced quality",
        Quality::Low => ", low quality",
        _ => "",
    };
    format!(
        "Last frame: UI {:.2} ms, GPU {gpu}, {} render passes, {} glass elements{quality}",
        info.ui_ms, info.gpu.passes, info.gpu.glasses
    )
}

/// The theme as it is edited, as Rust.
fn source(state: &State, ctx: &Context) -> String {
    export::to_rust(&Settings::from_theme(&ctx.theme, state.editing))
}

/// Saves or loads the file chosen in a dialog, and shows what went wrong.
/// Call it in every frame, whatever page is open.
pub fn files(state: &mut State, appearance: &mut usize, ctx: &mut Context) {
    match state.dialogs.take() {
        Some(Chosen::Save(path, source)) => save(state, ctx, &path, &source),
        Some(Chosen::Open(path)) => load(state, appearance, ctx, &path),
        None => {}
    }
    let (title, message) = &state.problem;
    alert(ctx, Id::new("studio problem"), &mut state.problem_open, title, message, &["OK"]);
}

fn save(state: &mut State, ctx: &mut Context, path: &Path, source: &str) {
    match file::write(path, source) {
        Ok(path) => ctx.toast(Some(Icon::Download), format!("Saved {}", path.display())),
        Err(e) => {
            state.problem = ("The Theme Was Not Saved".into(), e);
            state.problem_open = true;
        }
    }
    ctx.request_repaint();
}

/// Puts the theme in `path` in place of the one being edited. A file that
/// cannot be read leaves it as it is.
pub fn load(state: &mut State, appearance: &mut usize, ctx: &mut Context, path: &Path) {
    let name = file::name(path);
    match file::read(path) {
        Ok(loaded) => {
            let settings = loaded.settings;
            settings.apply(&mut ctx.theme);
            state.editing = settings.theme_material.min(MATERIALS.len() - 1);
            *appearance = if settings.dark { 2 } else { 1 };
            let text = match loaded.skipped.as_slice() {
                [] => format!("Loaded {name}"),
                rest => format!("Loaded {name} without {}", rest.join(", ")),
            };
            ctx.toast(Some(Icon::Check), text);
        }
        Err(e) => {
            state.problem = (format!("{name} Was Not Loaded"), e);
            state.problem_open = true;
        }
    }
    ctx.request_repaint();
}
