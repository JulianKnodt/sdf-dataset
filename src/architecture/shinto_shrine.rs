use glam::{Quat, Vec2, Vec3};

// ------------------------------------------------------------
// SDF primitives
// Negative = inside, zero = surface, positive = outside
// ------------------------------------------------------------

fn sd_sphere(p: Vec3, r: f32) -> f32 {
    p.length() - r
}

fn sd_box(p: Vec3, b: Vec3) -> f32 {
    let q = p.abs() - b;
    q.max(Vec3::ZERO).length() + q.x.max(q.y.max(q.z)).min(0.0)
}

fn sd_round_box(p: Vec3, b: Vec3, r: f32) -> f32 {
    sd_box(p, b) - r
}

fn sd_plane(p: Vec3, height: f32) -> f32 {
    p.y - height
}

fn sd_cylinder(p: Vec3, radius: f32, half_height: f32) -> f32 {
    let d = Vec2::new(
        Vec2::new(p.x, p.z).length() - radius,
        p.y.abs() - half_height,
    );

    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0)
}

fn sd_capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);

    (pa - ba * h).length() - r
}

fn sd_oriented_box(p: Vec3, center: Vec3, half_size: Vec3, rotation: Quat) -> f32 {
    let local = rotation.inverse() * (p - center);
    sd_box(local, half_size)
}

// ------------------------------------------------------------
// CSG operations
// ------------------------------------------------------------

fn op_subtract(a: f32, b: f32) -> f32 {
    a.max(-b)
}

// ------------------------------------------------------------
// Japanese Shinto shrine
// ------------------------------------------------------------

pub fn shinto_shrine(p: Vec3) -> f32 {
    let mut scene: f32 = 10000.0;

    // --------------------------------------------------------
    // Ground and stone foundation
    // --------------------------------------------------------

    scene = scene.min(sd_plane(p, 0.0));

    // Main stone foundation
    scene = scene.min(sd_round_box(
        p - Vec3::new(0.0, 0.35, 0.0),
        Vec3::new(2.5, 0.25, 2.0),
        0.08,
    ));

    // Raised platform
    scene = scene.min(sd_box(
        p - Vec3::new(0.0, 0.65, 0.0),
        Vec3::new(2.25, 0.12, 1.75),
    ));

    // Entrance stairs
    for i in 0..4 {
        let z = 2.0 + i as f32 * 0.28;
        let y = 0.12 + i as f32 * 0.11;

        scene = scene.min(sd_box(p - Vec3::new(0.0, y, z), Vec3::new(1.1, y, 0.16)));
    }

    // --------------------------------------------------------
    // Main shrine hall
    // --------------------------------------------------------

    let walls = sd_box(p - Vec3::new(0.0, 1.45, 0.0), Vec3::new(1.85, 0.72, 1.35));

    let doorway = sd_box(p - Vec3::new(0.0, 1.25, -1.35), Vec3::new(0.72, 0.65, 0.25));

    scene = scene.min(op_subtract(walls, doorway));

    // Front entrance doors
    scene = scene.min(sd_box(
        p - Vec3::new(-0.34, 1.25, -1.19),
        Vec3::new(0.32, 0.55, 0.055),
    ));

    scene = scene.min(sd_box(
        p - Vec3::new(0.34, 1.25, -1.19),
        Vec3::new(0.32, 0.55, 0.055),
    ));

    // --------------------------------------------------------
    // Wooden pillars
    // --------------------------------------------------------

    let pillar_x = [-1.8, 1.8];
    let pillar_z = [-1.3, 1.3];

    for &x in &pillar_x {
        for &z in &pillar_z {
            scene = scene.min(sd_cylinder(p - Vec3::new(x, 1.45, z), 0.12, 0.85));
        }
    }

    // Front veranda support beam
    scene = scene.min(sd_box(
        p - Vec3::new(0.0, 2.18, -1.35),
        Vec3::new(2.0, 0.12, 0.13),
    ));

    // Side support beams
    for &x in &pillar_x {
        scene = scene.min(sd_box(
            p - Vec3::new(x, 2.18, 0.0),
            Vec3::new(0.12, 0.12, 1.5),
        ));
    }

    // --------------------------------------------------------
    // Traditional gabled roof
    // --------------------------------------------------------

    let roof_center_y = 2.65;
    let roof_half_width = 1.25;
    let roof_angle = 0.48;

    let left_rotation = Quat::from_rotation_x(-roof_angle);
    let right_rotation = Quat::from_rotation_x(roof_angle);

    // Left roof panel
    scene = scene.min(sd_oriented_box(
        p,
        Vec3::new(0.0, roof_center_y, -roof_half_width * 0.48),
        Vec3::new(2.35, 0.12, 1.35),
        left_rotation,
    ));

    // Right roof panel
    scene = scene.min(sd_oriented_box(
        p,
        Vec3::new(0.0, roof_center_y, roof_half_width * 0.48),
        Vec3::new(2.35, 0.12, 1.35),
        right_rotation,
    ));

    // Roof ridge beam
    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 3.0, 0.0), 0.14, 2.5));

    // Decorative ridge caps
    for x in [-2.15, -1.5, -0.75, 0.0, 0.75, 1.5, 2.15] {
        scene = scene.min(sd_sphere(p - Vec3::new(x, 3.0, 0.0), 0.09));
    }

    // Extended roof eaves
    for &x in &[-2.3, 2.3] {
        scene = scene.min(sd_capsule(
            p,
            Vec3::new(x, 2.55, -1.6),
            Vec3::new(x, 2.85, -0.1),
            0.07,
        ));

        scene = scene.min(sd_capsule(
            p,
            Vec3::new(x, 2.85, 0.1),
            Vec3::new(x, 2.55, 1.6),
            0.07,
        ));
    }

    // --------------------------------------------------------
    // Torii gate
    // --------------------------------------------------------

    let torii_z = -3.3;

    // Vertical pillars
    for &x in &[-1.45, 1.45] {
        scene = scene.min(sd_cylinder(p - Vec3::new(x, 1.55, torii_z), 0.16, 1.55));

        // Stone footings
        scene = scene.min(sd_box(
            p - Vec3::new(x, 0.15, torii_z),
            Vec3::new(0.27, 0.15, 0.27),
        ));
    }

    // Main horizontal lintel
    scene = scene.min(sd_round_box(
        p - Vec3::new(0.0, 3.05, torii_z),
        Vec3::new(2.1, 0.14, 0.22),
        0.08,
    ));

    // Lower crossbeam
    scene = scene.min(sd_box(
        p - Vec3::new(0.0, 2.35, torii_z),
        Vec3::new(1.5, 0.09, 0.12),
    ));

    // Torii decorative cap
    scene = scene.min(sd_round_box(
        p - Vec3::new(0.0, 3.25, torii_z),
        Vec3::new(0.55, 0.08, 0.25),
        0.04,
    ));

    // --------------------------------------------------------
    // Sacred shimenawa rope
    // --------------------------------------------------------

    scene = scene.min(sd_capsule(
        p,
        Vec3::new(-1.1, 2.55, -1.55),
        Vec3::new(1.1, 2.55, -1.55),
        0.055,
    ));

    // Hanging paper streamers
    for &x in &[-0.8, 0.0, 0.8] {
        scene = scene.min(sd_box(
            p - Vec3::new(x, 2.35, -1.55),
            Vec3::new(0.07, 0.16, 0.035),
        ));
    }

    scene
}
