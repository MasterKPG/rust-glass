//! Frame budget: times every page and counts the work of a set of
//! interactions (`--bench FILE`), and compares two such files
//! (`--compare BASE HEAD`). CI runs both on the commit before a push and on
//! the push itself, on the same machine, and fails when the push is more than
//! 25 percent slower.
//!
//! A file has one value per line: kind, name and value, separated by tabs.
//! The counts (passes, captured pixels, heap allocations of a frame, frames
//! until rest) are the same on every run and fail at 15 percent, captured
//! pixels at 60 percent, since a new look of the glass moves them the most.
//! Times change from run to run: the sum of all pages fails at 25 percent, a
//! single page at 40 percent, and the time of an interaction is shown but
//! never fails.

use std::collections::BTreeMap;

use rust_glass::input::Event;
use rust_glass::prelude::*;

use crate::rig::{DT, Pages, Rig};

/// How much worse the time of all pages may get before the comparison fails.
const ALLOWED_TOTAL: f64 = 0.25;

/// How much worse a value of `kind` may get before the comparison fails.
fn allowed(kind: &str) -> f64 {
    match kind {
        "page_ms" => 0.40,
        "motion_ms" => f64::INFINITY,
        "captured_kpx" => 0.60,
        _ => 0.15,
    }
}

/// Frames timed per page and pass. A page keeps their median.
const FRAMES: usize = 15;
/// How often everything is measured. Every time keeps its fastest pass. The
/// passes are seconds apart, so a machine that is busy for a moment slows
/// down one of them and not the result.
const PASSES: usize = 3;

/// The longest an interaction may take to come to rest, in seconds.
const MAX_SECONDS: f64 = 6.0;

/// Time of the last frame in milliseconds: on the GPU where it can be
/// measured, else from start to finish on the CPU.
fn frame_ms<A>(rig: &Rig<A>, wall: f64) -> f64 {
    rig.host.info.gpu.gpu_ms_last.map_or(wall, |ms| ms as f64)
}

fn step_timed<A: Pages>(rig: &mut Rig<A>, events: &[Event]) -> f64 {
    let t = std::time::Instant::now();
    rig.step(events);
    let wall = t.elapsed().as_secs_f64() * 1000.0;
    frame_ms(rig, wall)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Values of one run, by kind and name.
#[derive(Default)]
pub struct Sheet {
    lines: Vec<(String, String, f64)>,
}

impl Sheet {
    fn add(&mut self, kind: &str, name: &str, value: f64) {
        self.lines.push((kind.into(), name.into(), value));
    }

    /// Takes over every time that was faster in `pass`. The counts are the
    /// same in every pass.
    fn keep_fastest(&mut self, pass: &Sheet) {
        for (kind, name, value) in self.lines.iter_mut().filter(|l| l.0.ends_with("_ms")) {
            let again = pass.lines.iter().find(|l| (&l.0, &l.1) == (&*kind, &*name));
            *value = again.map_or(*value, |l| value.min(l.2));
        }
    }
}

/// Runs frames until the window would sleep and returns how many frames a
/// window draws on the way, and their time. A frame is drawn when the one
/// before asked for it, or when a frame asked for later is due.
fn until_rest<A: Pages>(rig: &mut Rig<A>) -> (f64, f64) {
    let start = rig.host.ctx.time;
    let (mut frames, mut ms, mut quiet) = (1.0, frame_ms(rig, 0.0), 0);
    let mut wanted = (rig.host.ctx.wants_repaint(), rig.host.ctx.repaint_deadline());
    while rig.host.ctx.time - start < MAX_SECONDS && quiet < 6 {
        let now = rig.host.ctx.time + DT as f64;
        let drawn = wanted.0 || wanted.1.is_some_and(|at| at <= now + 1e-6);
        let t = step_timed(rig, &[]);
        if drawn {
            frames += 1.0;
            ms += t;
            quiet = 0;
        } else {
            quiet += 1;
        }
        wanted = (rig.host.ctx.wants_repaint(), rig.host.ctx.repaint_deadline());
    }
    (frames, ms)
}

/// Runs one frame with `events` and then until the window would sleep.
pub fn interaction<A: Pages>(sheet: &mut Sheet, rig: &mut Rig<A>, name: &str, events: &[Event]) {
    rig.step(events);
    let (frames, ms) = until_rest(rig);
    sheet.add("frames", name, frames);
    sheet.add("motion_ms", name, ms);
}

/// Presses `offset` away from the middle of the marked widget and returns
/// the release, for [`interaction`].
pub fn click<A: Pages>(rig: &mut Rig<A>, mark: &str, offset: Vec2) -> [Event; 1] {
    rig.move_to(rig.mark(mark) + offset);
    rig.step(&[Event::PointerDown]);
    [Event::PointerUp]
}

/// Writes the frame budget of an app to `path`: every page, and what
/// `interactions` adds with [`interaction`].
pub fn run<A: Pages>(path: &str, interactions: fn(&mut Sheet, &mut Rig<A>)) -> Result<(), String> {
    let mut gpu = String::new();
    let mut sheet = Sheet::default();
    for pass in 0..PASSES {
        // A new app, since the interactions leave the old one changed.
        let mut rig = Rig::new(1770, 1170, 1.5)?;
        let now = measure(&mut rig, interactions);
        if pass == 0 {
            gpu = rig.host.describe();
            sheet = now;
        } else {
            sheet.keep_fastest(&now);
        }
    }
    println!("{gpu} at 1770 x 1170, the fastest of {PASSES} passes");
    let mut out = format!("# {gpu}\n");
    for (kind, name, value) in &sheet.lines {
        println!("{kind:<14} {name:<20} {value:>10.2}");
        out += &format!("{kind}\t{name}\t{value}\n");
    }
    std::fs::write(path, out).map_err(|e| e.to_string())
}

/// Measures every page and every interaction once.
fn measure<A: Pages>(rig: &mut Rig<A>, interactions: fn(&mut Sheet, &mut Rig<A>)) -> Sheet {
    let mut sheet = Sheet::default();
    for page in A::pages() {
        rig.open(page, A::wallpaper(page));
        let name = &A::title(page);
        // What a page at rest draws again, frame after frame.
        rig.step(&[]);
        sheet.add("still_kpx", name, (rig.host.info.gpu.redrawn_px / 1000) as f64);
        rig.host.set_full_redraw(true);
        for _ in 0..4 {
            rig.step(&[]);
        }
        let ms = median((0..FRAMES).map(|_| step_timed(rig, &[])).collect());
        let gpu = rig.host.info.gpu;
        rig.host.set_full_redraw(false);
        // Allocations of a frame that runs the UI and draws the page in full.
        let before = crate::allocations();
        rig.host.set_full_redraw(true);
        rig.host.ctx.request_repaint();
        rig.step(&[]);
        rig.host.set_full_redraw(false);
        let allocs = crate::allocations() - before;
        sheet.add("allocs", name, allocs as f64);
        sheet.add("page_ms", name, ms);
        sheet.add("passes", name, gpu.passes as f64);
        sheet.add("captured_kpx", name, (gpu.captured_px / 1000) as f64);
        sheet.add("shapes", name, gpu.shapes as f64);
    }
    interactions(&mut sheet, rig);
    sheet
}

/// The best and the worst value of each kind and name over several runs.
type Runs = BTreeMap<(String, String), (f64, f64)>;

/// Reads one or more files written by [`run`], separated by commas, and
/// keeps the best and the worst of each value.
fn read(list: &str) -> Result<Runs, String> {
    let mut values = Runs::new();
    for path in list.split(',') {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        for line in text.lines().filter(|l| !l.starts_with('#') && !l.is_empty()) {
            let mut parts = line.split('\t');
            let (Some(kind), Some(name), Some(value)) = (parts.next(), parts.next(), parts.next()) else {
                return Err(format!("{path}: cannot read {line:?}"));
            };
            let value: f64 = value.parse().map_err(|_| format!("{path}: cannot read {line:?}"))?;
            let key = (kind.to_string(), name.to_string());
            let range = values
                .get(&key)
                .map_or((value, value), |&(lo, hi): &(f64, f64)| (lo.min(value), hi.max(value)));
            values.insert(key, range);
        }
    }
    Ok(values)
}

/// How much a value of `kind` may grow without counting, on top of
/// [`allowed`]. Small times jitter by a fraction of a millisecond, and a
/// frame more or less is no regression.
fn slack(kind: &str) -> f64 {
    match kind {
        "page_ms" => 0.15,
        "frames" => 2.0,
        "still_kpx" | "captured_kpx" => 32.0,
        "shapes" => 8.0,
        "allocs" => 16.0,
        _ => 0.0,
    }
}

/// Compares the runs in `base` with those in `head`, prints every value and
/// fails when one got worse than its limit.
pub fn compare(base: &str, head: &str) -> Result<(), String> {
    let (base, head) = (read(base)?, read(head)?);
    let mut worse = Vec::new();
    println!("{:<14} {:<20} {:>10} {:>10} {:>8}", "kind", "name", "base", "head", "change");
    for ((kind, name), &(now, _)) in &head {
        let Some(&(before, slowest)) = base.get(&(kind.clone(), name.clone())) else {
            println!("{kind:<14} {name:<20} {:>10} {now:>10.2}      new", "");
            continue;
        };
        let change = if before > 0.0 { (now / before - 1.0) * 100.0 } else { 0.0 };
        // Times measure against the slowest run of the base, counts against
        // the one value every run gives.
        let reference = if kind.ends_with("_ms") { slowest } else { before };
        let over = now > reference * (1.0 + allowed(kind)) + slack(kind);
        let mark = if over { "  <- over budget" } else { "" };
        println!("{kind:<14} {name:<20} {before:>10.2} {now:>10.2} {change:>+7.1}%{mark}");
        if over {
            worse.push(format!("{kind} of {name}: {before:.2} -> {now:.2}"));
        }
    }
    // A page that only one of them has is no change in speed.
    let total = |m: &Runs, worst: bool| {
        m.iter()
            .filter(|(key, _)| key.0 == "page_ms" && base.contains_key(key) && head.contains_key(key))
            .map(|(_, &(lo, hi))| if worst { hi } else { lo })
            .sum::<f64>()
    };
    let (before, slowest, now) = (total(&base, false), total(&base, true), total(&head, false));
    if before > 0.0 {
        println!("all pages: {before:.2} ms -> {now:.2} ms ({:+.1}%)", (now / before - 1.0) * 100.0);
        if now > slowest * (1.0 + ALLOWED_TOTAL) {
            worse.push(format!("all pages: {before:.2} -> {now:.2} ms"));
        }
    }
    if worse.is_empty() {
        println!("Within the frame budget.");
        Ok(())
    } else {
        Err(format!("Over the frame budget:\n{}", worse.join("\n")))
    }
}

#[cfg(test)]
mod tests {
    use super::{Sheet, compare};

    #[test]
    fn a_time_keeps_its_fastest_pass_and_a_count_its_first() {
        let sheet = |ms, allocs| {
            let mut s = Sheet::default();
            s.add("page_ms", "Buttons", ms);
            s.add("allocs", "Buttons", allocs);
            s
        };
        let mut all = sheet(3.0, 300.0);
        all.keep_fastest(&sheet(2.0, 290.0));
        all.keep_fastest(&sheet(4.0, 290.0));
        assert_eq!(all.lines.iter().map(|l| l.2).collect::<Vec<_>>(), [2.0, 300.0]);
    }

    fn sheet(dir: &std::path::Path, name: &str, buttons: f64, settings: f64, allocs: f64) -> String {
        let path = dir.join(name);
        let text = format!(
            "# test\npage_ms\tButtons\t{buttons}\npage_ms\tSettings\t{settings}\nallocs\tButtons\t{allocs}\n"
        );
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn drift_between_runs_of_the_base_is_not_a_regression() {
        let dir = std::env::temp_dir().join(format!("bench-drift-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Times of the macOS runner on 2026-11-29: the same build ran 30
        // percent apart, and the push landed near the slow run.
        let base = [sheet(&dir, "b1", 3.05, 2.31, 316.0), sheet(&dir, "b2", 3.99, 3.42, 316.0)].join(",");
        let head = [sheet(&dir, "h1", 4.77, 3.71, 316.0), sheet(&dir, "h2", 4.72, 3.68, 316.0)].join(",");
        assert!(compare(&base, &head).is_ok());
        // A steady base still catches a page that got much slower, and a count
        // that grew.
        let base = [sheet(&dir, "b3", 3.0, 2.3, 316.0), sheet(&dir, "b4", 3.1, 2.4, 316.0)].join(",");
        let slow = [sheet(&dir, "h3", 4.6, 2.3, 316.0), sheet(&dir, "h4", 4.7, 2.4, 316.0)].join(",");
        assert!(compare(&base, &slow).is_err());
        let more = [sheet(&dir, "h5", 3.0, 2.3, 400.0), sheet(&dir, "h6", 3.0, 2.3, 400.0)].join(",");
        assert!(compare(&base, &more).is_err());
        std::fs::remove_dir_all(&dir).ok();
    }
}
