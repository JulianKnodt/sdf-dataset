// Ported from TieFighter.glsl / TieFighter.hpp
//
// Original copyright:
// 2015 Nimitz (@nimitz)
// License: CC BY-NC-SA 3.0

use glam::{Vec2, Vec3};

#[inline]
fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
fn tri(x: f32) -> f32 {
    (fract(x) - 0.5).abs()
}

#[inline]
fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn fold_hex(mut p: Vec2) -> Vec2 {
    p = p.abs();

    const PL1: Vec2 = Vec2::new(-0.5, 0.8657);
    const PL2: Vec2 = Vec2::new(-0.8657, 0.5);

    p -= PL1 * 2.0 * 0.0_f32.min(p.dot(PL1));
    p -= PL2 * 2.0 * 0.0_f32.min(p.dot(PL2));

    p
}

#[inline]
fn fold_oct(mut p: Vec2) -> Vec2 {
    p = p.abs();

    const PL1: Vec2 = Vec2::new(-0.7071, 0.7071);
    const PL2: Vec2 = Vec2::new(-0.9237, 0.3827);

    p -= PL1 * 2.0 * 0.0_f32.min(p.dot(PL1));
    p -= PL2 * 2.0 * 0.0_f32.min(p.dot(PL2));

    p
}

#[inline]
fn sbox(p: Vec3, b: Vec3) -> f32 {
    let d = p.abs() - b;

    0.0_f32.max(d.x.max(d.y.max(d.z))).min(0.0) + d.max(Vec3::ZERO).length()
}

#[inline]
fn cyl(p: Vec3, h: Vec2) -> f32 {
    let d = Vec2::new(Vec2::new(p.x, p.z).length(), p.y).abs() - h;

    0.0_f32.max(d.x.max(d.y)).min(0.0) + d.max(Vec2::ZERO).length()
}

#[inline]
fn torus(p: Vec3, t: Vec2) -> f32 {
    Vec2::new(Vec2::new(p.x, p.z).length() - t.x, p.y).length() - t.y
}

#[inline]
fn smoothfloor(x: f32, k: f32) -> f32 {
    let xk = x + k * 0.5;

    (xk - 1.0).floor() + smoothstep(0.0, k, fract(xk))
}

#[inline]
fn hexprism(p: Vec3, h: Vec2) -> f32 {
    let q = p.abs();

    (q.z - h.y).max((q.y * 0.866025 + q.x * 0.5).max(q.x) - h.x)
}

pub fn tie_fighter(p_in: Vec3) -> f32 {
    let bp = p_in;

    let mut mn = bp.length() - 0.7;

    // Cockpit

    let mut p = p_in;
    p.z -= 0.8;

    let mut q = p;

    // pi/8 rotation
    let c = 0.9239;
    let s = 0.3827;

    let qxy = Vec2::new(c * q.x + s * q.y, -s * q.x + c * q.y);

    q.x = qxy.x;
    q.y = qxy.y;

    q.x = q.x.abs();
    q.y = q.y.abs();

    let qxy_oct = fold_oct(Vec2::new(q.x, q.y));

    q.x = qxy_oct.x;
    q.y = qxy_oct.y;

    p.z += Vec2::new(p.x, p.y).length() * 0.46;

    let pxy_oct = fold_oct(Vec2::new(p.x, p.y));

    p.x = pxy_oct.x;
    p.y = pxy_oct.y;

    let g = sbox(p - Vec3::new(0.32, 0.2, 0.0), Vec3::new(0.3, 0.3, 0.04));

    let _mg = mn.min(g);

    mn = mn.max(-g);

    let g2 = sbox(q, Vec3::new(0.45, 0.15, 0.17));

    mn = mn.max(-g2);

    mn = mn.min(torus(
        Vec3::new(bp.y, bp.z, bp.x) + Vec3::new(0.0, -0.545, 0.0),
        Vec2::new(0.4, 0.035),
    ));

    mn = mn.max(-torus(
        bp + Vec3::new(0.0, -0.585, 0.0),
        Vec2::new(0.41, 0.03),
    ));

    // Engine

    mn = mn.max(-(bp.z + 0.6));

    let mut pl = Vec3::new(bp.x, bp.z, bp.y);

    pl = Vec3::new(
        Vec2::new(pl.x, pl.z).length() - 0.33,
        pl.y,
        pl.z.atan2(pl.x),
    );

    pl.y += 0.55;

    mn = mn.min(sbox(pl, Vec3::new(0.29 + bp.z * 0.35, 0.25, 4.0)));

    pl.z = fract(pl.z * 1.7) - 0.5;

    mn = mn.min(sbox(
        pl + Vec3::new(0.03, 0.09, 0.0),
        Vec3::new(0.05, 0.1, 0.2),
    ));

    p = bp;

    p.x = p.x.abs() - 1.1;

    mn = mn.min(cyl(
        Vec3::new(p.x, p.z, p.y) - Vec3::new(-0.87, 0.43, -0.48),
        Vec2::new(0.038, 0.1),
    ));

    const WD: f32 = 0.61;
    const WG: f32 = 1.25;

    mn = mn.min(cyl(
        Vec3::new(p.y, p.x, p.z),
        Vec2::new(
            0.22 + smoothfloor((p.x.abs() - 0.15) * 4.0, 0.1) * 0.04,
            0.6,
        ),
    ));

    let mut pp = p;
    pp.y *= 0.95;

    let mut r = p;

    p.y *= 0.65;
    p.z = p.z.abs();
    p.z -= 0.16;

    q = p;

    r.y = r.y.abs() - 0.5;

    mn = mn.min(sbox(
        r - Vec3::new(-0.3, -0.37, 0.0),
        Vec3::new(
            0.35,
            0.12 - smoothfloor(r.x * 2.0 - 0.4, 0.1) * 0.1 * (-r.x * 1.7),
            0.015 - r.x * 0.15,
        ),
    ));

    mn = mn.min(sbox(
        r - Vec3::new(0.0, -0.5, 0.0),
        Vec3::new(0.6, 0.038, 0.18 + r.x * 0.5),
    ));

    let pzy = fold_hex(Vec2::new(p.z, p.y)) - Vec2::splat(0.5);

    p.z = pzy.x;
    p.y = pzy.y;

    let ppzy = fold_hex(Vec2::new(pp.z, pp.y)) - Vec2::splat(0.5);

    pp.z = ppzy.x;
    pp.y = ppzy.y;

    mn = mn.min(sbox(p - Vec3::new(WD, WG, 0.0), Vec3::new(0.05, 0.01, 0.6)));

    let qyz = fold_hex(Vec2::new(q.y, q.z)) - Vec2::splat(0.5);

    q.y = qyz.x;
    q.z = qyz.y;

    mn = mn.min(sbox(
        q - Vec3::new(WD, -0.495 - (q.x - WD).abs() * 0.07, 0.0),
        Vec3::new(0.16 - q.z * 0.07, 0.015 - q.z * 0.005, WG + 0.27),
    ));

    mn = mn.min(sbox(
        q - Vec3::new(WD, -0.5, 0.0),
        Vec3::new(0.12 - q.z * 0.05, 0.04, WG + 0.26),
    ));

    mn = mn.min(sbox(
        pp - Vec3::new(WD, -0.35, 0.0),
        Vec3::new(0.12, 0.35, 0.5),
    ));

    mn = mn.min(sbox(
        pp - Vec3::new(WD, -0.35, 0.0),
        Vec3::new(
            0.15 + tri(pp.y * pp.z * 30.0 * tri(pp.y * 2.5)) * 0.06,
            0.25,
            0.485,
        ),
    ));

    let wgn = sbox(p - Vec3::new(WD, 0.0, 0.0), Vec3::new(0.04, WG, 1.0));

    mn = mn.min(wgn);

    // Engine port

    let ep = hexprism(bp + Vec3::new(0.0, 0.0, 0.6), Vec2::new(0.15, 0.02));

    mn = mn.min(ep);

    mn
}
