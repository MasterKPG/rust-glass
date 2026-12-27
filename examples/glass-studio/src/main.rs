//! Glass Studio, the companion app of rust-glass: every component drawn live
//! with the code that draws it, and a studio to design materials and a theme.
//!
//! ```text
//! cargo run --release -p glass-studio
//! cargo run --release -p glass-studio -- --capture captures/glass-studio
//! ```
//!
//! `--capture DIR` renders the table, every component in light and dark, and
//! the studio to PNG without a window, and prints timings. `--preview DIR`
//! renders the pictures of the studio for the preview folder. `--sizes DIR`
//! renders at small window sizes, `--exact DIR` checks that frames drawn in
//! part match full ones, `--bench FILE` writes the frame budget and
//! `--compare BASE HEAD` compares two of them.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capture;
mod catalog;
mod code;
mod components;
mod select;
mod source;
mod stage;
mod studio;
mod table;
#[cfg(test)]
mod tests;
mod view;

use example_support::{Backdrop, Marks, art, flag, page_title, rig};
use rust_glass::input::Key;
use rust_glass::prelude::*;

use catalog::{Assets, Entry, Group};

/// Width of the sidebar, in points.
const SIDEBAR_WIDTH: f32 = 232.0;
/// Gap between the window edge, the sidebar and the page.
const MARGIN: f32 = 14.0;
/// Narrowest window with a sidebar. Below it a tab bar takes its place.
const NARROW: f32 = 720.0;
/// Room the tab bar takes at the bottom of a narrow window.
const TAB_BAR: f32 = 92.0;

/// What the window shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    /// The table of every component, or of one group.
    Components(Option<Group>),
    Studio,
    /// The settings of the sidebar as a page, in a narrow window.
    Look,
}

pub struct GlassStudio {
    pub entries: Vec<Entry>,
    pub place: Place,
    /// The component that is open, over the table.
    pub open: Option<view::State>,
    pub backdrop: Backdrop,
    pub studio: studio::State,
    pub table: table::State,
    pub marks: Marks,
    assets: Assets,
    /// Counts the components opened so far.
    visits: u64,
    /// Where the table was when a component opened.
    offset: Vec2,
    returning: Option<(usize, Id)>,
}

impl GlassStudio {
    fn new() -> Self {
        Self {
            entries: components::all(),
            place: Place::Components(None),
            open: None,
            backdrop: Backdrop::new(rig::RIBBONS),
            studio: Default::default(),
            table: Default::default(),
            marks: Default::default(),
            assets: Assets::default(),
            visits: 0,
            offset: Vec2::ZERO,
            returning: None,
        }
    }

    /// Opens a component. With `from`, its tile grows into the page.
    pub fn open(&mut self, entry: usize, from: Option<(Id, Vec2)>) {
        self.visits += 1;
        let mut state = view::State::new(entry, &self.entries[entry], &self.assets, self.visits);
        if let Some((key, offset)) = from {
            state.flight = Some(key);
            self.offset = offset;
        } else if let Some(before) = &self.open {
            // The switches stay as they are from one component to the next.
            (state.dark, state.touch) = (before.dark, before.touch);
        }
        self.returning = None;
        self.open = Some(state);
    }

    fn close(&mut self) {
        if let Some(open) = self.open.take() {
            self.returning = open.flight.map(|key| (open.entry, key));
            self.table.restore(self.offset);
        }
    }

    fn components(&mut self, ctx: &mut Context, group: Option<Group>, area: Rect, bottom: f32) {
        let app = table::App {
            entries: &self.entries,
            assets: self.assets,
            backdrop: &self.backdrop,
            returning: self.returning,
        };
        if let Some(open) = &mut self.open {
            let leave = view::show(open, &app, &mut self.table, &mut self.marks, ctx, area, bottom);
            match leave {
                Some(view::Leave::Back) => self.close(),
                Some(view::Leave::To(entry)) => self.open(entry, None),
                None => return,
            }
            ctx.request_relayout();
            return;
        }
        let area = Rect { min: area.min + vec2(4.0, 0.0), max: area.max - vec2(2.0, 0.0) };
        let insets = (MARGIN, bottom);
        if let Some(opened) = table::show(&mut self.table, &app, &mut self.marks, group, ctx, area, insets) {
            let key = Id::new(("tile flight", self.visits + 1));
            // Where the tile is now, for the page to grow it from.
            ctx.morph(key, table::flight_view(false), opened.tile);
            self.open(opened.entry, Some((key, opened.offset)));
            ctx.request_relayout();
        }
    }

    fn sidebar(&mut self, ctx: &mut Context, rect: Rect) {
        let mut items = vec![(Icon::Grid, "All Components")];
        items.extend(Group::ALL.map(|g| (g.icon(), g.name())));
        items.push((Icon::Palette, "Glass Studio"));
        let mut index = match self.place {
            Place::Components(None) | Place::Look => 0,
            Place::Components(Some(g)) => 1 + g as usize,
            Place::Studio => items.len() - 1,
        };
        Panel::new("sidebar", rect).corner(26.0).padding(12.0).show(ctx, |ui| {
            ui.padded(vec2(8.0, 4.0), |ui| ui.subheading("rust-glass"));
            ui.bottom(|ui| {
                ui.spacing = 6.0;
                ui.separator();
                self.backdrop.settings(ui);
            });
            // The pages scroll above the footer when the window is short.
            let mut pressed = false;
            ScrollArea::new().id("pages").fade(0.0, 16.0).show(ui, |ui| {
                pressed = nav_list(ui, &mut index, &items);
            });
            if pressed {
                self.go_to(match index {
                    0 => Place::Components(None),
                    i if i == items.len() - 1 => Place::Studio,
                    i => Place::Components(Some(Group::ALL[i - 1])),
                });
            }
        });
    }

    fn tabs(&mut self, ctx: &mut Context, screen: Rect) {
        const TABS: [(Icon, &str); 3] =
            [(Icon::Grid, "Components"), (Icon::Palette, "Studio"), (Icon::Sliders, "Appearance")];
        let mut tab = match self.place {
            Place::Components(_) => 0,
            Place::Studio => 1,
            Place::Look => 2,
        };
        let before = tab;
        let center = vec2(screen.center().x, screen.max.y - 46.0);
        let id = Id::new("page tabs");
        TabBar::new(&mut tab, &TABS).max_width(screen.width() - 24.0).show(ctx, id, center);
        if tab != before {
            self.go_to([Place::Components(None), Place::Studio, Place::Look][tab]);
            ctx.request_relayout();
        }
    }

    /// Changes the page and closes the component that is open.
    pub fn go_to(&mut self, place: Place) {
        self.open = None;
        self.returning = None;
        self.table.restore(Vec2::ZERO);
        self.place = place;
    }

    fn look(&mut self, ctx: &mut Context, area: Rect) {
        region(ctx, "look", area.shrink2(vec2(16.0, 24.0)), |ui| {
            page_title(ui, "Appearance");
            ui.card(|ui| self.backdrop.settings(ui));
        });
    }

    /// Makes everything that draws one of the images again.
    fn load(&mut self, ctx: &mut Context) {
        self.assets.photo = ctx.add_image(480, 480, art::cover(3, 480));
        self.table.reset();
        if let Some(open) = &mut self.open {
            open.show_example(open.example, &self.entries[open.entry], &self.assets);
        }
    }
}

impl App for GlassStudio {
    fn setup(&mut self, ctx: &mut Context) {
        self.load(ctx);
    }

    fn window_created(&mut self, window: &rust_glass::winit::window::Window) {
        self.studio.dialogs.attach(window);
    }

    fn images_lost(&mut self, ctx: &mut Context) {
        self.load(ctx);
        self.backdrop.images_lost();
    }

    fn update(&mut self, ctx: &mut Context, info: &FrameInfo) {
        self.backdrop.draw(ctx);
        let screen = ctx.screen;
        let narrow = screen.width() < NARROW;
        if self.place == Place::Look && !narrow {
            self.place = Place::Components(None);
        }
        let find = ctx.input.modifiers.command && ctx.input.take_key(Key::Char('f'));
        if find {
            if !matches!(self.place, Place::Components(_)) || self.open.is_some() {
                self.go_to(Place::Components(None));
            }
            self.table.focus_search();
        }
        let sidebar =
            Rect { min: vec2(MARGIN, MARGIN), max: vec2(MARGIN + SIDEBAR_WIDTH, screen.max.y - MARGIN) };
        let left = if narrow { 4.0 } else { sidebar.max.x + 4.0 };
        let page = Rect { min: vec2(left, 0.0), max: screen.max };
        let bottom = if narrow { TAB_BAR } else { 24.0 };
        match self.place {
            Place::Components(group) => self.components(ctx, group, page, bottom),
            Place::Studio => {
                let mut area = Rect { min: page.min + vec2(10.0, 0.0), max: page.max };
                if narrow {
                    area.max.y -= TAB_BAR - MARGIN;
                }
                studio::show(&mut self.studio, &mut self.backdrop.appearance, ctx, info, area);
            }
            Place::Look => self.look(ctx, page),
        }
        if narrow {
            self.tabs(ctx, screen);
        } else {
            self.sidebar(ctx, sidebar);
        }
        studio::files(&mut self.studio, &mut self.backdrop.appearance, ctx);
    }

    fn file_dropped(&mut self, ctx: &mut Context, path: &std::path::Path) {
        // A theme dropped on the window opens in the studio.
        if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("rs")) {
            self.go_to(Place::Studio);
            studio::load(&mut self.studio, &mut self.backdrop.appearance, ctx, path);
        } else {
            self.backdrop.file_dropped(ctx, path);
        }
    }
}

fn main() {
    example_support::exit_with(if let Some(result) = example_support::compare_flag() {
        result
    } else if let Some(file) = flag("--bench") {
        // The numbers on the page change from frame to frame, and with them
        // what it draws again at rest.
        studio::STILL_STATS.store(true, std::sync::atomic::Ordering::Relaxed);
        example_support::bench::run(&file, capture::interactions)
    } else if let Some(dir) = flag("--sizes") {
        rig::sizes::<GlassStudio>(&dir, &[(380, 620), (720, 620), (1000, 640)])
    } else if let Some(dir) = flag("--exact") {
        studio::STILL_STATS.store(true, std::sync::atomic::Ordering::Relaxed);
        rig::exact::<GlassStudio>(&dir)
    } else if let Some(dir) = flag("--capture") {
        capture::pages(&dir)
    } else if let Some(dir) = flag("--preview") {
        capture::preview(&dir)
    } else {
        run(
            Options {
                title: "Glass Studio".into(),
                size: (1180.0, 800.0),
                min_size: Some((380.0, 620.0)),
                ..Default::default()
            },
            GlassStudio::new(),
        )
    });
}
