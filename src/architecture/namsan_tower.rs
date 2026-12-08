use glam::{Vec2, Vec3};

// ------------------------------------------------------------
// SDF primitives
// ------------------------------------------------------------

fn sd_sphere(p: Vec3, r: f32) -> f32 {
    p.length() - r
}

fn sd_cylinder(p: Vec3, radius: f32, half_height: f32) -> f32 {
    let d = Vec2::new(
        Vec2::new(p.x, p.z).length() - radius,
        p.y.abs() - half_height,
    );

    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0)
}

fn sd_capped_cone(p: Vec3, h: f32, r1: f32, r2: f32) -> f32 {
    let q = Vec2::new(Vec2::new(p.x, p.z).length(), p.y);

    let k1 = Vec2::new(r2, h);
    let k2 = Vec2::new(r2 - r1, 2.0 * h);

    let ca = Vec2::new(
        q.x - q.x.min(if q.y < 0.0 { r1 } else { r2 }),
        q.y.abs() - h,
    );

    let cb = q - k1 + k2 * ((k1 - q).dot(k2) / k2.dot(k2)).clamp(0.0, 1.0);

    let s = if cb.x < 0.0 && ca.y < 0.0 { -1.0 } else { 1.0 };

    s * ca.length_squared().min(cb.length_squared()).sqrt()
}

fn sd_torus(p: Vec3, major_radius: f32, minor_radius: f32) -> f32 {
    let q = Vec2::new(Vec2::new(p.x, p.z).length() - major_radius, p.y);

    q.length() - minor_radius
}

fn sd_capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);

    (pa - ba * h).length() - r
}

// ------------------------------------------------------------
// N Seoul Tower / Namsan Tower
// ------------------------------------------------------------

pub fn namsan_tower(p: Vec3) -> f32 {
    let mut scene: f32 = 10000.0;

    // Base and foundation

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 0.25, 0.0), 1.15, 0.25));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 0.65, 0.0), 0.85, 0.45));

    scene = scene.min(sd_capped_cone(
        p - Vec3::new(0.0, 1.35, 0.0),
        0.35,
        0.85,
        0.65,
    ));

    // Main tapered tower shaft

    scene = scene.min(sd_capped_cone(
        p - Vec3::new(0.0, 4.5, 0.0),
        3.0,
        0.65,
        0.38,
    ));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 1.85, 0.0), 0.65, 0.35));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 7.0, 0.0), 0.38, 0.8));

    // Lower observation deck

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 7.9, 0.0), 1.05, 0.38));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 7.53, 0.0), 1.15, 0.09));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 8.25, 0.0), 1.12, 0.08));

    scene = scene.min(sd_torus(p - Vec3::new(0.0, 7.9, 0.0), 1.04, 0.09));

    // Upper observation deck

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 8.85, 0.0), 1.25, 0.32));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 8.55, 0.0), 1.32, 0.08));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 9.17, 0.0), 1.32, 0.10));

    scene = scene.min(sd_torus(p - Vec3::new(0.0, 8.85, 0.0), 1.23, 0.08));

    // Upper tower transition

    scene = scene.min(sd_capped_cone(
        p - Vec3::new(0.0, 9.55, 0.0),
        0.38,
        0.48,
        0.30,
    ));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 10.0, 0.0), 0.30, 0.25));

    // Antenna mast

    scene = scene.min(sd_capped_cone(
        p - Vec3::new(0.0, 11.45, 0.0),
        1.2,
        0.16,
        0.045,
    ));

    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 10.35, 0.0), 0.18, 0.15));

    scene = scene.min(sd_sphere(p - Vec3::new(0.0, 12.68, 0.0), 0.055));

    // Communication antenna rings

    for &y in &[10.7, 11.1, 11.55, 12.0] {
        let radius = if y < 11.0 { 0.18 } else { 0.12 };

        scene = scene.min(sd_cylinder(p - Vec3::new(0.0, y, 0.0), radius, 0.035));
    }

    // Horizontal communication rods

    for &y in &[10.85, 11.35, 11.8] {
        scene = scene.min(sd_capsule(
            p,
            Vec3::new(-0.28, y, 0.0),
            Vec3::new(0.28, y, 0.0),
            0.025,
        ));

        scene = scene.min(sd_capsule(
            p,
            Vec3::new(0.0, y, -0.28),
            Vec3::new(0.0, y, 0.28),
            0.025,
        ));
    }

    // Lower observation deck support columns

    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;

        let x = angle.cos() * 0.78;
        let z = angle.sin() * 0.78;

        scene = scene.min(sd_cylinder(p - Vec3::new(x, 7.9, z), 0.055, 0.35));
    }

    // Upper observation deck support columns

    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0;

        let x = angle.cos() * 0.55;
        let z = angle.sin() * 0.55;

        scene = scene.min(sd_cylinder(p - Vec3::new(x, 8.85, z), 0.045, 0.3));
    }

    scene
}
