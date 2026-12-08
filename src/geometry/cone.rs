use glam::{Vec2, Vec3};

/// Signed distance function for a cone.
///
/// Ported from Inigo Quilez's sdCone.
/// Original implementation: MIT License.
pub fn sd_cone(p: Vec3, c: Vec2, h: f32) -> f32 {
    let q = Vec2::new(p.x, p.z).length();

    c.dot(Vec2::new(q, p.y)).max(-h - p.y)
}

/// Cone signed distance function.
///
/// Equivalent to sdf::geometry::Cone in the original C++ code.
///
/// - `p`: Position in 3D space
pub fn cone(p: Vec3) -> f32 {
    const A: f32 = 1.11;

    let c = Vec2::new(A.sin(), A.cos());

    let translated_p = p - Vec3::new(0.0, 1.0, 0.0);

    sd_cone(translated_p, c, 2.0)
}

