//! Spikey as a rochat logo, following rochat's logo spec, version 1:
//!
//! - No imports: the module can't reach anything outside itself.
//! - Exports `memory`, and:
//!   - `logo_version() -> u32`: 1.
//!   - `logo_length() -> f32`: the loop's length in seconds.
//!   - `logo_frame(t: f32, background: u32) -> u32`: draws the frame at `t`
//!     seconds (0 ≤ t < length; 0 is the resting frame, the official icon)
//!     on `background` (0xRRGGBB), and returns where in `memory` it is:
//!
//!     ```text
//!     u32 polygon count
//!     per polygon, back to front:
//!         u32 colour, 0xRRGGBBAA
//!         u32 point count
//!         point count × (f32 x, f32 y), in a 0–1 square, y down
//!     ```
//!
//!     All little-endian. The frame stays valid until the next call.
//!
//! The loop is chosen when building: the pulse, or the `spin` or `full`
//! feature.

mod geometry;
mod icon;
#[allow(dead_code)]
mod scene;

use std::cell::RefCell;

#[cfg(all(feature = "spin", feature = "full"))]
compile_error!("pick one loop: the `spin` feature or the `full` one");

#[cfg(feature = "spin")]
const TIMELINE: &scene::Timeline = &scene::SPIN;
#[cfg(feature = "full")]
const TIMELINE: &scene::Timeline = &scene::FULL;
#[cfg(not(any(feature = "spin", feature = "full")))]
const TIMELINE: &scene::Timeline = &scene::PULSE;

thread_local! {
    /// The last frame, reused so drawing doesn't allocate once it's grown.
    static FRAME: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn logo_version() -> u32 {
    1
}

#[unsafe(no_mangle)]
pub extern "C" fn logo_length() -> f32 {
    TIMELINE.length as f32
}

#[unsafe(no_mangle)]
pub extern "C" fn logo_frame(t: f32, background: u32) -> u32 {
    let polygons = scene::scene_on(TIMELINE, t as f64, background & 0xff_ffff);
    let scale = 1. / scene::VIEWBOX;
    FRAME.with_borrow_mut(|frame| {
        frame.clear();
        frame.push(polygons.len() as u32);
        for polygon in &polygons {
            frame.push(polygon.color << 8 | 0xff);
            frame.push(polygon.points.len() as u32);
            for &(x, y) in &polygon.points {
                frame.push(((x * scale) as f32).to_bits());
                frame.push(((y * scale) as f32).to_bits());
            }
        }
        frame.as_ptr() as u32
    })
}
