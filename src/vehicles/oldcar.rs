use glam::{Vec2, Vec3};

const RUMPFW: f32 = 1.3;
const ALLW: f32 = RUMPFW * 1.3;

const WHEEL_RADIUS_F: f32 = 0.62;
const WHEEL_RADIUS_R: f32 = 0.7;

// Original: Florian Berger (@flockaroo), 2019
// License: CC BY-NC-SA 3.0
// https://github.com/GeometryCollective/sdf-dataset

// --------------------------------------------------------
// GLSL compatibility
// --------------------------------------------------------

#[inline]
fn glsl_mod(x: f32, y: f32) -> f32 {
    x - y * (x / y).floor()
}

#[inline]
fn step(edge: f32, x: f32) -> f32 {
    if x < edge { 0.0 } else { 1.0 }
}

#[inline]
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

#[inline]
fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a * (1.0 - t) + b * t
}

// --------------------------------------------------------
// Primitive SDFs
// --------------------------------------------------------

#[inline]
fn sd_round_box(p: Vec3, b: Vec3, r: f32) -> f32 {
    let q = p.abs() - (b - Vec3::splat(r));

    q.max(Vec3::ZERO).length() + q.x.max(q.y.max(q.z)).min(0.0) - r
}

#[inline]
fn sd_round_rect(p: Vec2, b: Vec2, r: f32) -> f32 {
    let q = p.abs() - (b - Vec2::splat(r));

    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r
}

#[inline]
fn sd_rounded_cylinder(p: Vec3, radius: f32, rounding: f32, height: f32) -> f32 {
    let d = Vec2::new(
        Vec2::new(p.x, p.z).length() - radius,
        p.y.abs() - height * 0.5,
    );

    d.x.max(d.y).min(0.0) + d.max(Vec2::ZERO).length() - rounding
}

#[inline]
fn dist_torus(p: Vec3, big_r: f32, small_r: f32) -> f32 {
    let n = Vec2::new(p.x, p.y).normalize();

    (p - Vec3::new(n.x, n.y, 0.0) * big_r).length() - small_r
}

// --------------------------------------------------------
// Smooth CSG
// --------------------------------------------------------

#[inline]
fn smin_exp(a: f32, b: f32, k: f32) -> f32 {
    let k = 3.0 / k;

    let res = (-k * a).exp2() + (-k * b).exp2();

    -res.log2() / k
}

// --------------------------------------------------------
// Tires
// --------------------------------------------------------

fn dist_tire(p_in: Vec3, r: f32) -> f32 {
    let mut p = p_in.abs();

    let mut d = 1000.0_f32;

    d = d.min(p.length() - r);

    let ang = p.z.atan2(p.y);
    let l = Vec2::new(p.z, p.y).length();

    p.x += ang.mul_add(100.0, 0.0).cos() * 0.005 * smoothstep(0.87 * r, r, l);

    d = d.max(dist_torus(
        Vec3::new(p.y, p.z, p.x + 0.03),
        r * 0.78,
        r * 0.28,
    ));

    d = d.max(-l + r * 0.61);

    let dx = 0.04;

    let xfr = glsl_mod(p.x, dx);
    let x = p.x - xfr + dx * 0.5;

    d = d.max(-dist_torus(
        Vec3::new(p.y, p.z, p.x - x),
        (r * r - x * x).sqrt(),
        0.01,
    ));

    d
}

// --------------------------------------------------------
// Wheel rims
// --------------------------------------------------------

fn dist_rim(p_in: Vec3, mut r: f32) -> f32 {
    r *= 0.6;

    let p0 = p_in;

    let mut p = p_in;

    p.x = p.x.abs();

    p = Vec3::new(p.z, p.x, p.y);

    let mut d = 1000.0_f32;

    d = d.min(sd_rounded_cylinder(p, r, 0.01, 0.6 * r));

    p -= Vec3::new(0.0, 0.6 * r, 0.0);

    d = -smin_exp(-d, sd_rounded_cylinder(p, 0.97 * r, 0.01, 0.6 * r), 0.015);

    d = -smin_exp(-d, sd_rounded_cylinder(p, 0.89 * r, 0.01, 0.8 * r), 0.015);

    let di = sd_rounded_cylinder(p, 0.77 * r, 0.01, 1.9 * r);

    d = -smin_exp(-d, di, 0.015);

    let mut d2 = (p0 - Vec3::new(-r * 0.6, 0.0, 0.0)).length() - r * 1.05;

    d2 = d2.max(di);

    d2 = -smin_exp(-d2, sd_rounded_cylinder(p, 0.4 * r, 0.01, 0.8 * r), 0.1);

    d2 = d2.abs() - 0.005;

    d2 = d2.max(-p0.x);

    d = d.min(d2);

    d = d.min(sd_rounded_cylinder(
        p - Vec3::new(0.0, -0.23, 0.0),
        0.1 * r,
        0.01,
        0.25,
    ));

    d = d.min(sd_rounded_cylinder(
        Vec3::new(p0.z, p0.x, p0.y) - Vec3::new(0.0, -0.06, 0.0),
        0.7 * r,
        0.02,
        0.05,
    ));

    d
}

// --------------------------------------------------------
// Surface grooves
// --------------------------------------------------------

#[inline]
fn rille2(d: f32, w: f32) -> f32 {
    w * (-d * d * 2.0 / (w * w)).exp2()
}

/*
#[inline]
fn rille(d: f32, w: f32) -> f32 {
    w * (-d.abs() * 1.44 / w).exp2()
}
*/

// --------------------------------------------------------
// Complete vehicle SDF
// --------------------------------------------------------

fn dist_car(p_in: Vec3) -> f32 {
    let mut p = p_in;

    // Rotation for slight tilt

    let co = (-0.023_f32).cos();
    let si = (-0.023_f32).sin();

    let py = p.y * co - p.z * si;
    let pz = p.y * si + p.z * co;

    p.y = py;
    p.z = pz;

    let mut d = 1000.0_f32;

    p *= 2.0;

    if p.x < 0.0 {
        p.x = -p.x;
    }

    let mut p0 = p + Vec3::new(0.0, 0.0, 0.13);

    // ----------------------------------------------------
    // Main body
    // ----------------------------------------------------

    p = p0 + Vec3::new(0.0, 0.1, 0.0);

    let drumpf = sd_round_box(
        p,
        Vec3::new(
            RUMPFW + p.y * 0.15 - p.y * p.y * 0.04 + p.z * p.y * 0.03,
            3.2 - p.z * 0.3 + p.z * p.z * 0.1
                - step(0.0, -p.y) * p.x * 0.3
                - step(0.0, p.y) * 0.4 * p.z,
            0.8 + p.y * 0.02 - p.x * p.x * 0.05 * (1.0 + 0.01 * p.y.powi(4)),
        ),
        (p.y * 0.04).max(mix(0.25 + p.y * 0.05, 0.07, -p.z * 1.5 + 0.5)),
    ) * 0.7;

    // ----------------------------------------------------
    // Cabin
    // ----------------------------------------------------

    p = p0 - Vec3::new(0.0, 0.5, 0.7);

    let dcabin = sd_round_box(
        p,
        Vec3::new(
            RUMPFW * 1.04 + p.y * 0.07 - p.y * p.y * 0.08,
            1.2 - p.z * (0.7 - 0.4 * step(0.0, p.y)),
            0.7 + p.y * 0.07 - p.x * p.x * 0.05 - p.y * p.y * 0.05,
        ),
        0.33 + 0.15 * p.y,
    ) * 0.7;

    d = d.min(dcabin);

    // ----------------------------------------------------
    // Front windshield
    // ----------------------------------------------------

    p = p0 - Vec3::new(0.0, 0.4, 0.88 + 0.10 - 0.06 * p.x * p.x);

    let sy = step(0.0, p.y);

    let mut dfrontscr = sd_round_rect(
        Vec2::new(p.x, p.z) - Vec2::new(0.0, -0.12 + sy * 0.1),
        Vec2::new(RUMPFW * 0.4 - sy * 0.2, 0.12 - step(0.0, p.y) * 0.07) * 2.0,
        0.14 - sy * 0.04,
    ) * 0.7;

    dfrontscr = dfrontscr.max(-(drumpf - 0.07));

    d = -smin_exp(-d, dfrontscr, 0.03);

    // ----------------------------------------------------
    // Side windows
    // ----------------------------------------------------

    p = p0 - Vec3::new(0.0, 0.23, 0.91);

    let sidebox = Vec3::new(
        2.0,
        0.35 - (p.z + 0.3) * (0.1 + step(0.0, p.z + 0.3) * 0.1),
        0.065 + p.y * 0.023 - 0.05 * p.y * p.y * step(0.0, p.z),
    ) * 2.0;

    let dsidescr = sd_round_rect(
        Vec2::new(p.y, p.z) - Vec2::new(0.1 * p.z, 0.015 * p.y),
        Vec2::new(sidebox.y, sidebox.z),
        0.1 + 0.07 * p.y,
    ) * 0.7;

    d = -smin_exp(-d, dsidescr, 0.05);

    d -= ((dsidescr - 0.03).abs() - 0.016) * 0.2f32.clamp(-0.02, 0.0);

    // ----------------------------------------------------
    // Floor line
    // ----------------------------------------------------

    p = p0 + Vec3::new(0.0, 0.1, 0.0);

    let dfloorline =
        p0.z + 0.7 - 0.5 * (0.5 - 0.5 * ((p0.y - p0.y * p0.y * 0.1) * step(0.0, -p0.y)).cos());

    let mut drumpf = drumpf;

    let fy = -p0.y - 1.8;

    drumpf -= ((-dfloorline * 0.5 - 1.3 * dfloorline * dfloorline).max(0.0))
        * 5.0
        * ((fy - 0.9 * fy * fy) * fy.abs()).clamp(0.0, 11.0);

    // ----------------------------------------------------
    // Side stripe
    // ----------------------------------------------------

    drumpf -= 0.6
        * rille2(p.z - 0.4 + 0.03 * p.y - 0.1 * p.x, 0.02)
        * (1.0 - smoothstep(2.4, 2.6, (p0.y + 0.3).abs()));

    d = smin_exp(d, drumpf, 0.03);

    // ----------------------------------------------------
    // Front grille
    // ----------------------------------------------------

    let z = p.z + 0.2;

    let dgrillhole = sd_round_box(
        p - Vec3::new(0.0, -3.0, -0.02),
        Vec3::new(
            0.18 * 0.9 * RUMPFW - step(0.0, -z) * z * z * 0.58 * RUMPFW,
            0.5,
            0.33,
        ) * 2.0,
        0.1,
    );

    d = -smin_exp(-d, dgrillhole, 0.04);

    let f = smoothstep(-3.0, 0.0, p.y);

    d = -smin_exp(-d, -dgrillhole + 0.1 + f * 10.0, 0.04);

    // ----------------------------------------------------
    // Grille lines
    // ----------------------------------------------------

    p = p0 - Vec3::new(0.0, -3.26 + 0.3 * p.z + 0.35 * p.x - 0.1 * p.z * p.z, 0.0);

    p.x = glsl_mod(p.x + 0.005, 0.025) - 0.0125;

    d = d.min(dgrillhole.max((Vec2::new(p.x, p.y).length() - 0.007) * 0.8));

    // ----------------------------------------------------
    // Window glass
    // ----------------------------------------------------

    d = d.max(-dcabin - 0.06);

    d = d.min(dcabin + 0.035);

    p0 -= Vec3::new(0.0, 0.0, 0.13);

    // ----------------------------------------------------
    // Wheels
    // ----------------------------------------------------

    const PF: Vec3 = Vec3::new(ALLW * 0.78 * 0.5 * 2.0, -1.43 * 2.0, -0.33 * 2.0);

    const PR: Vec3 = Vec3::new(ALLW * 0.96 * 0.5 * 2.0, 1.23 * 2.0, -0.35 * 2.0);

    let pf = p0 - PF;
    let pr = p0 - PR;

    let rear = step(0.0, p_in.y);

    p = mix3(pf, pr, rear);

    let siz = mix(WHEEL_RADIUS_F, WHEEL_RADIUS_R, rear);

    d = d.min(dist_tire(p, siz));

    d = d.min(dist_rim(p, siz));

    d * 0.5
}

// ------------------------------------------------------------
// Public API
// ------------------------------------------------------------

/// Old car signed distance function.
///
/// `p_in`: World-space position.
pub fn oldcar(p_in: Vec3) -> f32 {
    let mut p = p_in + Vec3::new(0.0, 0.05, 0.0);

    // Original GLM operation:
    // p = p * rotationMatrix(vec3(1,0,0), pi/2)
    //
    // This is row-vector multiplication.

    let c = 0.0_f32;
    let s = 1.0_f32;

    let py = p.y * c + p.z * s;
    let pz = -p.y * s + p.z * c;

    p.y = py;
    p.z = pz;

    dist_car(p)
}
