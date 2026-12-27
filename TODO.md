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
- [x] Version 0.5.1 set and its changes listed (2026-12-26)
- [x] Higher limits of the frame budget, steady counts for Glass Studio, and a build folder of its own for the commit before a push (2026-12-27)
- [x] Pictures and clips of the preview folder rendered again for v0.5.1 (2026-12-26)
- [x] Menus and sheets that open with the transparency that is set (2026-12-26), pinned by `glass_turns_into_other_glass_without_a_jump_at_any_transparency`
- [x] Checks of the development branch down from 70 to about 25 minutes (2026-12-26): Glass Studio is drawn on macOS only, its tests run on every system
- [x] Glass that merges like liquid in motion and rests in its own shape (2026-12-25), pinned by the tests of `merge.rs`, `container.rs` and `tab_bar.rs`
- [x] Glass that leaves a container flows into one neighbour and leaves the others alone (2026-12-26), pinned by `leaving_glass_joins_only_the_neighbour_it_flows_into`
- [x] A third less GPU time for a whole page (2026-12-26), pinned by `large_shapes_look_the_same_in_one_piece_and_in_tiles` and `glass_covers_its_shadow_as_far_as_it_shows`
- [x] Icon lines with the weight of iOS 27 (2026-12-25)
- [x] Edge bend, haze and rainbow of glass measured on iOS 27 (2026-12-25), pinned by `only_a_held_drop_splits_light_into_a_rainbow` and `the_haze_of_glass_follows_the_transparency_setting`
- [x] Light segmented controls and slider tracks as clear as on iOS 27 (2026-12-25), pinned by `a_segmented_control_is_clear_as_on_ios_27`
- [x] Switches that are off with the track of iOS 27 and no shadow under a resting thumb (2026-12-25), pinned by `a_switch_that_is_off_matches_ios_27`
