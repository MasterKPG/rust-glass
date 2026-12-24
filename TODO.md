# TODO

Short-term work. The long-term plan is in [ROADMAP.md](ROADMAP.md).

## In progress

### v0.5: components on shared primitives
Desktop forms follow macOS 27 and touch forms iOS 27. Window behavior follows the platform the app runs on. Defaults sit inside the window, and other styles, such as a floating sidebar, are options on the same component.

Done:
- [x] Navigation bar with large title, scroll edge and title handover; toolbar with round buttons and a search field
- [x] iOS 27 look of regular glass: thin dark line on the side edges, lighter dark glass
- [x] Search field in the toolbar that opens in place with a close button
- [x] Bar title blurs only its letters (`Painter::text_blurred`), fonts in `Theme::typography`, Inbox page across the window with a Phone button

#### 1. Idiom: desktop and touch
- [x] `Theme::platform`, `Theme::idiom`, `Theme::button_order` and `Theme::long_press`, picked from the target and open to override, with a preview on the Settings page
- [x] Context menus on a secondary click, and on a long press of a touch screen or with the touch idiom
- [x] Alert buttons in the order of the platform
- [x] 44 point targets with the touch idiom

#### 2. Glass container
Several shapes that merge and split as one surface, with ids that morph between states.
- [x] `GlassContainer` with a spacing, `GlassContainer::union` and morph by id from frame to frame
- [x] `Glass::shapes` as an inline list for one or two shapes, so glass stops allocating every frame
- [x] Shapes blend only where their outlines face each other; glass splits off and springs back into its neighbour, and parting glass stretches a neck that snaps with a ripple
- [x] Content that moves with its glass and fades with glass that forms, fades, splits off or flows back
- [x] Groups in the navigation bar and toolbar: several items on one piece of glass, measured on iOS 27 Calendar and Photos
- [x] Menus that melt into the glass of a bar group, measured on iOS 27 Calendar
- [x] Calendar page in the showcase with groups in both bars
- [x] Press light as an exposure, measured on iOS 27 Weather: `a_press_lights_glass_as_on_ios_27` pins it
- [x] Search circle beside the tabs that turns into a field: `TabBar::search`, measured on iOS 27 Photos
- [x] Context menu that lifts its target out of the page: `ContextMenu::lift`, measured on the address bar of iOS 27 Safari
- [x] Search tab that splits off the tab bar: `TabBar::search_tab`

#### 3. Layout constraints and concentric corners
- [x] Flexible spacers, minimum and maximum sizes, items that share what is left of a row (`Fill`, `Ui::spacer`)
- [x] Concentric corners: `Ui::concentric` and `Ui::container_shape`
- [x] Concentric corners per corner: `Corner::Each`, a radius for each corner in the glass and shape shaders
- [x] Widgets take at most the width offered, rows wrap, text truncates, settings rows stack, containers clip
- [x] Overflow menu in the navigation bar and toolbar, toolbar search that becomes a button
- [x] Toolbar spacers: `BarItem::Spacer`, as in the Select mode of iOS 27 Mail
- [x] Window minimum size taken from the minimum size of the content: `Ui::minimum`, `Context::min_window_size`, and `Options::min_size` as an option
- [x] Sheet that stops at several sizes: `Sheet::detents`, measured on iOS 27 Maps

#### 4. Presentations that grow out of their control
Menus already flow out of their control through `popup_from`; the rest moves onto it.
- [x] Sheets that grow out of their button: `Sheet::from` with `BarResponse::source`, measured on the New Message sheet of iOS 27 Mail
- [x] Confirmation dialog that grows out of its button: `confirmation`, measured on the delete confirmation of iOS 27 Photos
- [x] Context menu with a preview of its target: `ContextMenu::preview`, measured on iOS 27 Photos at 120 fps
- [x] Menu sections, a palette row and chevron items: `MenuPalette`, `MenuItem::chevron`
- [x] Submenus that lift out of their row: `MenuItem::submenu`, measured on iOS 27 Safari
- [x] Check marks at the start of menu rows, measured on iOS 27 Calendar and Safari

#### 5. Bars driven by scrolling
`ScrollArea` publishes its offset and speed, and bars read them.
- [x] Large title and spinner when the list is pulled down: `ScrollArea::refresh`, touch dragging, measured on iOS 27 Mail
- [x] Tab bar that minimizes on scroll, with the mini player as bottom accessory: `TabBar::accessory` and `TabBar::minimize_on_scroll`, measured on iOS 27 Music at 240 fps

#### Components on the primitives
- [x] Date and time pickers: calendar, month and year wheels, clock wheels and a row that opens them, measured on iOS 27 Calendar
- [x] Date and time pickers: names in other languages, the first day of the week and 12 hour time, `Theme::dates`
- [x] Page dots: `PageDots`, measured on iOS 27 Weather
- [x] Wheel picker, with the glide and the snap measured on iOS 27 Calendar: `a_thrown_wheel_stops_without_shaking`
- [x] Slider with tick marks: `Slider::ticks`, measured on iOS 27 Settings
- [x] Swipe actions: `SwipeActions`, measured on iOS 27 Mail
- [x] Glass follows the appearance over any backdrop, checked on iOS 27 Music, Photos and Safari
- [x] Edge, shadow and color of `THICK` measured on menus, sheets and dialogs of iOS 27

#### References
The iOS 27 recordings are in `references/videos/v0.5/`. Render with `--phone DIR`, track the scroll of a recording with frame matching, and replay it with `--offsets FILE` to compare frame by frame.
- [x] Batch 2 iPhone recordings: pickers, page control, swipe actions, submenus, slider ticks, sheet sizes (2026-12-22)

## Next
### v0.6: desktop forms
The desktop forms of macOS 27 and the components that are left. Each one is measured on a recording first.

#### Recordings
- [ ] macOS 27 recordings at 60 fps and full size screenshots: toolbars, sidebar, split views, sheets, alerts, popovers, menus, pickers, tables, scrolling under the toolbar, inactive windows
- [ ] iOS 27 recordings: tab bar badges, the iPad sidebar, edit mode in lists, clear glass over photos, a menu from a long control, a press on a minimized tab bar, a held switch

#### macOS 27
- [ ] Desktop sizes measured from macOS 27
- [ ] Desktop form of the navigation bar and toolbar
- [ ] Desktop toolbar over scrolling content
- [ ] Sidebar that runs edge to edge in the window, with a floating style as an option
- [ ] Sidebar that hides itself when the window gets narrow, with a button to show it
- [ ] Split view and inspector column
- [ ] Popover
- [ ] Inline pickers in menus
- [ ] Date and time pickers: the macOS form, months that slide
- [ ] Table with sortable and resizable columns, and an outline list with disclosure rows
- [ ] Token field
- [ ] Inactive windows: how glass and controls change when the window loses focus
- [ ] Use `Ui::concentric` in sheets, alerts and windows once their insets are measured

#### iOS 27
- [ ] Badges on tab bar items, sidebar rows and buttons
- [ ] Edit mode in lists
- [ ] Check `CLEAR` against the footage: clear glass over photos
- [ ] Segmented control on glass, as in the navigation bar of iOS 27 Calendar: dark selection that lifts into the tab bar blob while the bar lights up
- [ ] The reference only shows menus from round buttons: check a menu from a long control (a pill like the color well) against iOS footage, especially whether it closes through a drop as it opens
- [ ] Check a press on the round buttons of a minimized tab bar, and a held switch, against iOS 27 footage
- [ ] Per-corner give for a landing drop: iOS menus land lopsided for a frame or two, ours stay symmetric

### Reach and speed
- [ ] Web build of the showcase on a static page (GitHub Pages). wgpu runs on wasm32 through WebGPU (WebGL2 with the `webgl` feature) and winit draws into a canvas. To do in rust-glass: async adapter and device setup instead of `pollster`, `web-time` instead of `std::time::Instant`, no clipboard, trace file or AccessKit adapter on the web, a bundled font since the browser has no system fonts, then a wasm-bindgen build with an `index.html`
- [ ] Try the accessibility tree with VoiceOver on macOS (needs a Mac)
- [ ] Try the accessibility tree with Orca on Linux (needs a Linux desktop)
- [x] Touch scrolling with momentum, in scroll areas and wheel pickers
- [ ] The first frames of a full page blur cost about 24 ms on Intel UHD while the GPU clocks up from idle (album view). The sharp copy is gone and the inside is drawn at half resolution; what is left is the clock
- [ ] At 4K on Intel UHD a render pass over the scene costs about 7 ms even when it draws nothing (Vulkan and DirectX 12 alike). Try fewer scene passes. A scene texture that also allows storage use measures the same (2026-12-24)
- [x] The frame budget on the macOS runner stays steady: -2.0 to +4.2 percent over three pushes (2026-12-24)

### Glass Studio: export settings as Rust
- [x] Glass Studio in place of the Material Lab: a slider for every `Material` field of the four theme materials, and the theme settings (glass tint, accent, dark mode, contrast, reduce transparency and motion)
- [x] Live preview on a button, a switch, a slider, a segmented control, a combo box, a tab bar and a lens, over any wallpaper
- [x] "Export as Rust" asks where to save, with the file dialog of the system, and writes a Rust file with `pub fn material() -> Material` and `pub fn theme() -> Theme`, leaving out values that match the defaults
- [x] Copy the same code to the clipboard
- [x] Load from a file picked in the file dialog of the system, which lists Rust files. Files that are not valid Rust or hold no theme are turned down with the reason
- [x] A test that compiles an exported file
- [x] Four photo wallpapers from Unsplash in the example apps, in the style of the iOS 27 and macOS 27 abstract wallpapers

### Glass Studio: the component guide
`examples/glass-studio`, an app of its own: a table of every component, drawn live, with its name below. A click opens the component with the code that draws it. The studio page is part of it, and the showcase only shows the components at work.

#### 1. One file per example
- [x] `examples/glass-studio/src/components/`: one small file per component. The app runs the file and shows its text through `include_str!`, so the code on screen is the code that runs
- [x] An entry per component: name, group, one line on what it is for, the examples, and links to its section of the guide and to docs.rs
- [x] A test that every widget in the prelude has an entry, so new components cannot be left out

#### 2. Table
- [x] Grid of equal tiles with a live preview at rest and the name below, as many columns as fit, two on a phone screen
- [x] Ten groups, from buttons to layout and glass, each with a page in the sidebar
- [x] Search field that filters by name and group, and a line of text when nothing matches
- [x] Tiles reached with Tab and the arrow keys, opened with Enter, and named for screen readers

#### 3. Component view
- [x] The tile grows into the view with `Context::morph`, and Back or Escape returns to the same scroll position
- [x] The component at full size over the wallpaper, ready to use, with switches for light and dark, desktop and touch, and enabled and disabled
- [x] Variants, such as every kind and size of a button, each with its own code
- [x] Code panel with line numbers, colors, sideways scrolling for long lines, and a Copy button that confirms with a toast
- [x] Table of the builder options with type, default and meaning, read from the source of the crate
- [x] Buttons for the previous and next component

#### 4. Checks
- [x] The app has `--capture`, `--exact`, `--sizes` and `--bench`, and CI runs its frame budget. Previews outside the visible part of the table are skipped
- [x] A capture of every component view in light and dark
- [x] A section in the README and a line in the guide that point to the app
- [x] A preview as high as its component, code that can be selected and copied in part, and the standard terms of UI frameworks
- [x] Pictures of Glass Studio in the README

### Motion
- [ ] Check on the Windows desktop whether edges still look pixelated during morphs now that `Quality::Auto` ignores the clock up after idle; run with `RUST_GLASS_TRACE` to see the quality step of each frame
- [ ] Sheets and alerts could open on `Liquid` too, and the split button could use it for its drops
- [ ] The album and `Context::morph` could squeeze and stretch with their change of speed like thumbs

### Keyboard
- [x] Arrow keys, Home, End and type to select in menus and combo boxes, with focus on the first item when a menu opens from the keyboard
- [x] Default button in alerts that Enter presses
- [x] Arrow keys for the color area of the color picker (2026-12-24)

### Look
- [x] Soft bright lip along the top of the held tab selection over white (2026-12-21)
- [x] Held tab selection at the size of iOS 27, 105 by 71 points, compared at the true scale of the clip (2026-12-21)
- [x] Light tab bar over white: outline, inner shade and shadow measured on iOS 27 Phone and App Store, pinned at five screen scales (2026-12-23)
- [x] Held slider thumb matched to iOS 27 Settings: no rainbow, hollow shadow, size and track (2026-12-22)
- [x] Tinted light glass and large light panels matched to iOS 27 (2026-12-22)

### Speed
- [x] Bench repeats each page and interaction and keeps the fastest pass (2026-12-21)
- [x] Up to four damage rectangles instead of one, for things that animate far apart, checked with `--exact` (2026-12-24)

## Backlog
- [ ] Drag and drop between windows and to other apps
- [ ] Image tests against stored reference renders
- [ ] egui integration (the approach is in the roadmap)

## Done (recent)
- [x] Linux tests in CI run one at a time (2026-12-24)
- [x] Dark segmented controls and slider tracks as clear as on iOS 27 (2026-12-24), pinned by `a_dark_segmented_control_is_clear_as_on_ios_27`
- [x] Tests that measure text pass with the fonts of any system (2026-12-24)
- [x] One system of motion and touch (2026-12-23): shared thumb, press, drag, flick and opening springs, and controls that come back into view already in their place; pinned by tests in `tests/interaction.rs`
- [x] Robustness audit (2026-12-22): numbers and text of any kind, long labels, images of any size, a lost graphics device, covered windows, cancelled presses, links and password fields, deeply nested masks, long reordered lists
- [x] Glass tone and edge rebuilt from iOS 27 measurements (2026-12-21): brightness curve with full color, level rim, side line, transparency slider; `glass_shows_the_colors_that_ios_27_shows` pins the colors
- [x] Audit fixes (2026-12-21): keyboard focus inside alerts and sheets, scrolling and press glow independent of the refresh rate, idle tooltips, one glass for the overflow menu, text cache by font family, oversized glyphs
- [x] Overlay fixes (2026-12-21): a sheet dims only its own area, and the target of a context menu with a preview stays visible in every frame as it closes
- [x] Glass shader fixes (2026-12-21): the bend runs out smoothly in the neck between merging shapes, and wide rainbows take a step for every pixel and a half
- [x] Speed and cleanup pass (2026-12-03): a glass container keeps its lists from frame to frame, `Context::take` keeps the stored entry, springs at rest return at once, shared column layout code in `Ui`; the renderer grows its buffers for adaptive glass and glass levels on demand; `Corner::Each` for concentric corners per corner; README with a feature list and performance table, how the glass is drawn moved to the guide
- [x] Foundations (2026-11-30): `GlassContainer` with blending, unions and glass that flows in and out by id; `Fill`, `Ui::spacer` and `Ui::concentric`; inline glass shapes; KDE button order; `SettingsRow` controls that can grow; ids for equal items in `Ui::reorder`; warnings at the renderer's limits; a frame budget that tolerates a drifting runner; the Lists & Drag page down from about 960 to 310 allocations per frame
- [x] Platform and idiom (2026-11-30): `Platform`, `Idiom` and `ButtonOrder` in the theme, alert buttons in the platform's order, long press for context menus, 44 point touch targets, a platform preview on the Settings page; `card` and `glass_panel` share one layout, and one press slop serves taps, double clicks, long presses and drags
