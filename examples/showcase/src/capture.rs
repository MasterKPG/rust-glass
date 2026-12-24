//! Renders the showcase without a window: every page with timings
//! (`--capture`), and the pictures and clips of the preview folder
//! (`--preview`). Widgets are found through the rectangles the pages mark,
//! so the scripts keep working when the layout changes.

use example_support::rig::{self, AURORA, DUNES, PETALS, RIBBONS};
use rust_glass::input::{Event, Key};
use rust_glass::prelude::*;

use crate::Showcase;
use crate::pages::Page;

type Rig = rig::Rig<Showcase>;

/// The wallpaper each page is captured on.
pub(crate) fn wallpaper_for(page: Page) -> usize {
    match page {
        Page::Player | Page::Inbox | Page::Calendar | Page::Text => DUNES,
        Page::Buttons | Page::Menus | Page::Feedback | Page::Lists => PETALS,
        Page::Controls | Page::Windows => AURORA,
        Page::Selection | Page::Settings => RIBBONS,
    }
}

/// Renders every page and a set of interactions to `dir`, and writes the
/// timings to `report.txt`.
pub fn pages(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut rig = Rig::new(1770, 1170, 1.5)?;
    let report = rig.report(dir)?;
    let shot = |rig: &mut Rig, name: &str| rig.save(&format!("{dir}/shot_{name}.png"));

    // The tab bar minimizes as the songs scroll down, and the mini player
    // drops into its row; it expands again when they scroll back up.
    rig.open(Page::Player, DUNES);
    rig.move_to(rig.mark("player content"));
    rig.step(&[Event::Scroll(vec2(0.0, -300.0))]);
    for i in 0..30 {
        rig.step(&[]);
        if i % 3 == 2 {
            shot(&mut rig, &format!("tabs_minimize_{i:02}"))?;
        }
    }
    rig.settle(2.0);
    rig.step(&[Event::Scroll(vec2(0.0, 300.0))]);
    for i in 0..30 {
        rig.step(&[]);
        if i % 3 == 2 {
            shot(&mut rig, &format!("tabs_expand_{i:02}"))?;
        }
    }
    rig.settle(2.0);

    // A right click on an album lifts its cover into a preview with the
    // menu under it, and a click outside drops it back.
    rig.open(Page::Player, DUNES);
    rig.step(&[Event::PointerMoved(rig.mark("first album")), Event::SecondaryDown]);
    for i in 0..30 {
        rig.step(&[]);
        if i % 3 == 2 {
            shot(&mut rig, &format!("preview_open_{i:02}"))?;
        }
    }
    rig.step(&[Event::PointerMoved(vec2(1500.0, 120.0)), Event::PointerDown]);
    rig.step(&[Event::PointerUp]);
    for i in 0..30 {
        rig.step(&[]);
        if i % 3 == 2 {
            shot(&mut rig, &format!("preview_close_{i:02}"))?;
        }
    }
    rig.settle(2.0);

    // A page coming into focus right after switching to it.
    rig.open(Page::Buttons, PETALS);
    rig.app.page = Page::Feedback;
    rig.wait(6);
    shot(&mut rig, "page_appear")?;

    rig.open(Page::Buttons, PETALS);
    rig.press(rig.mark("regular button"));
    rig.wait(30);
    shot(&mut rig, "press")?;

    rig.open(Page::Buttons, PETALS);
    rig.reveal("split button");
    rig.click(rig.mark("split button"));
    rig.wait(7);
    shot(&mut rig, "split")?;
    rig.wait(60);
    shot(&mut rig, "split_open")?;

    // Buttons that flow out of their neighbour in a glass container.
    rig.open(Page::Buttons, PETALS);
    rig.reveal("glass container");
    // Every second frame for a second: the split, the neck that snaps and
    // the ripple after it.
    rig.app.pages.buttons.more = true;
    for i in 1..=30 {
        rig.wait(2);
        shot(&mut rig, &format!("container_in_{i:02}"))?;
    }
    rig.wait(60);
    shot(&mut rig, "container")?;
    rig.app.pages.buttons.more = false;
    for i in 1..=30 {
        rig.wait(2);
        shot(&mut rig, &format!("container_out_{i:02}"))?;
    }
    rig.wait(60);

    rig.open(Page::Menus, PETALS);
    rig.click(rig.mark("options menu"));
    rig.wait(8);
    shot(&mut rig, "menu")?;
    rig.wait(60);
    shot(&mut rig, "menu_open")?;
    rig.click(rig.mark("move submenu"));
    rig.wait(60);
    shot(&mut rig, "submenu")?;

    // The actions behind a message.
    rig.open(Page::Inbox, DUNES);
    rig.wait(30);
    let row = rig.rect("inbox large title").max.y + 160.0;
    rig.press(vec2(900.0, row));
    for x in [860.0, 800.0, 740.0] {
        rig.step(&[Event::PointerMoved(vec2(x, row))]);
        rig.wait(4);
    }
    rig.step(&[Event::PointerUp]);
    rig.wait(60);
    shot(&mut rig, "swipe")?;

    rig.open(Page::Player, DUNES);
    rig.scroll(rig.mark("player content"), 260.0);
    shot(&mut rig, "scroll")?;

    // An album cover grows from the grid into the detail view.
    rig.open(Page::Player, DUNES);
    rig.scroll(rig.mark("player content"), -1000.0);
    rig.click(rig.mark("first album"));
    rig.wait(8);
    shot(&mut rig, "album_morph")?;
    rig.wait(60);
    shot(&mut rig, "album")?;
    rig.click(rig.mark("album back"));
    rig.settle(2.0);

    rig.open(Page::Selection, RIBBONS);
    let tabs = rig.mark("tab bar");
    rig.press(tabs - vec2(154.0, 0.0));
    rig.wait(16);
    rig.drag(tabs - vec2(154.0, 0.0), tabs - vec2(30.0, 0.0), 14);
    shot(&mut rig, "tabs")?;

    // The search circle beside the tabs, on its way and open.
    rig.open(Page::Selection, RIBBONS);
    rig.scroll(rig.mark("segmented control"), 200.0);
    rig.click(rig.mark("photo search"));
    rig.wait(6);
    shot(&mut rig, "tab_search_opening")?;
    rig.wait(70);
    shot(&mut rig, "tab_search")?;

    // An address bar that lifts out of the page with its menu.
    rig.open(Page::Menus, PETALS);
    rig.scroll(rig.mark("color well"), 2000.0);
    rig.step(&[Event::PointerMoved(rig.mark("address bar")), Event::SecondaryDown]);
    rig.wait(5);
    shot(&mut rig, "lift_opening")?;
    rig.wait(60);
    shot(&mut rig, "lift")?;

    // Page dots in the middle of a drag, over the page they slide to.
    rig.open(Page::Selection, RIBBONS);
    rig.scroll(rig.mark("segmented control"), 420.0);
    let dots = rig.mark("page dots");
    rig.press(dots);
    rig.wait(8);
    rig.drag(dots, dots + vec2(27.0, 0.0), 8);
    rig.wait(70);
    shot(&mut rig, "page_dots")?;

    rig.open(Page::Controls, AURORA);
    let switch = rig.rect("wifi switch");
    let thumb = vec2(switch.max.x - 20.0, switch.center().y);
    rig.press(thumb);
    rig.wait(16);
    rig.drag(thumb, thumb - vec2(16.0, 0.0), 14);
    shot(&mut rig, "switch")?;

    rig.open(Page::Feedback, PETALS);
    rig.click(rig.mark("alert button"));
    rig.wait(9);
    shot(&mut rig, "alert_forming")?;
    rig.wait(51);
    shot(&mut rig, "alert")?;

    rig.open(Page::Feedback, PETALS);
    rig.click(rig.mark("toast button"));
    rig.wait(50);
    shot(&mut rig, "toast")?;
    // Let the toast leave before the next shot.
    rig.settle(3.0);

    rig.open(Page::Windows, AURORA);
    rig.click(rig.mark("sheet button"));
    rig.wait(10);
    shot(&mut rig, "sheet_forming")?;
    rig.wait(60);
    shot(&mut rig, "sheet")?;

    rig.open(Page::Windows, AURORA);
    rig.click(rig.mark("places button"));
    rig.wait(70);
    shot(&mut rig, "sheet_medium")?;

    rig.open(Page::Calendar, DUNES);
    rig.click(rig.mark("calendar view"));
    rig.wait(60);
    shot(&mut rig, "group_menu")?;

    rig.open(Page::Calendar, DUNES);
    rig.click(rig.mark("calendar add"));
    rig.wait(70);
    let row = rig.rect("event dates");
    rig.click(vec2(row.max.x - 130.0, row.min.y + 36.0));
    rig.wait(30);
    shot(&mut rig, "date_picker")?;
    rig.click(vec2(row.max.x - 46.0, row.min.y + 36.0));
    rig.wait(30);
    shot(&mut rig, "time_picker")?;

    rig.open(Page::Lists, PETALS);
    rig.scroll(rig.mark("long list") + vec2(0.0, -150.0), 720.0);
    shot(&mut rig, "lists")?;
    let tasks = rig.rect("task list");
    let first = vec2(tasks.min.x + 60.0, tasks.min.y + 20.0);
    rig.press(first);
    rig.wait(16);
    rig.drag(first, first + vec2(10.0, 140.0), 14);
    rig.wait(20);
    shot(&mut rig, "reorder")?;

    rig.open(Page::Lists, PETALS);
    rig.scroll(rig.mark("long list") + vec2(0.0, -150.0), 720.0);
    let todo = rig.rect("todo list");
    let card = vec2(todo.min.x + 60.0, todo.min.y + 20.0);
    rig.press(card);
    rig.wait(16);
    rig.drag(card, rig.mark("done list"), 14);
    rig.wait(20);
    shot(&mut rig, "drop")?;

    // Dark glass over a bright wallpaper, then small glass that adapts to a
    // dark one in a light window.
    for (page, name) in [
        (Page::Buttons, "dark"),
        (Page::Menus, "dark_menus"),
        (Page::Controls, "dark_controls"),
        (Page::Selection, "dark_selection"),
    ] {
        rig.app.backdrop.appearance = 2;
        rig.open(page, DUNES);
        shot(&mut rig, name)?;
    }
    rig.app.backdrop.appearance = 1;
    rig.host.ctx.theme.adaptive = true;
    rig.open(Page::Buttons, AURORA);
    shot(&mut rig, "adapt")?;
    rig.host.ctx.theme.adaptive = false;
    rig.app.backdrop.appearance = 0;

    rig.host.ctx.theme.glass_tint = 1.0;
    rig.open(Page::Player, DUNES);
    shot(&mut rig, "tinted")?;
    rig.host.ctx.theme.glass_tint = Theme::DEFAULT_GLASS_TINT;

    rig.host.ctx.theme.reduce_transparency = true;
    rig.host.ctx.theme.increase_contrast = true;
    rig.open(Page::Player, DUNES);
    shot(&mut rig, "accessibility")?;

    std::fs::write(format!("{dir}/report.txt"), &report).map_err(|e| e.to_string())?;
    println!("{report}");
    Ok(())
}

/// Renders the pictures of the preview folder to `dir`, and the clips as
/// numbered frames in `dir/frames-NAME`, 30 per second.
pub fn preview(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut rig = Rig::new(2360, 1560, 2.0)?;
    let save = |rig: &Rig, name: &str| rig.save(&format!("{dir}/{name}.png"));

    rig.open(Page::Player, DUNES);
    save(&rig, "player")?;
    let tabs = rig.mark("player tab bar");
    let tab = |i: usize| vec2(tabs.x - 154.0 + 77.0 * i as f32, tabs.y);
    rig.press(tab(0));
    rig.wait(20);
    rig.drag(tab(0), tab(2), 24);
    rig.wait(24);
    save(&rig, "player-blob")?;
    rig.open(Page::Player, AURORA);
    rig.scroll(rig.mark("player content"), 90.0);
    save(&rig, "player-dark")?;

    for (name, page) in [
        ("buttons", Page::Buttons),
        ("segments", Page::Selection),
        ("fields", Page::Text),
        ("feedback", Page::Feedback),
        ("windows", Page::Windows),
        ("lists", Page::Lists),
        ("settings", Page::Settings),
    ] {
        rig.open(page, wallpaper_for(page));
        save(&rig, name)?;
    }

    rig.open(Page::Buttons, PETALS);
    rig.reveal("split button");
    rig.click(rig.mark("split button"));
    rig.settle(2.0);
    save(&rig, "buttons-split")?;

    rig.open(Page::Controls, AURORA);
    rig.press(rig.slider_point("volume slider", 0.6));
    rig.wait(40);
    save(&rig, "sliders")?;

    rig.open(Page::Menus, PETALS);
    rig.click(rig.mark("options menu"));
    rig.settle(1.5);
    save(&rig, "menu")?;

    rig.open(Page::Player, DUNES);
    rig.scroll(rig.mark("player content"), -1000.0);
    rig.click(rig.mark("first album"));
    rig.settle(2.0);
    save(&rig, "player-album")?;
    rig.click(rig.mark("album back"));
    rig.settle(2.0);

    // Clips. Each also gets the rectangle to crop it to, in pixels, in
    // `crops.txt`: name, x, y, width and height.
    let mut crops = String::new();
    let mut crop = |rig: &Rig, name: &str, area: Rect| {
        let scale = rig.host.ctx.pixels_per_point;
        let (min, size) = (area.min * scale, area.size() * scale);
        let even = |v: f32| (v / 2.0).round() as i32 * 2;
        crops += &format!("{name} {} {} {} {}\n", even(min.x), even(min.y), even(size.x), even(size.y));
    };
    let clip = |rig: &mut Rig, name: &str, frames: usize, events: &mut dyn FnMut(usize) -> Vec<Event>| {
        let folder = format!("{dir}/frames-{name}");
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        for i in 0..frames {
            let list = events(i);
            rig.step(&list);
            if i % 2 == 0 {
                rig.save(&format!("{folder}/{:04}.png", i / 2))?;
            }
        }
        Ok::<(), String>(())
    };
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    // Moves through `keys` one every `per` frames after `start`.
    let along = |keys: &[Vec2], i: usize, start: usize, per: f32| {
        let t = (i as f32 - start as f32) / per;
        let k = (t.max(0.0) as usize).min(keys.len() - 2);
        keys[k].lerp(keys[k + 1], ease((t - k as f32).clamp(0.0, 1.0)))
    };

    rig.open(Page::Player, DUNES);
    let tabs = rig.mark("player tab bar");
    let tab = |i: usize| vec2(tabs.x - 154.0 + 77.0 * i as f32, tabs.y);
    let keys = [tab(0), tab(3), tab(1), tab(4), tab(2)];
    crop(&rig, "tabs", rig.rect("player tab bar").expand2(vec2(40.0, 34.0)));
    clip(&mut rig, "tabs", 210, &mut |i| {
        let mut events = vec![Event::PointerMoved(along(&keys, i, 20, 34.0))];
        match i {
            4 => events.push(Event::PointerDown),
            176 => events.push(Event::PointerUp),
            _ => {}
        }
        events
    })?;

    rig.open(Page::Buttons, PETALS);
    rig.reveal("split button");
    let plus = rig.mark("split button");
    let button = rig.rect("split button");
    // The button and its four drops, which open to the right.
    let drops = Rect::from_min_size(button.min, vec2(button.width() * 5.0 + 48.0, button.height()));
    crop(&rig, "split", drops.expand2(vec2(24.0, 24.0)));
    clip(&mut rig, "split", 210, &mut |i| match i {
        0 => vec![Event::PointerMoved(plus)],
        12 | 86 | 140 | 158 => vec![Event::PointerDown],
        18 | 92 | 144 | 162 => vec![Event::PointerUp],
        _ => vec![],
    })?;

    rig.open(Page::Controls, AURORA);
    let keys: Vec<Vec2> =
        [0.6, 0.95, 0.15, 0.8, 0.4, 0.6].iter().map(|v| rig.slider_point("volume slider", *v)).collect();
    crop(&rig, "slider", rig.rect("volume slider").expand2(vec2(30.0, 22.0)));
    clip(&mut rig, "slider", 270, &mut |i| {
        let mut events = vec![Event::PointerMoved(along(&keys, i, 36, 32.0))];
        match i {
            10 => events.push(Event::PointerDown),
            222 => events.push(Event::PointerUp),
            _ => {}
        }
        events
    })?;

    // The Options button turns into its menu and flows back into it.
    rig.open(Page::Menus, PETALS);
    let options = rig.rect("options menu");
    // An empty part of the card, right of the menu.
    let away = vec2(options.max.x + 300.0, options.center().y);
    crop(&rig, "menu", Rect::from_min_size(options.min - vec2(28.0, 28.0), vec2(300.0, 296.0)));
    clip(&mut rig, "menu", 150, &mut |i| match i {
        0 => vec![Event::PointerMoved(options.center())],
        10 => vec![Event::PointerDown],
        14 => vec![Event::PointerUp],
        // The finger lifts off the glass.
        15 => vec![Event::PointerMoved(vec2(-50.0, -50.0))],
        84 => vec![Event::PointerMoved(away), Event::PointerDown],
        86 => vec![Event::PointerUp],
        _ => vec![],
    })?;
    std::fs::write(format!("{dir}/crops.txt"), crops).map_err(|e| e.to_string())
}

/// Renders motion as numbered frames, 60 per second, in `dir/NAME/`: the
/// drops of the Lists page, button and tab presses in light and dark, slider
/// and tab bar thrown into each end, menus, the color well, the context menu
/// and the album view opening. Frame timings of the album go to `dir/album.txt`.
pub fn motion(dir: &str) -> Result<(), String> {
    let mut rig = Rig::new(1770, 1170, 1.5)?;
    // `--only a,b` renders only the clips named.
    let args: Vec<String> = std::env::args().collect();
    let only: Option<Vec<String>> = args
        .iter()
        .position(|a| a == "--only")
        .and_then(|i| args.get(i + 1))
        .map(|list| list.split(',').map(str::to_owned).collect());
    let record = |rig: &mut Rig, name: &str, frames: usize, events: &mut dyn FnMut(usize) -> Vec<Event>| {
        if only.as_ref().is_some_and(|o| !o.iter().any(|n| n == name)) {
            return Ok(());
        }
        let folder = format!("{dir}/{name}");
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        for i in 0..frames {
            let list = events(i);
            rig.step(&list);
            rig.save(&format!("{folder}/{i:04}.png"))?;
        }
        Ok::<(), String>(())
    };

    // Reorder: the first task goes down two places and is let go.
    rig.open(Page::Lists, PETALS);
    rig.scroll(rig.mark("long list") + vec2(0.0, -150.0), 720.0);
    let tasks = rig.rect("task list");
    let first = vec2(tasks.min.x + 60.0, tasks.min.y + 20.0);
    let to = first + vec2(14.0, 100.0);
    record(&mut rig, "reorder", 90, &mut |i| match i {
        0 => vec![Event::PointerMoved(first), Event::PointerDown],
        1..=10 => vec![],
        11..=24 => {
            let t = (i - 10) as f32 / 14.0;
            vec![Event::PointerMoved(first.lerp(to, t * t * (3.0 - 2.0 * t)))]
        }
        40 => vec![Event::PointerUp],
        _ => vec![],
    })?;

    // Between lists: a card from "To do" is let go over "Done", away from
    // where it will land.
    rig.open(Page::Lists, PETALS);
    rig.scroll(rig.mark("long list") + vec2(0.0, -150.0), 720.0);
    let todo = rig.rect("todo list");
    let done = rig.rect("done list");
    let card = vec2(todo.min.x + 60.0, todo.min.y + 50.0);
    let over = vec2(done.center().x + 40.0, done.max.y - 30.0);
    record(&mut rig, "between", 90, &mut |i| match i {
        0 => vec![Event::PointerMoved(card), Event::PointerDown],
        1..=10 => vec![],
        11..=30 => {
            let t = (i - 10) as f32 / 20.0;
            vec![Event::PointerMoved(card.lerp(over, t * t * (3.0 - 2.0 * t)))]
        }
        40 => vec![Event::PointerUp],
        _ => vec![],
    })?;

    // Presses held for half a second, in light and dark.
    for (name, appearance) in [("press_light", 1), ("press_dark", 2)] {
        rig.app.backdrop.appearance = appearance;
        rig.open(Page::Buttons, PETALS);
        let at = rig.mark("regular button") + vec2(-20.0, 4.0);
        record(&mut rig, name, 70, &mut |i| match i {
            0 => vec![Event::PointerMoved(at), Event::PointerDown],
            30 => vec![Event::PointerUp],
            _ => vec![],
        })?;
    }
    for (name, appearance) in [("tabs_light", 1), ("tabs_dark", 2)] {
        rig.app.backdrop.appearance = appearance;
        rig.open(Page::Selection, RIBBONS);
        let tabs = rig.mark("tab bar");
        let from = tabs - vec2(154.0, 0.0);
        let to = tabs - vec2(0.0, 0.0);
        record(&mut rig, name, 100, &mut |i| match i {
            0 => vec![Event::PointerMoved(from), Event::PointerDown],
            21..=40 => {
                let t = (i - 20) as f32 / 20.0;
                vec![Event::PointerMoved(from.lerp(to, t * t * (3.0 - 2.0 * t)))]
            }
            60 => vec![Event::PointerUp],
            _ => vec![],
        })?;
    }
    rig.app.backdrop.appearance = 0;

    // Thumbs thrown into each end and held there: the shape must be the
    // mirror image on the way left and on the way right.
    rig.open(Page::Controls, AURORA);
    let (lo, hi) = (rig.slider_point("volume slider", 0.0), rig.slider_point("volume slider", 1.0));
    let mid = lo.lerp(hi, 0.5);
    for (name, to) in [("slider_right", hi + vec2(60.0, 0.0)), ("slider_left", lo - vec2(60.0, 0.0))] {
        record(&mut rig, name, 90, &mut |i| match i {
            0 => vec![Event::PointerMoved(mid), Event::PointerDown],
            11..=18 => {
                let t = (i - 10) as f32 / 8.0;
                vec![Event::PointerMoved(mid.lerp(to, t))]
            }
            60 => vec![Event::PointerUp],
            _ => vec![],
        })?;
        rig.click(mid);
        rig.settle(1.5);
    }
    rig.open(Page::Selection, RIBBONS);
    let tabs = rig.mark("tab bar");
    for (name, dx) in [("tabs_right", 260.0), ("tabs_left", -260.0)] {
        rig.click(tabs);
        rig.settle(1.5);
        record(&mut rig, name, 80, &mut |i| match i {
            0 => vec![Event::PointerMoved(tabs), Event::PointerDown],
            11..=18 => {
                let t = (i - 10) as f32 / 8.0;
                vec![Event::PointerMoved(tabs + vec2(dx * t, 0.0))]
            }
            50 => vec![Event::PointerUp],
            _ => vec![],
        })?;
    }

    // Menus that grow out of what opened them and flow back into it.
    rig.open(Page::Menus, PETALS);
    let options = rig.mark("options menu");
    record(&mut rig, "menu", 80, &mut |i| match i {
        0 => vec![Event::PointerMoved(options), Event::PointerDown],
        3 => vec![Event::PointerUp],
        45 => vec![Event::PointerMoved(vec2(40.0, 40.0)), Event::PointerDown],
        46 => vec![Event::PointerUp],
        _ => vec![],
    })?;
    rig.settle(1.0);
    let well = rig.mark("color well");
    record(&mut rig, "color_well", 80, &mut |i| match i {
        0 => vec![Event::PointerMoved(well), Event::PointerDown],
        3 => vec![Event::PointerUp],
        45 => vec![Event::PointerMoved(vec2(40.0, 40.0)), Event::PointerDown],
        46 => vec![Event::PointerUp],
        _ => vec![],
    })?;
    rig.settle(1.0);
    let tinted = rig.mark("tinted button");
    record(&mut rig, "tinted_press", 50, &mut |i| match i {
        0 => vec![Event::PointerMoved(tinted), Event::PointerDown],
        6 => vec![Event::PointerUp],
        _ => vec![],
    })?;
    rig.reveal("context card");
    let card = rig.mark("context card") + vec2(-60.0, -10.0);
    // A second right click elsewhere on the card closes the first menu
    // where it is and opens a new one there.
    let again = card + vec2(-110.0, 25.0);
    record(&mut rig, "context_menu", 110, &mut |i| match i {
        0 => vec![Event::PointerMoved(card), Event::SecondaryDown],
        40 => vec![Event::PointerMoved(again), Event::SecondaryDown],
        80 => vec![Event::PointerMoved(vec2(40.0, 40.0)), Event::PointerDown],
        81 => vec![Event::PointerUp],
        _ => vec![],
    })?;

    // The album view, opened and closed three times, with the time of each
    // frame.
    if only.as_ref().is_some_and(|o| !o.iter().any(|n| n == "album")) {
        return Ok(());
    }
    let mut report = String::new();
    rig.open(Page::Player, DUNES);
    rig.scroll(rig.mark("player content"), -1000.0);
    for round in 0..3 {
        rig.click(rig.mark("first album"));
        for i in 0..40 {
            let t = std::time::Instant::now();
            rig.step(&[]);
            let wall = t.elapsed().as_secs_f64() * 1000.0;
            let info = &rig.host.info;
            let gpu = info.gpu.gpu_ms_last.map_or("n/a".into(), |ms| format!("{ms:.2}"));
            report += &format!(
                "open {round} frame {i:02}: wall {wall:.2} ms, ui {:.2} ms, gpu {gpu} ms, {} passes, {} kpx captured
",
                info.ui_ms,
                info.gpu.passes,
                info.gpu.captured_px / 1000
            );
        }
        rig.click(rig.mark("album back"));
        rig.settle(2.0);
    }
    std::fs::write(format!("{dir}/album.txt"), report).map_err(|e| e.to_string())
}

/// Renders the Inbox page as a phone screen, 393 by 852 points at 3x like an
/// iPhone screen recording, in light and dark, scrolled to `offsets`. With
/// `--offsets FILE`, a file of one scroll position per line in points, it
/// also renders a clip in `dir/scroll-light` at 60 frames per second, one
/// frame per line, to lay over a recording.
pub fn phone(dir: &str) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let mut rig = Rig::new(1180, 2556, 3.0)?;
    rig.app.phone = true;
    for (name, appearance) in [("light", 1), ("dark", 2)] {
        rig.app.backdrop.appearance = appearance;
        rig.open(Page::Inbox, DUNES);
        for offset in [0.0, 60.0, 90.0, 120.0, 400.0] {
            rig.app.pages.inbox.jump = Some(offset);
            rig.settle(1.0);
            rig.save(&format!("{dir}/inbox-{name}-{offset:03}.png"))?;
        }
    }
    // The list pulled down until it checks for mail, held, and let go.
    rig.app.backdrop.appearance = 1;
    rig.app.pages.inbox.jump = Some(0.0);
    rig.settle(1.0);
    let folder = format!("{dir}/pull-light");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let finger = |i: usize| Event::PointerMoved(vec2(200.0, 240.0 + 7.0 * i.min(70) as f32));
    rig.step(&[finger(0), Event::TouchDown]);
    let mut tops = String::new();
    for i in 1..240 {
        rig.step(&[if i == 110 { Event::PointerUp } else { finger(i.min(109)) }]);
        tops += &format!("{i} {:.1}\n", rig.rect("inbox large title").min.y);
        if i % 3 == 0 {
            rig.save(&format!("{folder}/{i:03}.png"))?;
        }
    }
    std::fs::write(format!("{folder}/tops.txt"), tops).map_err(|e| e.to_string())?;

    // New Message grows out of the compose button and flows back into it,
    // frame by frame, to lay over the recording of Mail.
    let folder = format!("{dir}/compose-light");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    rig.app.backdrop.appearance = 1;
    rig.open(Page::Inbox, DUNES);
    rig.app.pages.inbox.jump = Some(0.0);
    rig.settle(1.0);
    rig.press(rig.mark("inbox compose"));
    rig.wait(5);
    rig.step(&[Event::PointerUp]);
    for i in 0..36 {
        rig.save(&format!("{folder}/open-{i:02}.png"))?;
        rig.step(&[]);
    }
    rig.step(&[Event::Key(Key::Escape)]);
    for i in 0..30 {
        rig.save(&format!("{folder}/close-{i:02}.png"))?;
        rig.step(&[]);
    }
    rig.app.pages.inbox.composing = false;
    rig.settle(1.0);

    // Select mode, three messages checked, and the Trash asks first in a
    // panel that grows out of its button.
    let folder = format!("{dir}/delete-light");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    rig.click(rig.mark("inbox select"));
    rig.settle(1.0);
    let title = rig.rect("inbox large title");
    for k in 0..3 {
        rig.click(vec2(200.0, title.max.y + 52.0 + 104.0 * k as f32));
    }
    rig.settle(1.0);
    rig.save(&format!("{folder}/selected.png"))?;
    rig.press(rig.mark("inbox trash"));
    rig.wait(5);
    rig.step(&[Event::PointerUp]);
    for i in 0..36 {
        rig.save(&format!("{folder}/open-{i:02}.png"))?;
        rig.step(&[]);
    }
    rig.step(&[Event::Key(Key::Escape)]);
    for i in 0..30 {
        rig.save(&format!("{folder}/close-{i:02}.png"))?;
        rig.step(&[]);
    }
    rig.app.pages.inbox.selecting = false;
    rig.settle(1.0);

    // The same page across a desktop window, at rest, while the bar title
    // comes in, and scrolled.
    let mut window = Rig::new(1770, 1170, 1.5)?;
    window.app.backdrop.appearance = 1;
    window.open(Page::Inbox, DUNES);
    window.save(&format!("{dir}/window-rest.png"))?;
    window.app.pages.inbox.jump = Some(160.0);
    window.wait(9);
    window.save(&format!("{dir}/window-coming.png"))?;
    window.settle(1.0);
    window.save(&format!("{dir}/window-scrolled.png"))?;
    // The search field opens, frame by frame, and finds a message.
    window.app.pages.inbox.jump = Some(0.0);
    window.settle(1.0);
    let search = window.mark("inbox search");
    window.click(search);
    for i in 0..12 {
        window.step(&[]);
        if i % 3 == 2 {
            window.save(&format!("{dir}/window-search-{i:02}.png"))?;
        }
    }
    window.step(&[Event::Text("rail".into())]);
    window.settle(1.0);
    window.save(&format!("{dir}/window-search-typed.png"))?;
    window.step(&[Event::Key(Key::Escape)]);
    window.settle(1.0);
    window.save(&format!("{dir}/window-search-closed.png"))?;
    // Filters grows out of the filter button as a floating sheet.
    window.click(window.mark("inbox filter"));
    for i in 0..24 {
        window.step(&[]);
        if i % 4 == 3 {
            window.save(&format!("{dir}/window-filters-{i:02}.png"))?;
        }
    }
    window.step(&[Event::Key(Key::Escape)]);
    window.settle(1.0);

    let args: Vec<String> = std::env::args().collect();
    let Some(file) = args.iter().position(|a| a == "--offsets").and_then(|i| args.get(i + 1)) else {
        return Ok(());
    };
    let text = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
    let offsets: Vec<f32> = text.lines().filter_map(|l| l.trim().parse().ok()).collect();
    let folder = format!("{dir}/scroll-light");
    std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    rig.app.backdrop.appearance = 1;
    rig.open(Page::Inbox, DUNES);
    for (i, offset) in offsets.iter().enumerate() {
        rig.app.pages.inbox.jump = Some(*offset);
        rig.step(&[]);
        rig.save(&format!("{folder}/{i:04}.png"))?;
    }
    Ok(())
}
