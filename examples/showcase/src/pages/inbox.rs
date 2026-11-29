//! A mail inbox: a navigation bar whose title takes over from the large
//! title as it scrolls away, and a toolbar with a search field. It fills the
//! window, or a phone sized screen with the Phone button. Laid out like iOS 27
//! Mail, so `--phone` renders can be laid over recordings of it.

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
    let dark = ctx.theme.dark;
    let background = if dark { Color::BLACK } else { Color::WHITE };
    let mut large_title = Rect::NOTHING;
    region(ctx, "inbox", area, |ui| {
        ui.painter().fill(screen, corner, background);
        ui.mask = ui.painter().add_mask(screen, corner, false, Default::default());
        ui.clip = screen;
        ui.in_rect("screen", screen, |ui| {
            if let Some(y) = state.jump.take() {
                set_scroll_offset(ui, "inbox", vec2(0.0, y));
            }
            // Content starts below the bar buttons and ends above the toolbar.
            ScrollArea::new().id("inbox").insets(top_inset + 44.0, 28.0 + 48.0 + 16.0).show(ui, |ui| {
                ui.spacing = 0.0;
                ui.padded(vec2(16.0, 0.0), |ui| {
                    large_title = ui.add(LargeTitle::new("Inbox").subtitle("All Inboxes · 4 Unread")).rect;
                });
                // While searching, only the messages that match, and none
                // before anything is typed, as in Mail.
                let query = state.query.to_lowercase();
                for (i, message) in MESSAGES.iter().enumerate() {
                    let (sender, _, subject, preview) = *message;
                    let matches =
                        [sender, subject, preview].iter().any(|t| t.to_lowercase().contains(&query));
                    if !state.searching || (!query.is_empty() && matches) {
                        row(ui, state, i, *message);
                    }
                }
            });
        });
    });
    marks.set("inbox large title", large_title);

    let bar = NavigationBar::new("inbox")
        .back(true)
        .title("Inbox")
        .subtitle("4 Unread")
        .trailing(trailing)
        .large_title(large_title)
        .top_inset(top_inset)
        .edge_color(background)
        .screen_corner(corner)
        .show(ctx, screen);
    if !phone && bar.clicked == Some(0) {
        state.phone_frame = !state.phone_frame;
    }
    if let Some(rect) = bar.item(trailing.len() - 2) {
        marks.set("inbox select", rect);
    }
    // On a wide screen the toolbar stays the width of a phone's.
    let tools = Toolbar::new("inbox", &TOOLS).max_width(560.0).search(&mut state.query).show(ctx, screen);
    state.searching = tools.searching;
    if let Some(rect) = tools.item(1) {
        marks.set("inbox search", rect);
    }
}

/// One message: unread dot, sender, time, subject and two lines of preview.
fn row(ui: &mut Ui, state: &mut State, i: usize, (sender, time, subject, preview): (&str, &str, &str, &str)) {
    let width = ui.available_width();
    let rect = ui.allocate(vec2(width, 104.0));
    let id = ui.make_id(("message", i));
    let response = ui.interact(id, rect, Sense::Click);
    if response.clicked() {
        state.selected = Some(i);
    }
    let surface = ui.surface;
    let (text, secondary) = (surface.text_color(), surface.secondary_color());
    let accent = ui.ctx.theme.accent;
    let left = rect.min.x + 36.0;
    let right = rect.max.x - 16.0;
    let name = ui.layout_text(sender, &TextStyle::new(17.0).weight(Weight::Semibold));
    let when = ui.layout_text(time, &TextStyle::new(15.0));
    let topic = ui.layout_text(subject, &TextStyle::new(15.0));
    let body = ui.layout_text(preview, &TextStyle::new(15.0).wrap(right - left));
    let mut p = ui.painter();
    if state.selected == Some(i) || response.held {
        p.fill(rect, 0.0, surface.fill_color());
    }
    if i < 4 {
        p.fill(
            Rect::from_center_size(vec2(rect.min.x + 20.0, rect.min.y + 22.0), vec2(10.0, 10.0)),
            5.0,
            accent,
        );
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
        surface.separator_color(),
    );
}
