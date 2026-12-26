//! Renders the slider and segmented control at the scale of the reference
//! footage and plays the same gestures. Writes PNG frames.
//!
//! cargo run --release -p showcase --bin reference -- captures

use rust_glass::headless::Headless;
use rust_glass::input::Event;
use rust_glass::prelude::*;

const PPP: f32 = 3.33;
/// White in Apple's clip of the segmented control.
const GUIDE_WHITE: u32 = 0xDDDDDD;

struct SliderScene {
    v: f32,
}

impl App for SliderScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.clear_color = Color::hex(0xD8D8D8);
        let c = ctx.screen.center();
        let w = 953.0 / PPP;
        let r = Rect::from_center_size(c + vec2(-2.0, 2.0), vec2(w, 36.0));
        region(ctx, "s", r, |ui| {
            ui.add(
                Slider::new(&mut self.v, 0.0..=1.0)
                    .width(w)
                    .tint(Color::hex(0x318DE2))
                    .track_color(Color::hex(0xC4C4C4))
                    .thumb_color(Color::hex(0xD9D9D9)),
            );
        });
    }
}

/// The Balance slider of iOS 27 Settings at its real scale, with a gray fill.
struct SettingsScene {
    v: f32,
    dark: bool,
    tint: Color,
}

impl App for SettingsScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let dark = self.dark;
        ctx.theme.dark = dark;
        ctx.clear_color = Color::hex(if dark { 0x000000 } else { 0xEFEFF4 });
        let screen = ctx.screen;
        let card = Rect { min: vec2(16.0, -40.0), max: vec2(screen.max.x - 16.0, 154.0 / 3.0) };
        ctx.background().fill(card, 0.0, Color::hex(if dark { 0x19191B } else { 0xFFFFFF }));
        let w = screen.width() - 74.0;
        let r = Rect::from_center_size(vec2(screen.center().x, 26.3), vec2(w, 32.0));
        region(ctx, "s", r, |ui| {
            let slider = Slider::new(&mut self.v, 0.0..=1.0).width(w).tint(self.tint);
            ui.add(slider);
        });
    }
}

/// Holds the thumb of the Settings slider still and saves it lifted.
fn settings(dir: &str) {
    for (name, dark, tint) in
        [("light", false, 0x9D9D9D), ("dark", true, 0x9D9D9D), ("blue", false, 0x007AFF)]
    {
        let (w, hh) = (1180, 200);
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let mut app = SettingsScene { v: 0.5, dark, tint: Color::hex(tint) };
        h.settle(&mut app, 1.0);
        let at = vec2(590.0, 79.0) / 3.0;
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerMoved(at)]);
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerDown]);
        for _ in 0..90 {
            h.step(&mut app, 1.0 / 60.0, &[]);
        }
        save(&h, w, hh, &format!("{dir}/settings_{name}.png"));
    }
}

/// One panel of glass over a flat color, the size of a menu.
struct FlatScene {
    back: Color,
    dark: bool,
    /// Draws control glass instead of menu glass.
    control: bool,
}

impl App for FlatScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = self.back;
        let material = if self.control { ctx.theme.regular } else { ctx.theme.thick };
        let area = Rect::from_center_size(ctx.screen.center(), vec2(250.0, 300.0));
        ctx.background().glass(&Glass::new(area, 25.0, material));
    }
}

/// Backdrops the recordings show glass on, light first.
const FLATS: [(u32, bool); 9] = [
    (0xC5C5C5, false),
    (0xFFFFFF, false),
    (0x4080C0, false),
    (0x000000, true),
    (0x1A1A1A, true),
    (0x00484A, true),
    (0x323232, true),
    (0x6C6C6C, true),
    (0xF5F5F5, true),
];

/// Renders panels of glass over flat colors, to compare edges and tones.
fn flat(dir: &str) {
    for (i, (back, dark)) in FLATS.into_iter().enumerate() {
        for (name, control) in [("thick", false), ("regular", true)] {
            let (w, hh) = (1180, 1200);
            let mut h = Headless::new(w, hh, 3.0).expect("gpu");
            h.settle(&mut FlatScene { back: Color::hex(back), dark, control }, 0.5);
            save(&h, w, hh, &format!("{dir}/flat_{name}_{i}.png"));
        }
    }
}

/// The Maps sheet at each of its three sizes, over a frame of the recording.
struct MapsScene {
    map: Vec<u8>,
    image: Option<ImageId>,
    stop: usize,
}

const MAPS: (u32, u32) = (1180, 2556);

impl App for MapsScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let map = &mut self.map;
        let id = *self.image.get_or_insert_with(|| ctx.add_image(MAPS.0, MAPS.1, std::mem::take(map)));
        let screen = ctx.screen;
        let whole = rect(0.0, 0.0, 1.0, 1.0);
        ctx.background().image(screen, 0.0, id, whole, Color::WHITE);
        const STOPS: [Detent; 3] = [Detent::Height(62.0), Detent::Medium, Detent::Large];
        Sheet::new("maps").size(1000.0, 0.0).detents(&STOPS, &mut self.stop).persistent().show(
            ctx,
            &mut true,
            |_| {},
        );
    }
}

/// Renders the Maps sheet over `frame`, a frame with the small sheet.
fn maps(dir: &str, frame: &str) {
    let map = image::open(frame).expect("read frame").to_rgba8().into_raw();
    for stop in 0..3 {
        let mut h = Headless::new(MAPS.0, MAPS.1, 3.0).expect("gpu");
        let mut app = MapsScene { map: map.clone(), image: None, stop };
        h.settle(&mut app, 2.0);
        save(&h, MAPS.0, MAPS.1, &format!("{dir}/maps_{stop}.png"));
    }
}

/// Two bars over the page of iOS 27 Music, at the place of its tab bar and
/// mini player, to compare the bend and the colors of their edges.
struct MusicScene {
    page: Vec<u8>,
    image: Option<ImageId>,
    material: Option<Material>,
}

impl App for MusicScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = true;
        let page = &mut self.page;
        let id = *self.image.get_or_insert_with(|| ctx.add_image(MAPS.0, MAPS.1, std::mem::take(page)));
        let screen = ctx.screen;
        ctx.background().image(screen, 0.0, id, rect(0.0, 0.0, 1.0, 1.0), Color::WHITE);
        let m = self.material.unwrap_or(ctx.theme.regular);
        for (name, top, bottom) in [("player", 2139.0, 2283.0), ("bar", 2307.0, 2492.0)] {
            let r = Rect { min: vec2(62.0, top) / 3.0, max: vec2(1118.0, bottom) / 3.0 };
            region(ctx, name, r, |ui| ui.glass(Id::new(name), r, Corner::Capsule, m, false));
        }
    }
}

/// Renders the bars over `page`, once for every line of `sets`: a name, then
/// changes to the material such as `refraction=20`.
fn music(dir: &str, page: &str, sets: &str) {
    let page = image::open(page).expect("read page").to_rgba8().into_raw();
    let mut h = Headless::new(MAPS.0, MAPS.1, 3.0).expect("gpu");
    let mut app = MusicScene { page, image: None, material: None };
    for line in std::fs::read_to_string(sets).expect("read sets").lines() {
        let mut words = line.split_whitespace();
        let Some(name) = words.next() else { continue };
        let mut m = Theme::default().regular;
        for word in words {
            let (key, value) = word.split_once('=').expect("key=value");
            let v: f32 = value.parse().expect("a number");
            match key {
                "refraction" => m.refraction = v,
                "depth" => m.depth = v,
                "outer" => m.outer_refraction = v,
                "outer_depth" => m.outer_depth = v,
                "dispersion" => m.dispersion = v,
                "corner" => m.corner_dispersion = v,
                "across" => m.across_dispersion = v,
                "blur" => m.blur = v,
                "haze" => m.haze = v,
                "haze_radius" => m.haze_radius = v,
                "saturation" => m.saturation = v,
                "lo" => m.dark_range.0 = v,
                "hi" => m.dark_range.1 = v,
                "slope" => m.range_slope.1 = v,
                "rim" => m.rim = v,
                "spill" => m.light_spill = v,
                "pinch" => m.pinch = v,
                "pinch_width" => m.pinch_width = v,
                _ => panic!("unknown key {key}"),
            }
        }
        app.material = Some(m);
        h.step(&mut app, 1.0 / 60.0, &[]);
        h.step(&mut app, 1.0 / 60.0, &[]);
        save(&h, MAPS.0, MAPS.1, &format!("{dir}/music_{name}.png"));
    }
}

/// The bar of Calendar: three buttons on one piece of glass, and the menu
/// that grows out of the first.
struct CalendarScene;

impl App for CalendarScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = true;
        ctx.clear_color = Color::BLACK;
        let screen = ctx.screen;
        let items = [BarItem::Icon(Icon::Layers), BarItem::Icon(Icon::Search), BarItem::Icon(Icon::Plus)];
        let mut bar = NavigationBar::new("calendar").top_inset(58.7).trailing(&items).group(0..3);
        bar = bar.edge_color(Color::BLACK);
        let bar = bar.show(ctx, screen);
        let id = Id::new("view");
        if bar.clicked == Some(0) {
            ctx.set_popup(id, true);
        }
        if let Some(source) = bar.source(0) {
            popup_from(ctx, id, source.into(), 250.0, |ui| {
                for label in ["Compact", "Stacked", "Details", "List"] {
                    ui.add(MenuItem::new(label));
                }
            });
        }
    }
}

/// Renders the Calendar bar, and its menu frame by frame as it closes.
fn calendar(dir: &str) {
    let (w, hh) = (1180, 1000);
    let mut h = Headless::new(w, hh, 3.0).expect("gpu");
    let mut app = CalendarScene;
    let mut step = |h: &mut Headless, events: &[Event]| h.step(&mut app, 1.0 / 60.0, events);
    step(&mut h, &[Event::PointerMoved(vec2(236.0, 80.0))]);
    step(&mut h, &[]);
    save(&h, w, hh, &format!("{dir}/calendar_bar.png"));
    step(&mut h, &[Event::PointerDown]);
    step(&mut h, &[Event::PointerUp]);
    for i in 0..90 {
        step(&mut h, &[]);
        if i < 18 {
            save(&h, w, hh, &format!("{dir}/calendar_open_{i:02}.png"));
        }
    }
    step(&mut h, &[Event::Key(rust_glass::input::Key::Escape)]);
    for i in 0..18 {
        step(&mut h, &[]);
        save(&h, w, hh, &format!("{dir}/calendar_close_{i:02}.png"));
    }
}

/// The segmented control of Apple's guide. The clip shows white as 221, so
/// the page and the thumb of its scene are 221. Other pages show the colors
/// that the control takes on its own.
struct SegmentScene {
    sel: usize,
    page: u32,
}

impl App for SegmentScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.clear_color = Color::hex(self.page);
        let w = 717.0 / PPP;
        let h = 150.0 / PPP;
        let k = h / 34.0;
        let r = Rect::from_min_size(vec2(142.0, 88.0) / PPP, vec2(w, h));
        region(ctx, "s", r, |ui| {
            let control = Segmented::new(&mut self.sel, &["For You", "Library"]).fit().width(w).scale(k);
            ui.add(if self.page == GUIDE_WHITE {
                control.thumb_color(Color::hex(GUIDE_WHITE))
            } else {
                control
            });
        });
    }
}

/// The tab groups of iOS 27 Safari at their real scale, in the colors that
/// the control takes on its own.
struct GroupsScene {
    sel: usize,
    dark: bool,
}

impl App for GroupsScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = Color::hex(if self.dark { 0x1A1D21 } else { 0xC8C9CB });
        let size = vec2(512.0, 144.0) / 3.0;
        region(ctx, "s", Rect::from_center_size(ctx.screen.center(), size), |ui| {
            let groups = Segmented::new(&mut self.sel, &["Private", "1 Tab"]);
            ui.add(groups.fit().width(size.x).scale(size.y / 34.0));
        });
    }
}

/// Renders the tab groups at rest and while the selection is held.
fn groups(dir: &str) {
    for (name, dark) in [("light", false), ("dark", true)] {
        let (w, hh) = (1180, 240);
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let mut app = GroupsScene { sel: 1, dark };
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/groups_{name}_rest.png"));
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerMoved(vec2(728.0, 120.0) / 3.0)]);
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerDown]);
        for _ in 0..60 {
            h.step(&mut app, 1.0 / 60.0, &[]);
        }
        save(&h, w, hh, &format!("{dir}/groups_{name}_held.png"));
    }
}

struct TabScene {
    sel: usize,
}

impl App for TabScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.clear_color = Color::hex(0xEFEFEF);
        let s = ctx.screen;
        let w = s.width();
        let mut p = ctx.background();
        let card = Rect { min: vec2(w * 0.052, -300.0), max: vec2(w * 0.948, 300.0) };
        p.gradient(s.expand(64.0), 0.0, Color::gray(0.92), Color::gray(0.55), vec2(0.0, 1.0));
        p.gradient(card, 0.0, Color::hex(0x09090B), Color::hex(0x4B4247), vec2(1.0, 0.0));
        p.shadow(
            Rect::from_center_size(vec2(w * 0.72, 40.0), vec2(90.0, 60.0)),
            Corner::Capsule,
            30.0,
            Color::white(0.45),
        );
        let leaf = Rect::from_center_size(vec2(w * 0.585, -8.0), vec2(80.0, 74.0));
        p.fill(leaf, Corner::Capsule, Color::hex(0xF4F0EA));
        p.arc(vec2(w * 0.2, 76.0), 78.0, 3.0, 3.5, 2.6, Color::hex(0xFF9A6A), Color::hex(0x4FC3FF));
        p.fill(Rect { min: vec2(w * 0.5, 74.0), max: vec2(w * 0.96, 300.0) }, 0.0, Color::gray(0.42));
        TabBar::new(
            &mut self.sel,
            &[
                (Icon::Home, "Today"),
                (Icon::Plane, "Games"),
                (Icon::Layers, "Apps"),
                (Icon::Grid, "Arcade"),
                (Icon::Search, "Search"),
            ],
        )
        .show_at(ctx, Id::new("tabs"), vec2(w * 0.5, 106.0 / 2.135));
    }
}

/// A tab bar over App Store like content, at the scale and the place of the
/// iOS 27 clips in `references/Liquid Glass iOS27 reference`: 3 pixels per
/// point, a bar 353 points wide.
struct StoreScene {
    sel: usize,
    dark: bool,
}

impl App for StoreScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        let (bg, fg) = if self.dark { (Color::BLACK, Color::WHITE) } else { (Color::WHITE, Color::BLACK) };
        ctx.clear_color = bg;
        let w = ctx.screen.width();
        let mut p = ctx.background();
        p.fill(
            Rect::from_min_size(vec2(20.5, -10.0), vec2(61.0, 41.0)),
            Corner::Capsule,
            Color::hex(0xF5A31B),
        );
        p.fill(Rect::from_min_size(vec2(34.0, -4.0), vec2(33.0, 28.0)), Corner::Capsule, bg);
        let big = ctx.text.layout("This Week's Favourites", &TextStyle::new(22.0).weight(Weight::Bold));
        let top = ctx.text.layout("with friends", &TextStyle::new(17.0).weight(Weight::Medium));
        let small = ctx.text.layout("Share the moment", &TextStyle::new(12.0).weight(Weight::Medium));
        let mut p = ctx.background();
        p.text(vec2(20.5, 81.0), &big, fg);
        p.text(vec2(92.0, -8.0), &top, fg);
        p.text(vec2(92.0, 16.0), &small, Color::gray(0.55));
        TabBar::new(
            &mut self.sel,
            &[
                (Icon::Home, "Today"),
                (Icon::Plane, "Games"),
                (Icon::Layers, "Apps"),
                (Icon::Grid, "Arcade"),
                (Icon::Search, "Search"),
            ],
        )
        .max_width(STORE_BAR_WIDTH)
        .show_at(ctx, Id::new("tabs"), vec2(w * 0.5, STORE_BAR_Y));
    }
}

const STORE_PPP: f32 = 3.0;
const STORE_BAR_Y: f32 = 58.2;
const STORE_BAR_WIDTH: f32 = 353.0;
/// The distance between two tabs of the clips.
const STORE_PITCH: f32 = 64.75;

/// Plays a press, a hold, a drag across two tabs and a release, and writes
/// every other frame (30 per second) to `dir/store_NAME/`. The clips have 3
/// pixels per point; other scales show the bar as desktop screens do.
fn store(dir: &str, dark: bool, ppp: f32) {
    let size = |px: f32| (px * ppp / STORE_PPP).round() as u32;
    let (w, hh) = (size(1180.0), size(330.0));
    let mut h = Headless::new(w, hh, ppp).expect("gpu");
    h.ctx.theme.adaptive = false;
    h.ctx.theme.accent = Color::hex(0x0A84FF);
    let mut app = StoreScene { sel: 2, dark };
    let name = if dark { "dark" } else { "light" };
    let folder = format!("{dir}/store_{name}");
    std::fs::create_dir_all(&folder).expect("create output directory");
    let dt = 1.0 / 60.0;
    let cx = w as f32 / ppp * 0.5;
    let tab = |i: f32| vec2(cx + (i - 2.0) * STORE_PITCH, STORE_BAR_Y);
    h.settle(&mut app, 1.0);
    let mut frame = 0;
    let mut run = |h: &mut Headless, app: &mut StoreScene, events: Vec<Event>| {
        h.step(app, dt, &events);
        if frame % 2 == 0 {
            save(h, w, hh, &format!("{folder}/{:04}.png", frame / 2));
        }
        frame += 1;
    };
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    run(&mut h, &mut app, vec![Event::PointerMoved(tab(2.0))]);
    for _ in 0..9 {
        run(&mut h, &mut app, vec![]);
    }
    run(&mut h, &mut app, vec![Event::PointerDown]);
    for _ in 0..23 {
        run(&mut h, &mut app, vec![]);
    }
    // Two tabs to the left in about half a second, as in the clip.
    for i in 1..=32 {
        let t = ease(i as f32 / 32.0);
        run(&mut h, &mut app, vec![Event::PointerMoved(tab(2.0 - 2.0 * t))]);
    }
    for _ in 0..30 {
        run(&mut h, &mut app, vec![]);
    }
    for i in 1..=16 {
        let t = ease(i as f32 / 16.0);
        run(&mut h, &mut app, vec![Event::PointerMoved(tab(1.0 * t))]);
    }
    run(&mut h, &mut app, vec![Event::PointerUp]);
    for _ in 0..50 {
        run(&mut h, &mut app, vec![]);
    }
    // A tap on another tab.
    run(&mut h, &mut app, vec![Event::PointerMoved(tab(3.0))]);
    run(&mut h, &mut app, vec![Event::PointerDown]);
    for _ in 0..5 {
        run(&mut h, &mut app, vec![]);
    }
    run(&mut h, &mut app, vec![Event::PointerUp]);
    for _ in 0..60 {
        run(&mut h, &mut app, vec![]);
    }
}

/// Tab bar at the scale of the third clip, at one transparency setting.
fn tabs(dir: &str, name: &str, frost: f32) {
    let (w, hh, ppp) = (960, 230, 2.135);
    let mut h = Headless::new(w, hh, ppp).expect("gpu");
    h.ctx.theme.glass_tint = frost;
    h.ctx.theme.adaptive = false;
    h.ctx.theme.accent = Color::hex(0x0068F0);
    let mut app = TabScene { sel: 4 };
    let dt = 1.0 / 60.0;
    let at = |x: f32| vec2(x, 106.0) / ppp;
    h.settle(&mut app, 1.0);
    save(&h, w, hh, &format!("{dir}/tab_{name}_rest.png"));
    h.step(&mut app, dt, &[Event::PointerMoved(at(808.0))]);
    h.step(&mut app, dt, &[Event::PointerDown]);
    for _ in 0..40 {
        h.step(&mut app, dt, &[]);
    }
    save(&h, w, hh, &format!("{dir}/tab_{name}_lift.png"));
    for i in 0..36 {
        let x = 808.0 - 253.0 * (i as f32 / 35.0);
        h.step(&mut app, dt, &[Event::PointerMoved(at(x))]);
    }
    for _ in 0..30 {
        h.step(&mut app, dt, &[]);
    }
    save(&h, w, hh, &format!("{dir}/tab_{name}_between.png"));
    for i in 0..12 {
        let x = 555.0 + 92.0 * (i as f32 / 11.0);
        h.step(&mut app, dt, &[Event::PointerMoved(at(x))]);
    }
    for _ in 0..40 {
        h.step(&mut app, dt, &[]);
    }
    save(&h, w, hh, &format!("{dir}/tab_{name}_on.png"));
}

fn save(h: &Headless, w: u32, hgt: u32, path: &str) {
    let px = h.pixels();
    image::save_buffer(path, &px, w, hgt, image::ColorType::Rgba8).expect("write png");
}

/// The menu of the address bar of Safari, with its two submenus.
#[derive(Default)]
struct SafariScene {
    dark: bool,
    rows: [Rect; 2],
}

impl App for SafariScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = Color::hex(if self.dark { 0x323232 } else { 0xC5C5C5 });
        let bar = Rect { min: vec2(75.0, 270.0), max: vec2(325.0, 328.7) };
        let rows = &mut self.rows;
        popup_from(
            ctx,
            Id::new("menu"),
            PopupFrom::Fill { rect: bar, corner: Corner::Capsule },
            250.0,
            |ui| {
                for (icon, label) in
                    [(Icon::Share, "Share"), (Icon::Link, "Copy"), (Icon::Mic, "Voice Search")]
                {
                    ui.add(MenuItem::new(label).icon(icon));
                }
                ui.separator();
                let one = |ui: &mut Ui| {
                    ui.add(MenuItem::new("1 Tab").icon(Icon::Phone).checked(true));
                };
                rows[0] = MenuItem::new("Switch Tab Groups")
                    .icon(Icon::Copy)
                    .submenu(ui, |ui| {
                        one(ui);
                        ui.add(MenuItem::new("Private").icon(Icon::Eye));
                    })
                    .rect;
                rows[1] = MenuItem::new("Move to Tab Group")
                    .icon(Icon::Compose)
                    .submenu(ui, |ui| {
                        ui.add(MenuItem::new("New Tab Group").icon(Icon::Plus));
                        ui.separator();
                        one(ui);
                    })
                    .rect;
                ui.separator();
                ui.add(MenuItem::new("Close Tab").icon(Icon::Close).destructive());
            },
        );
    }
}

/// Renders both submenus open, and the second as it opens and closes.
fn safari(dir: &str) {
    let (w, hh) = (1180, 1200);
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let mut app = SafariScene { dark, ..SafariScene::default() };
        h.ctx.set_popup(Id::new("menu"), true);
        h.settle(&mut app, 2.0);
        save(&h, w, hh, &format!("{dir}/safari_{tone}.png"));
        for (i, name) in [(1, "move"), (0, "switch")] {
            let row = app.rows[i].center();
            let press = [Event::PointerMoved(row), Event::PointerDown];
            for event in press.into_iter().chain([Event::PointerUp]) {
                h.step(&mut app, 1.0 / 60.0, &[event]);
            }
            for n in 0..60 {
                h.step(&mut app, 1.0 / 60.0, &[]);
                if n < 24 && i == 1 {
                    save(&h, w, hh, &format!("{dir}/safari_{tone}_open_{n:02}.png"));
                }
            }
            save(&h, w, hh, &format!("{dir}/safari_{tone}_{name}.png"));
            h.step(&mut app, 1.0 / 60.0, &[Event::Key(rust_glass::input::Key::Escape)]);
            for n in 0..60 {
                h.step(&mut app, 1.0 / 60.0, &[]);
                if n < 30 && i == 1 {
                    save(&h, w, hh, &format!("{dir}/safari_{tone}_close_{n:02}.png"));
                }
            }
        }
    }
}

/// The address bar of Safari that lifts out of the page with its menu.
struct LiftScene {
    dark: bool,
}

impl App for LiftScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = Color::hex(if self.dark { 0x0E0F11 } else { 0xFDFDFD });
        region(ctx, "bar", rust_glass::geometry::rect(0.0, 0.0, 393.3, 466.0), |ui| {
            let regular = ui.ctx.theme.regular;
            let color = ui.surface.text_color();
            for (x, icon) in [(57.5, Icon::ChevronLeft), (335.0, Icon::Copy)] {
                let circle = Rect::from_center_size(vec2(x, 442.0), Vec2::splat(48.0));
                ui.painter().glass(&Glass::new(circle, Corner::Capsule, regular));
                ui.painter().icon(circle.center(), 21.0, icon, color);
            }
            let bar = Rect { min: vec2(90.0, 418.0), max: vec2(303.0, 466.0) };
            let r = ui.interact(Id::new("address"), bar, Sense::Click);
            let name = ui.layout_text("yarbini.com", &TextStyle::new(17.0).weight(Weight::Medium));
            let draw = |p: &mut rust_glass::paint::Painter, at: Rect| {
                p.glass(&Glass::new(at, Corner::Capsule, regular));
                p.icon(vec2(at.min.x + 25.0, at.center().y), 20.0, Icon::Filter, color);
                p.icon(vec2(at.max.x - 23.0, at.center().y), 20.0, Icon::Search, color);
                p.text(at.center() - name.size * 0.5, &name, color);
            };
            if !ContextMenu::shown(ui.ctx, &r) {
                draw(&mut ui.painter(), bar);
            }
            ContextMenu::new(&r).lift(draw).show(ui.ctx, |ui| {
                for (icon, label) in
                    [(Icon::Share, "Share"), (Icon::Link, "Copy"), (Icon::Mic, "Voice Search")]
                {
                    ui.add(MenuItem::new(label).icon(icon));
                }
                ui.separator();
                ui.add(MenuItem::new("Switch Tab Groups").icon(Icon::Copy).chevron());
                ui.add(MenuItem::new("Move to Tab Group").icon(Icon::Compose).chevron());
                ui.separator();
                ui.add(MenuItem::new("Close Tab").icon(Icon::Close).destructive());
            });
        });
    }
}

/// Every frame of the address bar as it lifts and as it comes back.
fn lift(dir: &str) {
    let (w, hh) = (1180, 1398);
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let mut app = LiftScene { dark };
        h.settle(&mut app, 1.0);
        let away = [Event::Key(rust_glass::input::Key::Escape)];
        let on = [Event::PointerMoved(vec2(196.0, 442.0)), Event::SecondaryDown];
        for (name, events) in [("open", &on[..]), ("close", &away[..])] {
            h.step(&mut app, 1.0 / 60.0, events);
            for n in 0..26 {
                save(&h, w, hh, &format!("{dir}/lift_{tone}_{name}_{n:02}.png"));
                h.step(&mut app, 1.0 / 60.0, &[]);
            }
            h.settle(&mut app, 1.0);
            save(&h, w, hh, &format!("{dir}/lift_{tone}_{name}_done.png"));
        }
    }
}

/// The page dots of Weather over a flat color.
struct DotsScene {
    back: u32,
    page: usize,
}

impl App for DotsScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = true;
        ctx.clear_color = Color::hex(self.back);
        region(ctx, "dots", rust_glass::geometry::rect(31.0, 9.3, 104.0, 48.0), |ui| {
            ui.add(PageDots::new(&mut self.page, 4).first_icon(Icon::Location));
        });
    }
}

/// At rest and held over warm and dark colors, cut like the device frames.
fn dots(dir: &str) {
    for (name, back, page) in [("warm", 0xA39080, 0), ("dark", 0x334254, 2)] {
        let mut h = Headless::new(500, 200, 3.0).expect("gpu");
        let mut app = DotsScene { back, page };
        h.settle(&mut app, 1.0);
        save(&h, 500, 200, &format!("{dir}/dots_{name}.png"));
        let at = vec2(31.0 + 25.0 + 18.0 * page as f32, 33.3);
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerMoved(at), Event::PointerDown]);
        for _ in 0..40 {
            h.step(&mut app, 1.0 / 60.0, &[]);
        }
        save(&h, 500, 200, &format!("{dir}/dots_{name}_held.png"));
    }
}

/// The tabs of Photos with the search circle beside them.
struct SearchScene {
    dark: bool,
    tab: usize,
    query: String,
}

impl App for SearchScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = if self.dark { Color::BLACK } else { Color::WHITE };
        let tabs = [(Icon::Photo, "Library"), (Icon::Layers, "Collections")];
        TabBar::new(&mut self.tab, &tabs).search(&mut self.query, "Search your library...").show(
            ctx,
            Id::new("tabs"),
            vec2(197.0, 314.0),
        );
    }
}

/// The circle pressed, then every frame it takes to open and to close.
fn search(dir: &str) {
    let (w, hh) = (1180, 1100);
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let mut app = SearchScene { dark, tab: 1, query: String::new() };
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/search_{tone}_rest.png"));
        for name in ["open", "close"] {
            let at = Event::PointerMoved(vec2(347.0, 314.0));
            h.step(&mut app, 1.0 / 60.0, &[at, Event::PointerDown]);
            for _ in 0..14 {
                h.step(&mut app, 1.0 / 60.0, &[]);
            }
            save(&h, w, hh, &format!("{dir}/search_{tone}_{name}_held.png"));
            h.step(&mut app, 1.0 / 60.0, &[Event::PointerUp]);
            for n in 0..24 {
                save(&h, w, hh, &format!("{dir}/search_{tone}_{name}_{n:02}.png"));
                h.step(&mut app, 1.0 / 60.0, &[]);
            }
            h.settle(&mut app, 1.0);
            save(&h, w, hh, &format!("{dir}/search_{tone}_{name}_done.png"));
        }
    }
}

/// A bar with four tabs beside its search circle, as in Phone: at rest, while
/// the last tab is held, and let go, one PNG per frame.
struct PhoneScene {
    dark: bool,
    tab: usize,
    query: String,
}

impl App for PhoneScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = if self.dark { Color::BLACK } else { Color::WHITE };
        let screen = ctx.screen;
        let mut p = ctx.background();
        for (i, hue) in [0.0, 0.1, 0.55, 0.6, 0.8].into_iter().enumerate() {
            let at = vec2(30.0 + i as f32 * 80.0, 50.0 + (i % 2) as f32 * 16.0);
            p.fill(
                Rect::from_center_size(at, vec2(56.0, 56.0)),
                Corner::Capsule,
                Color::from_hsv(hue, 0.5, 0.9),
            );
        }
        p.fill(Rect::from_min_size(vec2(0.0, 74.0), vec2(screen.width(), 0.7)), 0.0, Color::gray(0.5));
        let tabs = [
            (Icon::Star, "Favorites"),
            (Icon::Clock, "Calls"),
            (Icon::Folder, "Contacts"),
            (Icon::Grid, "Keypad"),
        ];
        let bar = TabBar::new(&mut self.tab, &tabs).max_width(353.0);
        bar.search(&mut self.query, "Search").show(ctx, Id::new("tabs"), vec2(197.0, 56.0));
    }
}

fn phone(dir: &str) {
    let (w, hh) = (1180, 336);
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let mut app = PhoneScene { dark, tab: 3, query: String::new() };
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/phone_{tone}_rest.png"));
        let dt = 1.0 / 60.0;
        h.step(&mut app, dt, &[Event::PointerMoved(vec2(246.0, 56.0)), Event::PointerDown]);
        for n in 0..40 {
            save(&h, w, hh, &format!("{dir}/phone_{tone}_down_{n:02}.png"));
            h.step(&mut app, dt, &[]);
        }
        h.step(&mut app, dt, &[Event::PointerUp]);
        for n in 0..40 {
            save(&h, w, hh, &format!("{dir}/phone_{tone}_up_{n:02}.png"));
            h.step(&mut app, dt, &[]);
        }
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/phone_{tone}_after.png"));
    }
}

/// Buttons in a glass container at a few distances: at rest, while the middle
/// one is pressed, held and let go, and two drops that meet, stop and part,
/// one PNG per frame.
struct ContainerScene {
    dark: bool,
    gap: f32,
    spacing: f32,
    /// Shows the two drops this far apart instead of the buttons.
    drops: Option<f32>,
    /// Shows two more buttons.
    more: bool,
}

impl App for ContainerScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = Color::hex(if self.dark { 0x272628 } else { 0xFFFFFF });
        let screen = ctx.screen;
        for i in 0..12 {
            let x = i as f32 * 24.0;
            let stripe = Rect::from_min_size(vec2(x, 0.0), vec2(12.0, screen.height()));
            let color = Color::from_hsv(i as f32 / 12.0, 0.7, 0.9).alpha(0.35);
            ctx.background().fill(stripe, 0.0, color);
        }
        region(ctx, "page", rust_glass::geometry::rect(20.0, 30.0, 220.0, 60.0), |ui| {
            GlassContainer::new("tools").spacing(self.spacing).show(ui, |ui| match self.drops {
                None => {
                    ui.horizontal(|ui| {
                        ui.spacing = self.gap;
                        let icons = [Icon::Pencil, Icon::Copy, Icon::Share, Icon::Trash];
                        for icon in &icons[..if self.more { 4 } else { 2 }] {
                            ui.add(Button::icon_only(*icon));
                        }
                    });
                }
                Some(gap) => {
                    let m = ui.ctx.theme.regular;
                    for (i, x) in [30.0, 74.0 + gap].into_iter().enumerate() {
                        let drop = Rect::from_min_size(vec2(x, 30.0), vec2(44.0, 44.0));
                        ui.glass(Id::new(("drop", i)), drop, Corner::Capsule, m, false);
                    }
                }
            });
        });
    }
}

fn container(dir: &str) {
    let (w, hh) = (780, 330);
    let dt = 1.0 / 60.0;
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        for (gap, spacing) in [(4.0, 16.0), (8.0, 24.0), (10.0, 16.0)] {
            let name = format!("{dir}/container_{tone}_{gap}_{spacing}");
            let mut app = ContainerScene { dark, gap, spacing, drops: None, more: true };
            h.settle(&mut app, 1.0);
            save(&h, w, hh, &format!("{name}_rest.png"));
            let at = Event::PointerMoved(vec2(20.0 + 36.0 * 1.5 + gap, 48.0));
            h.step(&mut app, dt, &[at, Event::PointerDown]);
            for n in 0..36 {
                save(&h, w, hh, &format!("{name}_down_{n:02}.png"));
                h.step(&mut app, dt, &[]);
            }
            h.step(&mut app, dt, &[Event::PointerUp]);
            for n in 0..36 {
                save(&h, w, hh, &format!("{name}_up_{n:02}.png"));
                h.step(&mut app, dt, &[]);
            }
            h.settle(&mut app, 1.0);
            save(&h, w, hh, &format!("{name}_after.png"));
        }
        // Together in half a second, a stop close by, on until they touch,
        // and apart again.
        let mut app = ContainerScene { dark, gap: 0.0, spacing: 24.0, drops: Some(30.0), more: false };
        h.settle(&mut app, 1.0);
        let path = [(30.0, 14.0, 12), (14.0, 14.0, 24), (14.0, -6.0, 18), (-6.0, 40.0, 24), (40.0, 40.0, 24)];
        let mut n = 0;
        for (from, to, frames) in path {
            for k in 1..=frames {
                app.drops = Some(from + (to - from) * k as f32 / frames as f32);
                h.step(&mut app, dt, &[]);
                save(&h, w, hh, &format!("{dir}/drops_{tone}_{n:03}.png"));
                n += 1;
            }
        }
    }
}

/// Two buttons that split off the two beside them and flow back, and buttons
/// slid together and apart, one PNG per frame.
fn more(dir: &str) {
    let (w, hh) = (780, 330);
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        for spacing in [16.0, 24.0, 40.0] {
            let mut app = ContainerScene { dark, gap: 10.0, spacing, drops: None, more: false };
            h.settle(&mut app, 1.0);
            for (way, more) in [("in", true), ("out", false)] {
                app.more = more;
                for n in 0..60 {
                    h.step(&mut app, 1.0 / 60.0, &[]);
                    save(&h, w, hh, &format!("{dir}/more_{tone}_{spacing}_{way}_{n:02}.png"));
                }
                h.settle(&mut app, 1.0);
            }
        }
        let mut app = ContainerScene { dark, gap: 16.0, spacing: 24.0, drops: None, more: true };
        h.settle(&mut app, 1.0);
        for n in 0..100 {
            // To 5 points in half a second, a rest, and back.
            let t = n as f32;
            app.gap = 16.0 - 11.0 * (t / 30.0).min(1.0) + 11.0 * ((t - 60.0) / 30.0).clamp(0.0, 1.0);
            h.step(&mut app, 1.0 / 60.0, &[]);
            save(&h, w, hh, &format!("{dir}/slide_{tone}_{n:03}.png"));
        }
    }
}

/// The date and time pickers of a new event in Calendar.
struct PickerScene {
    dark: bool,
    clock: bool,
    date: Date,
    time: Time,
}

impl App for PickerScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.theme.accent = Color::hex(if self.dark { 0xFF383D } else { 0xFF3135 });
        ctx.clear_color = Color::hex(if self.dark { 0x272628 } else { 0xFFFFFF });
        let top = if self.clock { 81.0 } else { 93.0 };
        region(ctx, "picker", rust_glass::geometry::rect(48.0, top, 313.0, 400.0), |ui| {
            if self.clock {
                ui.add(TimePicker::new(&mut self.time).minute_step(5));
            } else {
                ui.add(DatePicker::new(&mut self.date));
            }
        });
    }
}

/// The calendar, the fade to the wheels, and the clock, cut like the device
/// frames from 560 pixels down.
fn picker(dir: &str) {
    let (w, hh) = (1180, 1500);
    for (tone, dark) in [("light", false), ("dark", true)] {
        let mut h = Headless::new(w, hh, 3.0).expect("gpu");
        let (date, time) = (Date::new(2026, 12, 22), Time::new(17, 0));
        let mut app = PickerScene { dark, clock: false, date, time };
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/picker_{tone}_calendar.png"));
        let title = vec2(110.0, 115.6);
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerMoved(title), Event::PointerDown]);
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerUp]);
        for n in 0..16 {
            h.step(&mut app, 1.0 / 60.0, &[]);
            if n == 6 {
                save(&h, w, hh, &format!("{dir}/picker_{tone}_fade.png"));
            }
        }
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/picker_{tone}_wheels.png"));
        app.clock = true;
        h.settle(&mut app, 1.0);
        save(&h, w, hh, &format!("{dir}/picker_{tone}_time.png"));
    }
}

/// A wheel of years thrown over a few rows, into its last row and let go
/// between two rows, one PNG per frame, to follow the text through the end of
/// the motion.
fn wheel(dir: &str, ppp: f32) {
    struct Years(usize);
    impl App for Years {
        fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
            ctx.theme.dark = false;
            ctx.clear_color = Color::WHITE;
            region(ctx, "wheel", rust_glass::geometry::rect(0.0, 0.0, 120.0, 216.0), |ui| {
                let years = WheelColumn::new(&mut self.0, 40, |i| (2010 + i).to_string());
                ui.add(WheelPicker::new().column(years));
            });
        }
    }
    let (w, hh) = ((120.0 * ppp) as u32, (216.0 * ppp) as u32);
    // The first row, how far the finger moves up, in how many frames, and how
    // many frames it then rests.
    let throws = [
        ("throw", 10, 70.0, 6, 0),
        ("end", 34, 90.0, 5, 0),
        ("between", 10, 45.0, 10, 20),
        ("past", 38, 100.0, 8, 0),
    ];
    for (name, first, pull, frames, rest) in throws {
        let folder = format!("{dir}/wheel_{name}");
        std::fs::create_dir_all(&folder).expect("create output directory");
        let mut h = Headless::new(w, hh, ppp).expect("gpu");
        let mut app = Years(first);
        h.settle(&mut app, 1.0);
        let at = |t: f32| vec2(60.0, 150.0 - pull * t);
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerMoved(at(0.0)), Event::PointerDown]);
        for i in 1..=frames {
            h.step(&mut app, 1.0 / 60.0, &[Event::PointerMoved(at(i as f32 / frames as f32))]);
        }
        for _ in 0..rest {
            h.step(&mut app, 1.0 / 60.0, &[]);
        }
        h.step(&mut app, 1.0 / 60.0, &[Event::PointerUp]);
        for n in 0..200 {
            save(&h, w, hh, &format!("{folder}/{n:04}.png"));
            h.step(&mut app, 1.0 / 60.0, &[]);
        }
    }
}

/// Three rows of Mail with actions behind them.
struct SwipeScene {
    dark: bool,
    rows: Vec<usize>,
}

impl App for SwipeScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        ctx.theme.dark = self.dark;
        ctx.clear_color = if self.dark { Color::BLACK } else { Color::WHITE };
        let leading = [
            SwipeAction::new(Icon::Mail, "Read").tint(Color::BLUE),
            SwipeAction::new(Icon::Clock, "Remind Me").tint(Color::INDIGO),
        ];
        let trailing = [
            SwipeAction::new(Icon::Trash, "Trash").destructive(),
            SwipeAction::new(Icon::Flag, "Flag").tint(Color::ORANGE),
            SwipeAction::new(Icon::Ellipsis, "More"),
        ];
        let mut deleted = None;
        region(ctx, "list", rust_glass::geometry::rect(0.0, 0.0, 1180.0 / 3.0, 400.0), |ui| {
            ui.spacing = 0.0;
            for &i in &self.rows {
                let row = SwipeActions::new(i).leading(&leading).trailing(&trailing);
                let picked = row.show(ui, |ui, lifted| {
                    let rect = ui.allocate(vec2(ui.available_width(), 105.0));
                    let color = ui.surface.text_color();
                    let line = ui.surface.separator_color().fade(1.0 - lifted);
                    let name = ui.layout_text(&format!("Message {i}"), &TextStyle::new(17.0));
                    let mut p = ui.painter();
                    p.fill(Rect::from_min_size(rect.min + vec2(34.0, 12.0), vec2(44.0, 44.0)), 10.0, color);
                    p.text(rect.min + vec2(88.0, 12.0), &name, color);
                    let min = vec2(rect.min.x + 88.0, rect.max.y - 0.5);
                    p.fill(Rect { min, max: rect.max }, 0.0, line);
                });
                if picked.trailing == Some(0) {
                    deleted = Some(i);
                }
            }
        });
        self.rows.retain(|&i| Some(i) != deleted);
    }
}

/// Drags the second row by each distance, slowly, and then deletes it.
fn swipe(dir: &str) {
    let (w, hh) = (1180, 960);
    let dt = 1.0 / 60.0;
    for (tone, dark) in [("light", false), ("dark", true)] {
        for (name, from, to) in [("lead", 30.0, 250.0), ("trail", 385.0, 20.0)] {
            let mut h = Headless::new(w, hh, 3.0).expect("gpu");
            let mut app = SwipeScene { dark, rows: vec![1, 2, 3] };
            h.settle(&mut app, 1.0);
            h.step(&mut app, dt, &[Event::PointerMoved(vec2(from, 160.0)), Event::PointerDown]);
            for n in 0..=72 {
                let x = from + (to - from) * n as f32 / 72.0;
                h.step(&mut app, dt, &[Event::PointerMoved(vec2(x, 160.0))]);
                if n % 6 == 0 {
                    save(&h, w, hh, &format!("{dir}/swipe_{tone}_{name}_{n:02}.png"));
                }
            }
            for n in 0..30 {
                h.step(&mut app, dt, if n == 0 { &[Event::PointerUp] } else { &[] });
                if n % 3 == 0 {
                    save(&h, w, hh, &format!("{dir}/swipe_{tone}_{name}_up_{n:02}.png"));
                }
            }
        }
    }
}

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "captures".into());
    std::fs::create_dir_all(&dir).expect("create output directory");
    if std::env::args().nth(2).as_deref() == Some("settings") {
        settings(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("groups") {
        groups(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("safari") {
        safari(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("swipe") {
        swipe(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("lift") {
        lift(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("phone") {
        phone(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("search") {
        search(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("container") {
        container(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("more") {
        more(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("picker") {
        picker(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("wheel") {
        wheel(&dir, std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(3.0));
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("dots") {
        dots(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("flat") {
        flat(&dir);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("calendar") {
        calendar(&dir);
        return;
    }
    if let (Some("maps"), Some(frame)) = (std::env::args().nth(2).as_deref(), std::env::args().nth(3)) {
        maps(&dir, &frame);
        return;
    }
    if let (Some("music"), Some(page), Some(sets)) =
        (std::env::args().nth(2).as_deref(), std::env::args().nth(3), std::env::args().nth(4))
    {
        music(&dir, &page, &sets);
        return;
    }
    if std::env::args().nth(2).as_deref() == Some("store") {
        let ppp = std::env::args().nth(3).and_then(|s| s.parse().ok()).unwrap_or(STORE_PPP);
        store(&dir, false, ppp);
        store(&dir, true, ppp);
        return;
    }

    let (w, hh) = (1080, 318);
    let mut h = Headless::new(w, hh, PPP).expect("gpu");
    println!("{}", h.describe());
    let mut app = SliderScene { v: 0.54 };
    h.settle(&mut app, 1.0);
    save(&h, w, hh, &format!("{dir}/slider_rest.png"));
    let dt = 1.0 / 60.0;
    let at = |x: f32| vec2(x, 160.0) / PPP;
    h.step(&mut app, dt, &[Event::PointerMoved(at(590.0))]);
    h.step(&mut app, dt, &[Event::PointerDown]);
    for i in 0..40 {
        h.step(&mut app, dt, &[]);
        if i == 4 {
            save(&h, w, hh, &format!("{dir}/slider_mid.png"));
        }
    }
    save(&h, w, hh, &format!("{dir}/slider_lift.png"));
    for i in 0..12 {
        h.step(&mut app, dt, &[Event::PointerMoved(at(590.0 - 30.0 * i as f32))]);
    }
    save(&h, w, hh, &format!("{dir}/slider_fast.png"));
    for i in 0..10 {
        h.step(&mut app, dt, &[]);
        if i == 7 {
            save(&h, w, hh, &format!("{dir}/slider_stop.png"));
        }
    }

    let (w, hh) = (1080, 334);
    let mut h = Headless::new(w, hh, PPP).expect("gpu");
    let mut app = SegmentScene { sel: 0, page: GUIDE_WHITE };
    h.settle(&mut app, 1.0);
    save(&h, w, hh, &format!("{dir}/seg_rest.png"));
    h.step(&mut app, dt, &[Event::PointerMoved(at(320.0))]);
    h.step(&mut app, dt, &[Event::PointerDown]);
    for _ in 0..40 {
        h.step(&mut app, dt, &[]);
    }
    save(&h, w, hh, &format!("{dir}/seg_lift.png"));
    for i in 0..30 {
        h.step(&mut app, dt, &[Event::PointerMoved(at(320.0 + 5.0 * i as f32))]);
    }
    save(&h, w, hh, &format!("{dir}/seg_drag.png"));
    for i in 0..12 {
        h.step(&mut app, dt, &[Event::PointerMoved(at(470.0 + 25.0 * i as f32))]);
    }
    save(&h, w, hh, &format!("{dir}/seg_fast.png"));
    h.step(&mut app, dt, &[Event::PointerUp]);
    h.settle(&mut app, 2.0);
    save(&h, w, hh, &format!("{dir}/seg_done.png"));
    println!("selected {}", app.sel);
    // The same control on a white and on a blue page.
    for (name, page) in [("white", 0xFFFFFF), ("blue", 0x8FB4DC)] {
        let mut app = SegmentScene { sel: 0, page };
        h.step(&mut app, dt, &[Event::PointerMoved(vec2(-50.0, -50.0))]);
        h.settle(&mut app, 2.0);
        save(&h, w, hh, &format!("{dir}/seg_{name}_rest.png"));
        h.step(&mut app, dt, &[Event::PointerMoved(at(320.0))]);
        h.step(&mut app, dt, &[Event::PointerDown]);
        for _ in 0..40 {
            h.step(&mut app, dt, &[]);
        }
        save(&h, w, hh, &format!("{dir}/seg_{name}_held.png"));
        h.step(&mut app, dt, &[Event::PointerUp]);
    }

    for (name, frost) in [("clear", 0.0), ("default", Theme::DEFAULT_GLASS_TINT), ("tinted", 1.0)] {
        tabs(&dir, name, frost);
    }
}
