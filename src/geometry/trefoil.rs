use glam::{Mat3, Vec2, Vec3};

const PI: f32 = std::f32::consts::PI;

/// Signed distance to a 2D axis-aligned box.
fn pr_box_2d(p: Vec2, b: Vec2) -> f32 {
    let d = p.abs() - b;

    d.x.max(d.y).min(0.0) + d.max(Vec2::ZERO).length()
}

/// 2D rotation matching the original C++ Rot2D implementation.
fn rot_2d(q: Vec2, a: f32) -> Vec2 {
    q * a.cos() + Vec2::new(q.y, q.x) * a.sin() * Vec2::new(-1.0, 1.0)
}

fn obj_df(p: Vec3, r: f32) -> f32 {
    const DST_FAR: f32 = 100.0;

    let q = p;

    let a = q.z.atan2(q.x);

    let mut qxz = Vec2::new(Vec2::new(q.x, q.z).length() - r, q.y);

    qxz = rot_2d(qxz, 1.5 * a);

    qxz = rot_2d(qxz, -PI * (qxz.y.atan2(qxz.x) / PI + 0.5).floor());

    qxz.x -= 1.0;

    let d = pr_box_2d(qxz, Vec2::splat(0.2)) - 0.05;

    0.4 * DST_FAR.min(d)
}

pub fn trefoil(p_in: Vec3) -> f32 {
    let rotation = Mat3::from_rotation_x(PI / 2.0);

    let p = rotation * p_in;

    const SCALE: f32 = 0.18;

    obj_df(p * (1.0 / SCALE), 3.5) * SCALE
}
