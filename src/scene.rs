//! The animation as a pure function of time: `scene(timeline, seconds)`
//! returns the polygons to paint, back to front, in stage units.
//!
//! Two loops. FULL (12 s): the polyhedron grows from a ball into its spikes while it
//! tumbles in, settles head-on, and flattens (perspective off, shading down to
//! two tones, gaps open between the rhombi). Then it turns into the official
//! icon, Spikey's skeleton: the gaps redden into its bands while the faces
//! whiten and move onto its holes. It holds, and spins away again.
//!
//! SPIN (9 s), from the icon and back: skeleton, filled up (the flat shaded
//! rhombi), inflated (depth and light), one turn about a tilted axis, then the
//! same in reverse.
//!
//! PULSE (5 s): skeleton straight to inflated, the two morphs overlapping,
//! lingers, and back.

use crate::geometry::{FACES, KIND, RADII, VERTICES};
use crate::icon::{HOLES, OUTLINE};

/// The stage is a VIEWBOX × VIEWBOX square, y down.
pub const VIEWBOX: f64 = 300.;
/// Stage units per model unit: the flat star's radius.
const STAR: f64 = 128.;
/// Camera distance in model units (the star has radius 1).
pub const CAMERA: f64 = 4.5;
/// The flat shading's two tones: faces tilted towards the viewer, and the
/// steeper ones. LIGHT is also the official icon's red (#d10).
pub const LIGHT: u32 = 0xdd1100;
pub const DARK: u32 = 0xa30d00;
/// The stage behind everything, which the icon's holes show.
pub const BACKGROUND: u32 = 0xffffff;
/// Head-on, every visible face has one of two tilts: cos θ = √((5 ± √5)/10).
const TILT_LIGHT: f64 = 0.850_650_808_352_039_9;
const TILT_DARK: f64 = 0.525_731_112_119_133_7;
/// White gap between rhombi in the flat logo, in stage units.
const GAP: f64 = 3.;
/// Projected faces with less area than this (stage units²) are edge-on.
const EDGE_ON: f64 = 1e-3;

/// A cubic-bezier easing curve, as CSS gives one: (x1, y1, x2, y2).
#[derive(Clone, Copy)]
pub struct Ease(f64, f64, f64, f64);

const IN_OUT: Ease = Ease(0.42, 0., 0.58, 1.);
const IN: Ease = Ease(0.42, 0., 1., 1.);
/// Fast start, long glide: for the tumble running down.
const GLIDE: Ease = Ease(0.2, 0.55, 0.35, 1.);
/// Overshoots and comes back.
const BACK: Ease = Ease(0.34, 1.56, 0.64, 1.);

impl Ease {
    fn apply(self, x: f64) -> f64 {
        let Ease(x1, y1, x2, y2) = self;
        let bezier =
            |t: f64, a: f64, b: f64| 3. * (1. - t).powi(2) * t * a + 3. * (1. - t) * t * t * b + t.powi(3);
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..30 {
            let t = (lo + hi) / 2.;
            if bezier(t, x1, x2) < x {
                lo = t;
            } else {
                hi = t;
            }
        }
        bezier((lo + hi) / 2., y1, y2)
    }
}

/// A keyframe track: (seconds, value, easing towards the next key). Holds its
/// first value before the first key and its last after the last.
type Track = &'static [(f64, f64, Ease)];

fn at(track: Track, t: f64) -> f64 {
    if t <= track[0].0 {
        return track[0].1;
    }
    for pair in track.windows(2) {
        let ((t0, v0, ease), (t1, v1, _)) = (pair[0], pair[1]);
        if t < t1 {
            return v0 + (v1 - v0) * ease.apply((t - t0) / (t1 - t0));
        }
    }
    track[track.len() - 1].1
}

/// Everything a loop animates, as keyframe tracks. Angles in degrees.
pub struct Timeline {
    pub length: f64,
    scale: Track,
    /// 0: every vertex on the inner sphere (a ball); 1: the true polyhedron.
    spikes: Track,
    yaw: Track,
    pitch: Track,
    roll: Track,
    /// Turn about SPIN_AXIS, after yaw, pitch and roll.
    spin: Track,
    /// 0: shaded 3D; 1: the flat logo.
    flat: Track,
    /// 0: the flat shaded rhombi; 1: the official icon.
    icon: Track,
}

const ZERO: Track = &[(0., 0., IN_OUT)];
const ONE: Track = &[(0., 1., IN_OUT)];

pub const FULL: Timeline = Timeline {
    length: 12.,
    scale: &[(0., 0., BACK), (1., 1., IN_OUT), (9.9, 1., IN), (10.9, 0., IN)],
    spikes: &[(0.4, 0., BACK), (1.9, 1., IN_OUT), (9.6, 1., IN_OUT), (10.6, 0., IN)],
    yaw: &[
        (0., 320., GLIDE),
        (4.4, -5., IN_OUT),
        (4.9, 1.5, IN_OUT),
        (5.3, 0., IN_OUT),
        (9.4, 0., IN),
        (10.9, -200., IN),
    ],
    pitch: &[
        (0., -50., GLIDE),
        (4.4, 4., IN_OUT),
        (4.9, -1.2, IN_OUT),
        (5.3, 0., IN_OUT),
        (9.4, 0., IN),
        (10.9, 45., IN),
    ],
    roll: &[(0., 110., GLIDE), (4.6, 0., IN_OUT), (9.4, 0., IN), (10.9, -70., IN)],
    spin: ZERO,
    flat: &[(5.1, 0., IN_OUT), (5.9, 1., IN_OUT), (9.1, 1., IN_OUT), (9.7, 0., IN_OUT)],
    icon: &[(5.9, 0., IN_OUT), (6.9, 1., IN_OUT), (8.5, 1., IN_OUT), (9.2, 0., IN_OUT)],
};

/// The turn in SPIN: tilted towards the viewer and to the right, so the spikes
/// sweep across and around rather than round a turntable. Any full turn ends
/// exactly where it began.
const SPIN_AXIS: V3 = [0.32, 1., 0.3];

pub const SPIN: Timeline = Timeline {
    length: 9.,
    scale: ONE,
    spikes: ONE,
    yaw: ZERO,
    pitch: ZERO,
    roll: ZERO,
    // 2.8–5.6 s: one turn, then a small settle back past home.
    spin: &[(2.8, 0., IN_OUT), (5.4, 363., IN_OUT), (5.75, 359., IN_OUT), (6., 360., IN_OUT)],
    // Inflates 2.0–2.8 s, deflates 6.2–7.0 s.
    flat: &[(2., 1., IN_OUT), (2.8, 0., IN_OUT), (6.2, 0., IN_OUT), (7., 1., IN_OUT)],
    // Skeleton until 0.8 s, filled up by 1.6 s; back to the skeleton 7.3–8.1 s.
    icon: &[(0.8, 1., IN_OUT), (1.6, 0., IN_OUT), (7.3, 0., IN_OUT), (8.1, 1., IN_OUT)],
};

pub const PULSE: Timeline = Timeline {
    length: 5.,
    scale: ONE,
    spikes: ONE,
    yaw: ZERO,
    pitch: ZERO,
    roll: ZERO,
    spin: ZERO,
    // The skeleton fills (0.6–1.3 s) while it inflates (0.9–1.6 s); it lingers
    // inflated to 3.4 s, then deflates (3.4–4.1 s) while the skeleton returns
    // (3.7–4.4 s), resting as the skeleton across the loop's seam.
    flat: &[(0.9, 1., IN_OUT), (1.6, 0., IN_OUT), (3.4, 0., IN_OUT), (4.1, 1., IN_OUT)],
    icon: &[(0.6, 1., IN_OUT), (1.3, 0., IN_OUT), (3.7, 0., IN_OUT), (4.4, 1., IN_OUT)],
};

/// The light in 3D: from the upper left, in front. It turns to the viewer as the
/// shape flattens, where the two head-on tilts give exactly the logo's tones.
const LIGHT_3D: [f64; 3] = [-0.45, 0.5, 0.74];

pub struct Polygon {
    pub points: Vec<(f64, f64)>,
    pub color: u32,
}

pub type V3 = [f64; 3];

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A turn of `angle` degrees about `axis` (Rodrigues), as rows.
fn about(axis: V3, angle: f64) -> [V3; 3] {
    let [x, y, z] = normalize(axis);
    let (s, c) = angle.to_radians().sin_cos();
    let t = 1. - c;
    [
        [t * x * x + c, t * x * y - s * z, t * x * z + s * y],
        [t * x * y + s * z, t * y * y + c, t * y * z - s * x],
        [t * x * z - s * y, t * y * z + s * x, t * z * z + c],
    ]
}

fn multiply(a: [V3; 3], b: [V3; 3]) -> [V3; 3] {
    let mut m = [[0.; 3]; 3];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

/// Rz(roll) · Rx(pitch) · Ry(yaw), as rows.
fn rotation(yaw: f64, pitch: f64, roll: f64) -> [V3; 3] {
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sp, cp) = pitch.to_radians().sin_cos();
    let (sr, cr) = roll.to_radians().sin_cos();
    let ry = [[cy, 0., sy], [0., 1., 0.], [-sy, 0., cy]];
    let rx = [[1., 0., 0.], [0., cp, -sp], [0., sp, cp]];
    let rz = [[cr, -sr, 0.], [sr, cr, 0.], [0., 0., 1.]];
    multiply(rz, multiply(rx, ry))
}

/// Linear in the tilt through the logo's two tones, so a face tilted like a
/// head-on light (dark) face gets exactly LIGHT (DARK); steeper or flatter
/// faces carry on past them, clamped to valid colour.
fn shade(lit: f64) -> u32 {
    let t = ((lit - TILT_DARK) / (TILT_LIGHT - TILT_DARK)).clamp(-1.6, 1.5);
    let channel = |shift: u32| {
        let (a, b) = (f64::from((DARK >> shift) & 255), f64::from((LIGHT >> shift) & 255));
        (lerp(a, b, t).round().clamp(0., 255.) as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// 0 before `from`, 1 after `to`, smooth between.
fn ramp(x: f64, from: f64, to: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

fn mix(a: u32, b: u32, t: f64) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = (f64::from((a >> shift) & 255), f64::from((b >> shift) & 255));
        (lerp(a, b, t).round() as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

/// Moves each edge of a convex polygon `by` inwards, whichever way it winds.
fn inset(points: &[(f64, f64)], by: f64) -> Option<Vec<(f64, f64)>> {
    let n = points.len();
    let area: f64 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum();
    let side = area.signum();
    // Each edge as a point and direction, shifted along its inward normal.
    let edges: Vec<_> = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx.hypot(dy);
            let (nx, ny) = (-dy / len * side, dx / len * side);
            ((a.0 + nx * by, a.1 + ny * by), (dx, dy))
        })
        .collect();
    (0..n)
        .map(|i| {
            let ((p, d), (q, e)) = (edges[(i + n - 1) % n], edges[i]);
            let denominator = d.0 * e.1 - d.1 * e.0;
            if denominator.abs() < 1e-9 {
                return None;
            }
            let s = ((q.0 - p.0) * e.1 - (q.1 - p.1) * e.0) / denominator;
            Some((p.0 + d.0 * s, p.1 + d.1 * s))
        })
        .collect()
}

/// The shape at one moment: everything the timeline animates.
pub struct Pose {
    pub scale: f64,
    pub spikes: f64,
    pub flat: f64,
    pub icon: f64,
    pub turn: [V3; 3],
}

pub fn pose(timeline: &Timeline, seconds: f64) -> Pose {
    let t = seconds.rem_euclid(timeline.length);
    Pose {
        scale: at(timeline.scale, t),
        spikes: at(timeline.spikes, t),
        flat: at(timeline.flat, t),
        icon: at(timeline.icon, t),
        turn: multiply(
            rotation(at(timeline.yaw, t), at(timeline.pitch, t), at(timeline.roll, t)),
            about(SPIN_AXIS, at(timeline.spin, t)),
        ),
    }
}

/// Vertices in view space (x right, y up, z towards the viewer): each along its
/// own direction, between the inner sphere and its true distance.
pub fn vertices(pose: &Pose) -> Vec<V3> {
    VERTICES
        .iter()
        .zip(KIND)
        .map(|(&v, kind)| {
            let r = lerp(RADII[0], RADII[kind as usize], pose.spikes) * pose.scale;
            let d = normalize(v);
            let p = [d[0] * r, d[1] * r, d[2] * r];
            [dot(pose.turn[0], p), dot(pose.turn[1], p), dot(pose.turn[2], p)]
        })
        .collect()
}

pub fn scene(timeline: &Timeline, seconds: f64) -> Vec<Polygon> {
    scene_on(timeline, seconds, BACKGROUND)
}

/// The scene on a `background` (0xRRGGBB): the icon's holes, which the faces
/// whiten into, take its colour, so the logo sits on any background.
pub fn scene_on(timeline: &Timeline, seconds: f64, background: u32) -> Vec<Polygon> {
    let pose = pose(timeline, seconds);
    if pose.scale <= 0.001 {
        return Vec::new();
    }
    let (flat, icon) = (pose.flat, pose.icon);
    let light = normalize([
        lerp(LIGHT_3D[0], 0., flat),
        lerp(LIGHT_3D[1], 0., flat),
        lerp(LIGHT_3D[2], 1., flat),
    ]);
    let view = vertices(&pose);
    // Perspective fades out as the shape flattens.
    let screen: Vec<(f64, f64)> = view
        .iter()
        .map(|p| {
            let k = lerp(CAMERA / (CAMERA - p[2]), 1., flat) * STAR;
            (VIEWBOX / 2. + p[0] * k, VIEWBOX / 2. - p[1] * k)
        })
        .collect();
    // The icon's points on the stage.
    let stage = |[x, y]: [f64; 2]| {
        let k = STAR * pose.scale;
        (VIEWBOX / 2. + x * k, VIEWBOX / 2. - y * k)
    };
    let towards = |from: (f64, f64), to: (f64, f64)| (lerp(from.0, to.0, icon), lerp(from.1, to.1, icon));

    let mut faces: Vec<(f64, Polygon)> = FACES
        .iter()
        .enumerate()
        .filter_map(|(index, face)| {
            let points: Vec<_> = face.iter().map(|&i| screen[i]).collect();
            // Counter-clockwise from outside in model space (y up) is clockwise on
            // screen (y down): anything else faces away.
            let area: f64 = (0..4)
                .map(|i| {
                    let (a, b) = (points[i], points[(i + 1) % 4]);
                    a.0 * b.1 - b.0 * a.1
                })
                .sum();
            // Edge-on faces too: rounding can leave them a sliver of either sign.
            if area > -EDGE_ON {
                return None;
            }
            let normal = normalize(cross(sub(view[face[1]], view[face[0]]), sub(view[face[2]], view[face[0]])));
            // Painted spike by spike: each face holds one tip, the three faces
            // around a tip form a convex cap (its front faces never overlap), and
            // the caps sit in cones from the centre, which a line of sight
            // crosses in order of their angle to it: the tip's depth.
            let tip = face.iter().copied().find(|&i| KIND[i] == 2)?;
            let depth = view[tip][2];
            let gap = GAP / 2. * flat;
            let mut points = if gap > 0. { inset(&points, gap)? } else { points };
            let mut color = shade(dot(normal, light));
            if icon > 0. {
                // Head-on by now: each of the 20 faces left has a hole in the icon,
                // its corners in the face's order.
                let (_, hole) = HOLES.iter().find(|(face, _)| *face == index)?;
                for (point, &corner) in points.iter_mut().zip(hole) {
                    *point = towards(*point, stage(corner));
                }
                // Whitening after the silhouette has reddened, so the bands read
                // as red lines thickening between the faces, never all pink.
                color = mix(color, background, ramp(icon, 0.2, 0.9));
            }
            Some((depth, Polygon { points, color }))
        })
        .collect();
    // Faces of one cap share a key and never overlap, so their order is free.
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Behind the faces, the icon's silhouette: from the flat star's outline to
    // the icon's, reddening as it shows through the widening gaps.
    let silhouette = (icon > 0.).then(|| Polygon {
        points: OUTLINE.iter().map(|&(vertex, point)| towards(screen[vertex], stage(point))).collect(),
        color: mix(background, LIGHT, ramp(icon, 0., 0.25)),
    });
    silhouette.into_iter().chain(faces.into_iter().map(|(_, polygon)| polygon)).collect()
}
