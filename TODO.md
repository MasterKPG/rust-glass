# TODO

Short-term work. The long-term plan is in [ROADMAP.md](ROADMAP.md).

## In progress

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
- [ ] The first frames of a full page blur cost about 24 ms on Intel UHD while the GPU clocks up from idle (album view). The sharp copy is gone and the inside is drawn at half resolution; what is left is the clock
- [ ] At 4K on Intel UHD a render pass over the scene costs about 7 ms even when it draws nothing (Vulkan and DirectX 12 alike). Try fewer scene passes. A scene texture that also allows storage use measures the same (2026-12-24)

### Motion
- [ ] Check on the Windows desktop whether edges still look pixelated during morphs now that `Quality::Auto` ignores the clock up after idle; run with `RUST_GLASS_TRACE` to see the quality step of each frame
- [ ] Sheets and alerts could open on `Liquid` too, and the split button could use it for its drops
- [ ] The album and `Context::morph` could squeeze and stretch with their change of speed like thumbs

## Backlog
- [ ] Drag and drop between windows and to other apps
- [ ] Image tests against stored reference renders
- [ ] egui integration (the approach is in the roadmap)

## Done (recent)
- [x] Light segmented controls and slider tracks as clear as on iOS 27 (2026-12-25), pinned by `a_segmented_control_is_clear_as_on_ios_27`
- [x] Switches that are off with the track of iOS 27 and no shadow under a resting thumb (2026-12-25), pinned by `a_switch_that_is_off_matches_ios_27`
- [x] v0.5 released (2026-12-25)
- [x] Components on shared primitives (2026-12-24): navigation bar and toolbar with groups, spacers and an overflow menu, sheets with several sizes, menus with sections and submenus, context menus with a preview, confirmations, date, time and wheel pickers, page dots, slider ticks, swipe actions, pull to refresh, and a tab bar with search that minimizes on scroll, each measured on iOS 27
- [x] Glass Studio (2026-12-24): every component drawn live with its code and options, and a studio for materials and themes that exports a Rust file and loads it back
- [x] Layout (2026-12-03): flexible spacers, size limits, wrapping rows, concentric corners, and a window minimum size taken from the content
- [x] Keyboard (2026-12-24): menus, combo boxes, alerts and the color area of the color picker
- [x] Pictures and clips of the preview folder rendered again for v0.5 (2026-12-24)
- [x] Linux tests in CI run one at a time, and pages drawn with extreme numbers get 20 seconds on slow runners (2026-12-24)
- [x] Dark segmented controls and slider tracks as clear as on iOS 27 (2026-12-24), pinned by `a_segmented_control_is_clear_as_on_ios_27`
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
