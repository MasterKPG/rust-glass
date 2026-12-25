# Roadmap

Where the project is going. Short-term tasks are in [TODO.md](TODO.md).

## Goal

A Rust UI framework whose controls look and move like Liquid Glass on every desktop platform, fast enough for integrated GPUs.

## Milestones

### v0.1: Material and core widgets (released 2026-11-25)
- Glass renderer with adaptive materials
- Core widgets and the showcase
- Guide, API docs and the first release on crates.io

### v0.2: Real apps (released 2026-11-26)
- Screen reader support through AccessKit
- Horizontal scrolling, long lists, drag and drop
- Text editing with undo and input methods
- Tests and renders on Windows, macOS and Linux

### v0.3: Clarity and motion (released 2026-11-26)
- Clear names, one module per widget, API docs for every item
- A showcase that is easy to read
- Elements that morph from one view into another
- Content blur during transitions
- Polish of every transition: menus, overlays, collapsing sections, presses and drags

### v0.4: Speed (released 2026-11-28)
Goal: a steady frame rate on integrated GPUs at 4K, with no loss in how glass looks.
- A frame budget per showcase page, checked in CI against the commit before each push: GPU time, passes, captured pixels, allocations and frames until rest. A page drawn in full takes 3.2 to 5 ms of GPU time at 1770 x 1170 on Intel UHD Graphics.
- Damage tracking for the whole window: a still frame costs about 0.4 ms
- Blurred glass read from a lower level of the blur chain (captures down about 70 percent), and the inside of large blurred glass drawn at half resolution
- An automatic quality step for GPUs that cannot keep up. Measured at 4K on Intel UHD Graphics, the time goes to the pixels glass covers, not its shading, so the first step drops glass shadows
- Renderer and widget state reuse their memory from frame to frame. What still allocates per frame is mostly inside wgpu, and the count is part of the frame budget
- Springs that stop when the change is no longer visible, so the window goes idle sooner

### v0.5: Components and Glass Studio (released 2026-12-25)
Goal: the controls an app needs, with the look, motion and morphs of Liquid Glass and the window behavior of the platform it runs on, built on a few shared primitives, and an app to see and tune them.
- Platform and idiom: desktop and touch behavior, and the conventions of Windows, macOS and Linux
- Glass containers whose shapes merge, split and morph by id
- Layout: flexible and fixed spacers, size limits and concentric corners
- Presentations that grow out of their control: sheets, confirmation dialogs, context menus with a preview, menu sections and submenus
- Bars driven by scrolling: large titles, a tab bar that minimizes, the scroll edge effect
- On top of these: grouped toolbars with an overflow menu, sheet detents, date, time and wheel pickers, and swipe actions
- The transparency setting of iOS 27, from ultra clear to fully tinted, as `Theme::glass_tint`
- Glass Studio: every component in a table, each opening on a live version with the code that draws it, and a slider for every material and theme setting, with export to a Rust file and back

### v0.6: Desktop forms
Goal: the desktop form of macOS 27 for every component. Each component keeps one API with a desktop form from macOS 27 and a touch form from iOS 27, and its other styles are options. The forms are measured on recordings of macOS 27 and iOS 27.
- Desktop sizes, and the desktop form of the navigation bar, toolbar and pickers
- A sidebar that is part of the window, split view and inspector
- Popovers, and pickers inside menus
- Tables with sortable columns, outline lists and token fields
- Inactive window states
- Badges, edit mode in lists, and a segmented control on glass

### v0.7: Reach
Goal: usable outside its own window.
- Renderer usable inside an existing wgpu app
- egui integration with the same look (below)
- Web build through WebGPU (WebGL2 as a fallback), and the showcase on a static page on GitHub Pages so users can try it in the browser. The work is in rust-glass: async GPU setup, a clock that works in the browser, no clipboard, trace file or AccessKit adapter on the web, and a bundled font
- Touch gestures beyond scrolling, and tilt from device sensors
- Screen readers checked with VoiceOver and Orca

### v1.0: Stable
Goal: the first stable version, with an API that keeps working across minor releases.
- A stable public API, with breaking changes only in major versions
- Open contributions: a CONTRIBUTING guide, issue and pull request templates, and review of outside pull requests

### v2.0: Phones and tablets
Goal: apps on Android, then iOS, once the desktop and web versions are steady. Components bring their touch form from v0.5 and v0.6. Until then rust-glass targets desktops and the browser.
- Android entry point and iOS packaging, and the drawing surface dropped and rebuilt when the app is suspended and resumed
- Touch gestures beyond scrolling
- Safe areas and the status bar
- The on-screen keyboard: bars and search fields that ride up with it

## egui integration
egui draws everything in one render pass. Glass has to sample what is already drawn below it, so glass widgets cannot simply be dropped into that pass. The plan keeps egui for layout, input and its own widgets, and lets rust-glass render the frame:

1. A crate `rust-glass-egui` with a renderer that takes egui's tessellated output (meshes and paint callbacks, in order) in place of `egui_wgpu::Renderer`.
2. egui meshes are drawn into the rust-glass scene texture through a mesh pipeline. A glass widget adds a paint callback that carries its `Glass` description.
3. When the renderer reaches a glass callback, it plans passes the way it does today: what was drawn so far becomes the backdrop, the glass is drawn, and egui content continues on top. Glass sees the egui widgets below it, and egui widgets draw over glass.
4. Glass widgets with egui's API, such as `ui.add(GlassButton::new("Share"))`, plus a theme that sets egui's visuals to match: text colors, fills and corner radii.
5. Springs run on egui's animation time, and adaptive light and dark uses the same backdrop measurement as now.

A first spike checks two risks. egui_wgpu pins its own wgpu version, so the renderer may have to follow egui's wgpu releases. And egui expects a single pass, so the custom renderer has to be a drop-in replacement for the wgpu backend of eframe.

## Not planned
- A software renderer.
