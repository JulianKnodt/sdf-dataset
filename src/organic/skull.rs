use glam::{Mat3, Vec3};

const VX: Vec3 = Vec3::new(1.0, 0.0, 0.0);
const VY: Vec3 = Vec3::new(0.0, 1.0, 0.0);
const VZ: Vec3 = Vec3::new(0.0, 0.0, 1.0);

// Original: @monsterkodi, 2020
// License: CC BY-NC-SA 3.0
// Source: GeometryCollective/sdf-dataset

#[derive(Clone, Copy, Debug)]
pub struct SkullState {
    pub pos: Vec3,
    pub dist: f32,
    pub mat: i32,
}

impl SkullState {
    pub fn new(pos: Vec3) -> Self {
        Self {
            pos,
            dist: 10.0,
            mat: -1,
        }
    }
}

// ------------------------------------------------------------
// Utility functions
// ------------------------------------------------------------

#[inline]
fn align_matrix(right: Vec3, up: Vec3) -> Mat3 {
    Mat3::from_cols(right, up, right.cross(up))
}

#[inline]
fn op_union(d1: f32, d2: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (d2 - d1) / k).clamp(0.0, 1.0);

    d2 * (1.0 - h) + d1 * h - k * h * (1.0 - h)
}

#[inline]
fn op_diff(d1: f32, d2: f32, k: f32) -> f32 {
    let h = (0.5 - 0.5 * (d2 + d1) / k).clamp(0.0, 1.0);

    d1 * (1.0 - h) - d2 * h + k * h * (1.0 - h)
}

#[inline]
fn op_union_hard(d1: f32, d2: f32) -> f32 {
    d1.min(d2)
}

#[inline]
fn op_union_smooth(d1: f32, d2: f32) -> f32 {
    op_union(d1, d2, 0.5)
}

// ------------------------------------------------------------
// Primitive SDFs
// ------------------------------------------------------------

#[inline]
fn sd_sphere(s: &SkullState, a: Vec3, r: f32) -> f32 {
    (s.pos - a).length() - r
}

#[inline]
fn sd_plane(s: &SkullState, a: Vec3, n: Vec3) -> f32 {
    n.dot(s.pos - a)
}

#[inline]
fn sd_box(s: &SkullState, a: Vec3, b: Vec3, r: f32) -> f32 {
    let q = (s.pos - a).abs() - (b - Vec3::splat(r));

    q.max(Vec3::ZERO).length() + q.x.max(q.y.max(q.z)).min(0.0) - r
}

#[inline]
fn sd_oriented_box(s: &SkullState, a: Vec3, right: Vec3, up: Vec3, dim: Vec3, r: f32) -> f32 {
    let mut ss = *s;

    ss.pos -= a;
    ss.pos = align_matrix(right, up) * ss.pos;

    sd_box(&ss, Vec3::ZERO, dim, r)
}

#[inline]
fn sd_ellipsoid(s: &SkullState, a: Vec3, r: Vec3) -> f32 {
    let p = s.pos - a;

    let k0 = (p / r).length();
    let k1 = (p / (r * r)).length();

    k0 * (k0 - 1.0) / k1
}

#[inline]
fn sd_cone(s: &SkullState, a: Vec3, r1: f32, r2: f32, h: f32) -> f32 {
    let p = s.pos - a;

    let q = glam::Vec2::new(Vec3::new(p.x, 0.0, p.z).length(), p.y);

    let b = (r1 - r2) / h;
    let c = (1.0 - b * b).sqrt();

    let k = q.dot(glam::Vec2::new(-b, c));

    if k < 0.0 {
        return q.length() - r1;
    }

    if k > c * h {
        return (q - glam::Vec2::new(0.0, h)).length() - r2;
    }

    q.dot(glam::Vec2::new(c, b)) - r1
}

#[inline]
fn sd_capsule(s: &SkullState, a: Vec3, b: Vec3, r: f32) -> f32 {
    let ab = b - a;
    let ap = s.pos - a;

    let t = (ab.dot(ap) / ab.dot(ab)).clamp(0.0, 1.0);

    let c = a + t * ab;

    (s.pos - c).length() - r
}

// ------------------------------------------------------------
// Skull geometry
// ------------------------------------------------------------

fn skull_sdf(s: &mut SkullState) {
    s.pos.x = s.pos.x.abs();

    s.pos.y -= 0.15;

    s.pos = align_matrix(VX, Vec3::new(0.0, 1.0, -0.5).normalize()) * s.pos;

    // Frontal

    let mut d = sd_ellipsoid(s, VY, Vec3::new(5.5, 5.5, 5.0));

    if d > 15.0 {
        s.dist = s.dist.min(d);
        return;
    }

    // Parietal

    d = op_union(d, sd_sphere(s, 2.0 * VY - 2.0 * VZ, 6.0), 1.0);

    // Cranial cutoff

    d = op_diff(d, sd_plane(s, -VY, VY), 1.5);

    // Jaw

    let jaw_pos = 4.1 * VZ - 2.5 * VY;

    d = op_union(d, sd_cone(s, jaw_pos, 2.5, 1.8, 3.5), 0.5);

    // Jaw hole

    d = op_diff(d, sd_cone(s, jaw_pos, 1.6, 0.6, 3.5), 0.5);

    // Nose

    d = op_diff(d, sd_cone(s, 5.8 * VZ - 0.1 * VY, 1.0, 0.5, 1.5), 0.3);

    // Jaw cutoff

    d = op_diff(d, sd_plane(s, -2.5 * VY, VY), 0.5);

    // Eye sockets

    d = op_diff(d, sd_sphere(s, 2.7 * VX + 3.0 * VY + 3.6 * VZ, 2.0), 0.5);

    // Side opening

    d = op_diff(
        d,
        sd_oriented_box(
            s,
            7.2 * VX + 3.5 * VY - 1.2 * VZ,
            Vec3::new(1.0, -0.2, 0.4).normalize(),
            VY,
            Vec3::new(2.0, 3.0, 3.0),
            1.0,
        ),
        1.0,
    );

    // Crossbones cutout

    let mut h = sd_capsule(s, -2.5 * VY - 1.5 * VZ, -2.5 * VY - 0.2 * VZ, 3.6);

    h = op_union_smooth(h, sd_capsule(s, VY - 2.0 * VZ, VY - 0.5 * VZ, 3.6));

    d = op_diff(d, h, 1.0);

    if d < s.dist {
        s.dist = d;
        s.mat = 0;
    }

    // --------------------------------------------------------
    // Teeth
    // --------------------------------------------------------

    let mut td = sd_oriented_box(
        s,
        0.47 * VX - 2.8 * VY + 6.1 * VZ,
        Vec3::new(1.0, 0.0, -0.2).normalize(),
        VY,
        Vec3::new(0.50, 0.70, 0.3),
        0.3,
    );

    if td < s.dist {
        s.dist = td;
        s.mat = 1;
    }

    td = sd_oriented_box(
        s,
        1.29 * VX - 2.8 * VY + 5.7 * VZ,
        Vec3::new(1.0, 0.0, -0.8).normalize(),
        VY,
        Vec3::new(0.47, 0.65, 0.3),
        0.3,
    );

    if td < s.dist {
        s.dist = td;
        s.mat = 1;
    }

    td = sd_oriented_box(
        s,
        1.80 * VX - 2.8 * VY + 5.0 * VZ,
        Vec3::new(0.4, 0.0, -1.0).normalize(),
        VY,
        Vec3::new(0.47, 0.65, 0.3),
        0.3,
    );

    if td < s.dist {
        s.dist = td;
        s.mat = 1;
    }

    td = sd_oriented_box(
        s,
        2.00 * VX - 2.8 * VY + 4.1 * VZ,
        Vec3::new(0.0, 0.0, -1.0).normalize(),
        VY,
        Vec3::new(0.47, 0.65, 0.3),
        0.3,
    );

    if td < s.dist {
        s.dist = td;
        s.mat = 1;
    }
}

// ------------------------------------------------------------
// Crossbones
// ------------------------------------------------------------

fn bone(s: &mut SkullState) {
    s.pos.x = s.pos.x.abs();

    let ctr = 5.0 * VZ - 1.8 * VY;

    let mut rgt = 7.0 * VX + ctr + 3.0 * VZ;

    let mut d = sd_capsule(s, ctr, rgt, 0.9);

    d = op_union_smooth(d, sd_sphere(s, rgt + VZ, 1.7));

    d = op_union_smooth(d, sd_sphere(s, rgt - VZ - VX, 1.5));

    rgt -= 6.0 * VZ;
    rgt += (rgt - ctr) * 0.3;

    d = op_union_hard(d, sd_capsule(s, ctr, rgt, 0.9));

    d = op_union_smooth(d, sd_sphere(s, rgt - VZ, 1.7));

    d = op_union_smooth(d, sd_sphere(s, rgt + VZ - VX, 1.5));

    if d < s.dist {
        s.dist = d;
        s.mat = 2;
    }
}

fn map(p: Vec3) -> SkullState {
    let mut s = SkullState::new(p);

    bone(&mut s);
    skull_sdf(&mut s);

    s
}

// ------------------------------------------------------------
// Public API
// ------------------------------------------------------------

/// Human skull signed distance function.
///
/// Returns world-space signed distance.
pub fn skull(p_in: Vec3) -> f32 {
    let p = p_in + Vec3::new(0.0, 0.0, 0.15);

    const SCALE: f32 = 0.075;

    map(p / SCALE).dist * SCALE
}
