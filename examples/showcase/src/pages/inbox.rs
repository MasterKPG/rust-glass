//! A mail inbox: a navigation bar whose title takes over from the large
//! title as it scrolls away, and a toolbar with a search field. It fills the
//! window, or a phone sized screen with the Phone button. Laid out like iOS 27
//! Mail, so `--phone` renders can be laid over recordings of it.

use rust_glass::input::Key;
use rust_glass::prelude::*;
use rust_glass::widgets::scroll::set_scroll_offset;

use super::Marks;

/// Size of the screen, an iPhone with a 6.3 inch display.
pub const SCREEN: Vec2 = vec2(393.0, 852.0);
/// Height of the status bar above the navigation bar on a phone.
pub const STATUS_BAR: f32 = 59.0;

#[derive(Default)]
pub struct State {
    /// Scroll position to jump to before the next frame, for captures.
    pub jump: Option<f32>,
    selected: Option<usize>,
    /// Shows the inbox on a phone sized screen instead of the whole page.
    phone_frame: bool,
    /// Text in the search field.
    query: String,
    /// The search was open in the last frame. The toolbar is drawn after
    /// the list, so the list follows it a frame later.
    searching: bool,
    /// The New Message sheet is open.
    pub composing: bool,
    draft: Draft,
    /// Select mode: rows show check circles and the toolbar acts on them.
    pub selecting: bool,
    /// Messages checked in Select mode, one bit each.
    picked: u16,
    /// Messages moved to the Trash or an archive.
    removed: u16,
    /// Messages that were not read yet.
    unread: Unread,
    /// Messages with a flag.
    flagged: u16,
    /// The inbox is being checked for new mail, until the time after it.
    refreshing: bool,
    checked_at: f64,
    /// It was checked at least once.
    checked: bool,
    /// The Filters sheet is open.
    pub filtering: bool,
    /// Only unread messages are listed.
    only_unread: bool,
    /// Only messages from today are listed.
    only_today: bool,
}

/// One bit for each unread message, at first the four newest.
struct Unread(u16);

impl Default for Unread {
    fn default() -> Self {
        Self(0b1111)
    }
}

/// A message being written in the New Message sheet.
#[derive(Default)]
struct Draft {
    to: String,
    subject: String,
    body: String,
}

const MESSAGES: [(&str, &str, &str, &str); 12] = [
    (
        "Northwind Rail",
        "18:35",
        "Your trip on Friday",
        "Seat 42, coach 7. Boarding closes ten minutes before departure, so plan to arrive early.",
    ),
    (
        "Ada Moreau",
        "17:02",
        "Photos from the weekend",
        "I put the best ones in a shared album. The one of the lake at sunrise came out really well.",
    ),
    (
        "Harbor Books",
        "Yesterday",
        "Your order has shipped",
        "Three items are on their way. You can follow the parcel from the link in this message.",
    ),
    (
        "Leo Brandt",
        "Yesterday",
        "Re: Band practice",
        "Thursday works for me. I can bring the small amp if someone else takes the keyboard stand.",
    ),
    (
        "City Library",
        "Yesterday",
        "A reminder about your loan",
        "The book you borrowed is due back next Monday. You can renew it once from your account.",
    ),
    (
        "Mira Okafor",
        "Sunday",
        "Recipe",
        "Here is the soup I made last week. It keeps well for three days and freezes even better.",
    ),
    (
        "Fernhill Bank",
        "Sunday",
        "Your monthly statement",
        "Your statement for November is ready. Sign in to the app to read it or download a copy.",
    ),
    (
        "Tom Ishikawa",
        "Saturday",
        "Hiking on the 14th?",
        "The forecast looks dry. We could start from the north car park and do the long loop.",
    ),
    (
        "Studio Pulse",
        "Friday",
        "Class schedule for December",
        "Morning classes move to 7:30 from next week. Evening classes stay as they are.",
    ),
    (
        "Nadia Petrova",
        "Friday",
        "Notes from the meeting",
        "I wrote up what we agreed on. Let me know if I missed anything before I send it around.",
    ),
    (
        "Greenway Energy",
        "Thursday",
        "Meter reading",
        "Please send us a reading by the end of the month, or we will estimate your usage.",
    ),
    (
        "Sam Okoro",
        "Wednesday",
        "Moving day",
        "Thanks again for the help on Saturday. Pizza is on me next time, any place you like.",
    ),
];

/// The bar of the recordings, for `--phone` renders.
const TRAILING: [BarItem<'static>; 2] = [BarItem::Text("Select"), BarItem::Icon(Icon::Ellipsis)];
/// With a button that switches between the whole page and a phone screen.
const TO_PHONE: [BarItem<'static>; 3] =
    [BarItem::Text("Phone"), BarItem::Text("Select"), BarItem::Icon(Icon::Ellipsis)];
const TO_WINDOW: [BarItem<'static>; 3] =
    [BarItem::Text("Window"), BarItem::Text("Select"), BarItem::Icon(Icon::Ellipsis)];
const TOOLS: [BarItem<'static>; 3] =
    [BarItem::Icon(Icon::Filter), BarItem::Search("Search"), BarItem::Icon(Icon::Compose)];
/// The toolbar of Select mode: mark, move and delete, spread across the bar
/// as in Mail.
const SELECT_TOOLS: [BarItem<'static>; 5] = [
    BarItem::Icon(Icon::Mail),
    BarItem::Spacer,
    BarItem::Icon(Icon::Folder),
    BarItem::Spacer,
    BarItem::Icon(Icon::Trash),
];
/// Every message, one bit each.
const ALL: u16 = (1 << MESSAGES.len()) - 1;

/// Draws the inbox in `area`. With `phone`, a phone screen fills `area`
/// with a status bar inset, as in the recordings.
pub fn show(state: &mut State, marks: &mut Marks, ctx: &mut Context, area: Rect, phone: bool) {
    let (screen, corner, top_inset) = if phone {
        (area, 0.0, STATUS_BAR)
    } else if state.phone_frame {
        let height = (area.height() - 28.0).min(SCREEN.y);
        (Rect::from_center_size(area.center(), vec2(SCREEN.x, height)), 44.0, 16.0)
    } else {
        // The whole page, like the Player.
        (Rect { min: vec2(area.min.x, 14.0), max: vec2(area.max.x - 14.0, area.max.y - 14.0) }, 26.0, 16.0)
    };
    let trailing: &[BarItem] = match (phone, state.phone_frame) {
        (true, _) => &TRAILING,
        (false, false) => &TO_PHONE,
        (false, true) => &TO_WINDOW,
    };
    let shown = ALL & !state.removed;
    let all = state.picked == shown && shown != 0;
    let choose = [BarItem::Text(if all { "Deselect All" } else { "Select All" }), BarItem::Icon(Icon::Close)];
    let trailing: &[BarItem] = if state.selecting { &choose } else { trailing };
    let dark = ctx.theme.dark;
    let background = if dark { Color::BLACK } else { Color::WHITE };
    let mut large_title = Rect::NOTHING;
    // There is no server to ask, so a check takes a moment and finds nothing.
    let mut refreshing = state.refreshing;
    let subtitle = if state.checked { "All Inboxes · Updated Just Now" } else { "All Inboxes · 4 Unread" };
    region(ctx, "inbox", area, |ui| {
        ui.painter().fill(screen, corner, background);
        ui.mask = ui.painter().add_mask(screen, corner, false, Default::default());
        ui.clip = screen;
        ui.in_rect("screen", screen, |ui| {
            if let Some(y) = state.jump.take() {
                set_scroll_offset(ui, "inbox", vec2(0.0, y));
            }
            // Content starts below the bar buttons and ends above the toolbar.
            let list = ScrollArea::new().id("inbox").insets(top_inset + 44.0, 28.0 + 48.0 + 16.0);
            list.refresh(&mut refreshing).show(ui, |ui| {
                ui.spacing = 0.0;
                ui.padded(vec2(16.0, 0.0), |ui| {
                    large_title = ui.add(LargeTitle::new("Inbox").subtitle(subtitle)).rect;
                });
                // While searching, only the messages that match, and none
                // before anything is typed, as in Mail.
                let query = state.query.to_lowercase();
                for (i, message) in MESSAGES.iter().enumerate() {
                    let (sender, _, subject, preview) = *message;
                    let matches =
                        [sender, subject, preview].iter().any(|t| t.to_lowercase().contains(&query));
                    let removed = state.removed & (1 << i) != 0;
                    let unread = state.unread.0 & (1 << i) != 0;
                    let today = message.1.contains(':');
                    let kept = (!state.only_unread || unread) && (!state.only_today || today);
                    if !removed && kept && (!state.searching || (!query.is_empty() && matches)) {
                        let mark = if unread { "Read" } else { "Unread" };
                        let leading = [
                            SwipeAction::new(Icon::Mail, mark).tint(Color::BLUE),
                            SwipeAction::new(Icon::Clock, "Remind Me").tint(Color::INDIGO),
                        ];
                        let trailing = [
                            SwipeAction::new(Icon::Trash, "Trash").destructive(),
                            SwipeAction::new(Icon::Flag, "Flag").tint(Color::ORANGE),
                            SwipeAction::new(Icon::Ellipsis, "More"),
                        ];
                        // Rows stay in place while they are being checked.
                        let mut swipe = SwipeActions::new(i);
                        if !state.selecting {
                            swipe = swipe.leading(&leading).trailing(&trailing);
                        }
                        let picked = swipe.show(ui, |ui, lifted| row(ui, state, i, *message, lifted));
                        act(ui, state, i, picked);
                    }
                }
                if state.removed == ALL {
                    ui.space(40.0);
                    ui.horizontal_centered(|ui| {
                        if ui.button("Restore Messages").clicked {
                            state.removed = 0;
                        }
                    });
                }
            });
        });
    });
    // The mouse cannot pull, so there is a key as well.
    refreshing |= ctx.input.modifiers.command && ctx.input.take_key(Key::Char('r'));
    if refreshing && !state.refreshing {
        state.checked_at = ctx.time + 1.6;
    } else if refreshing && ctx.time >= state.checked_at {
        refreshing = false;
        state.checked = true;
    }
    if refreshing {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }
    state.refreshing = refreshing;
    marks.set("inbox large title", large_title);

    let bar = NavigationBar::new("inbox")
        .back(!state.selecting)
        .title("Inbox")
        .subtitle("4 Unread")
        .trailing(trailing)
        .large_title(large_title)
        .top_inset(top_inset)
        .edge_color(background)
        .screen_corner(corner)
        .show(ctx, screen);
    let select = trailing.len() - 2;
    if let Some(rect) = bar.item(select) {
        marks.set("inbox select", rect);
    }
    match (state.selecting, bar.clicked) {
        (false, Some(0)) if !phone && trailing.len() == 3 => state.phone_frame = !state.phone_frame,
        (false, Some(i)) if i == select => {
            state.selecting = true;
            state.picked = 0;
        }
        (true, Some(0)) => state.picked = if all { 0 } else { shown },
        (true, Some(1)) => state.selecting = false,
        _ => {}
    }

    if state.selecting {
        select_tools(state, marks, ctx, screen);
        return;
    }
    // On a wide screen the toolbar stays the width of a phone's.
    let tools = Toolbar::new("inbox", &TOOLS).max_width(560.0).search(&mut state.query).show(ctx, screen);
    state.searching = tools.searching;
    if let Some(rect) = tools.item(1) {
        marks.set("inbox search", rect);
    }
    if let Some(rect) = tools.item(0) {
        marks.set("inbox filter", rect);
    }
    if let Some(rect) = tools.item(2) {
        marks.set("inbox compose", rect);
    }
    if tools.clicked == Some(2) {
        state.composing = true;
    }
    if tools.clicked == Some(0) {
        state.filtering = true;
    }

    // New Message grows out of the compose button. On a phone it covers the
    // screen below the status bar, as in Mail; in a window it floats.
    let attached = phone || state.phone_frame;
    let (size, gap) = if attached {
        (vec2(screen.width(), screen.height() - top_inset + 2.0), 0.0)
    } else {
        (vec2(screen.width().min(560.0), (screen.height() - 60.0).min(640.0)), 14.0)
    };
    let mut sheet = Sheet::new("compose").size(size.x, size.y).within(screen).gap(gap);
    if attached {
        sheet = sheet.opaque();
    }
    if let Some(source) = tools.source(2) {
        sheet = sheet.from(source);
    }
    let mut close = false;
    let draft = &mut state.draft;
    sheet.show(ctx, &mut state.composing, |ui| close = compose(ui, draft));
    if close {
        state.composing = false;
    }

    // Filters grows out of the filter button the same way.
    let mut sheet = Sheet::new("filters").size(size.x, size.y).within(screen).gap(gap);
    if attached {
        sheet = sheet.opaque();
    }
    if let Some(source) = tools.source(0) {
        sheet = sheet.from(source);
    }
    let mut done = false;
    let (unread, today) = (&mut state.only_unread, &mut state.only_today);
    sheet.show(ctx, &mut state.filtering, |ui| done = filters(ui, unread, today));
    if done {
        state.filtering = false;
    }
}

/// Does what was picked behind message `i`.
fn act(ui: &mut Ui, state: &mut State, i: usize, picked: SwipeResponse) {
    let bit = 1u16 << i;
    match (picked.leading, picked.trailing) {
        (Some(0), _) => state.unread.0 ^= bit,
        (Some(_), _) => ui.ctx.toast(Some(Icon::Clock), "Reminder set for tomorrow".to_string()),
        (_, Some(0)) => state.removed |= bit,
        (_, Some(1)) => state.flagged ^= bit,
        (_, Some(_)) => {
            state.selecting = true;
            state.picked = bit;
        }
        _ => {}
    }
}

/// The Filters form: a title with a done button, and switches that narrow
/// the list. Returns `true` when it should close.
fn filters(ui: &mut Ui, unread: &mut bool, today: &mut bool) -> bool {
    let mut done = false;
    ui.horizontal(|ui| {
        let title = TextStyle::new(17.0).weight(Weight::Semibold);
        let color = ui.surface.text_color();
        ui.styled_text("Filters", title, color);
        ui.spacer();
        if ui.add(Button::icon_only(Icon::Check).kind(ButtonKind::Prominent)).clicked {
            done = true;
        }
    });
    ui.space(6.0);
    section(ui, "Include", |ui| {
        SettingsRow::new("Unread").icon(Icon::Mail, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new(unread));
        });
        ui.separator();
        SettingsRow::new("Only Mail Sent Today").icon(Icon::Calendar, Color::BLUE).show(ui, |ui| {
            ui.add(Toggle::new(today));
        });
    });
    done
}

/// The toolbar of Select mode. Mark and move act at once; the Trash asks
/// first, in a panel that grows out of its button.
fn select_tools(state: &mut State, marks: &mut Marks, ctx: &mut Context, screen: Rect) {
    let tools = Toolbar::new("inbox select", &SELECT_TOOLS).max_width(560.0).show(ctx, screen);
    if let Some(rect) = tools.item(4) {
        marks.set("inbox trash", rect);
    }
    let picked = state.picked;
    let count = picked.count_ones();
    let confirm = Id::new("inbox delete");
    match tools.clicked {
        Some(0) if count > 0 => {
            state.unread.0 &= !picked;
            state.selecting = false;
        }
        Some(2) if count > 0 => {
            state.removed |= picked;
            state.selecting = false;
            ctx.toast(
                Some(Icon::Folder),
                if count == 1 {
                    "Moved 1 message to Archive".into()
                } else {
                    format!("Moved {count} messages to Archive")
                },
            );
        }
        Some(4) if count > 0 => ctx.set_popup(confirm, true),
        _ => {}
    }
    if let Some(trash) = tools.source(4) {
        let message = if count == 1 {
            "This message will be moved to the Trash.".to_string()
        } else {
            format!("These {count} messages will be moved to the Trash.")
        };
        if confirmation(ctx, confirm, trash, &message, &[Action::destructive("Move to Trash")]) == Some(0) {
            state.removed |= picked;
            state.selecting = false;
            ctx.toast(
                Some(Icon::Trash),
                if count == 1 {
                    "Moved 1 message to the Trash".into()
                } else {
                    format!("Moved {count} messages to the Trash")
                },
            );
        }
    }
}

/// The New Message form: close and send buttons, the title, the address and
/// subject fields and the body. Returns `true` when it should close.
fn compose(ui: &mut Ui, draft: &mut Draft) -> bool {
    let mut close = false;
    ui.spacing = 10.0;
    ui.horizontal(|ui| {
        if ui.add(Button::icon_only(Icon::Close)).clicked {
            close = true;
        }
        ui.spacer();
        let ready = !draft.to.trim().is_empty();
        let send = Button::icon_only(Icon::ArrowUp).kind(ButtonKind::Prominent);
        if ui.add_enabled(ready, |ui| ui.add(send)).clicked {
            *draft = Draft::default();
            close = true;
        }
    });
    let title = ui.ctx.theme.typography.large_title;
    let color = ui.surface.text_color();
    ui.styled_text("New Message", title, color);
    ui.space(6.0);
    let width = ui.available_width();
    for (label, text) in [("To:", &mut draft.to), ("Subject:", &mut draft.subject)] {
        ui.horizontal(|ui| {
            ui.label(label);
            let room = ui.available_width();
            ui.add(TextEdit::new(text).frameless().width(room));
        });
        ui.separator();
    }
    ui.add(TextEdit::new(&mut draft.body).frameless().hint("Sent from rust-glass").rows(6).width(width));
    close
}

/// One message: unread dot, sender, time, subject and two lines of preview.
fn row(
    ui: &mut Ui,
    state: &mut State,
    i: usize,
    (sender, time, subject, preview): (&str, &str, &str, &str),
    lifted: f32,
) {
    let width = ui.available_width();
    let rect = ui.allocate(vec2(width, 104.0));
    let id = ui.make_id(("message", i));
    let response = ui.interact(id, rect, Sense::Click);
    let bit = 1u16 << i;
    if response.clicked() {
        if state.selecting {
            state.picked ^= bit;
        } else {
            state.selected = Some(i);
        }
    }
    let surface = ui.surface;
    let (text, secondary) = (surface.text_color(), surface.secondary_color());
    let accent = ui.ctx.theme.accent;
    // In Select mode the rows move over for a check circle, as in Mail.
    let shift =
        ui.ctx.animate_bool(Id::new("inbox selecting"), state.selecting, Tuning::new(0.3, 1.0)) * 38.0;
    let checked = state.selecting && state.picked & bit != 0;
    let left = rect.min.x + 36.0 + shift;
    let right = rect.max.x - 16.0;
    let when = ui.layout_text(time, &TextStyle::new(15.0));
    // The sender ends in an ellipsis before the time, the subject at the edge.
    let room = (right - left - when.size.x - 8.0).max(0.0);
    let name = ui.layout_text(sender, &TextStyle::new(17.0).weight(Weight::Semibold).truncate(room));
    let topic = ui.layout_text(subject, &TextStyle::new(15.0).truncate(right - left));
    let body = ui.layout_text(preview, &TextStyle::new(15.0).wrap(right - left));
    let mut p = ui.painter();
    if (state.selected == Some(i) && !state.selecting) || checked || response.held {
        p.fill(rect, 0.0, surface.fill_color());
    }
    if shift > 0.5 {
        let at = vec2(rect.min.x + 26.0 - 38.0 + shift, rect.min.y + 44.0);
        let ring = Rect::from_center_size(at, vec2(24.0, 24.0));
        if checked {
            p.fill(ring, Corner::Capsule, accent);
            p.icon_with_stroke(at, 16.0, Icon::Check, Color::WHITE, 2.4);
        } else {
            p.stroke(ring, Corner::Capsule, 1.5, surface.tertiary_color());
        }
    }
    if state.unread.0 & bit != 0 {
        p.fill(
            Rect::from_center_size(vec2(rect.min.x + 20.0 + shift, rect.min.y + 22.0), vec2(10.0, 10.0)),
            5.0,
            accent,
        );
    }
    if state.flagged & bit != 0 {
        p.icon(vec2(rect.min.x + 20.0 + shift, rect.min.y + 44.0), 14.0, Icon::Flag, Color::ORANGE);
    }
    p.text(vec2(left, rect.min.y + 10.0), &name, text);
    p.text(vec2(right - when.size.x, rect.min.y + 12.0), &when, secondary);
    p.text(vec2(left, rect.min.y + 33.0), &topic, text);
    // Two lines of preview at most.
    let lines = Rect { min: vec2(left, rect.min.y + 53.0), max: vec2(right, rect.min.y + 93.0) };
    let clip = p.clip;
    p.clip = clip.intersect(lines);
    p.text(lines.min, &body, secondary);
    p.clip = clip;
    p.fill(
        Rect { min: vec2(left, rect.max.y - 0.5), max: vec2(rect.max.x, rect.max.y) },
        0.0,
        surface.separator_color().fade(1.0 - lifted),
    );
}
