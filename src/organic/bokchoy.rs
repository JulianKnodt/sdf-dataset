use glam::{Quat, Vec2, Vec3};

// ------------------------------------------------------------
// SDF primitives
// Negative = inside, zero = surface, positive = outside
// ------------------------------------------------------------

fn sd_ellipsoid(p: Vec3, r: Vec3) -> f32 {
    let k0 = (p / r).length();
    let k1 = (p / (r * r)).length();

    if k1 > 1e-6 {
        k0 * (k0 - 1.0) / k1
    } else {
        -r.min_element()
    }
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

fn sd_torus(p: Vec3, major_radius: f32, minor_radius: f32) -> f32 {
    let q = Vec2::new(Vec2::new(p.x, p.z).length() - major_radius, p.y);

    q.length() - minor_radius
}

fn op_smooth_union(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);

    b + (a - b) * h - k * h * (1.0 - h)
}

// ------------------------------------------------------------
// Geometry helpers
// ------------------------------------------------------------

// Curved leaf blade assembled from overlapping ellipsoids.
// The blade extends along the local X axis.
fn sd_leaf_blade(
    p: Vec3,
    center: Vec3,
    rotation: Quat,
    length: f32,
    width: f32,
    thickness: f32,
    curvature: f32,
) -> f32 {
    let local = rotation.inverse() * (p - center);

    let mut d = 10000.0;

    // Multiple overlapping ellipsoids create a tapered,
    // gently curved leaf profile.
    for i in 0..9 {
        let t = i as f32 / 8.0;

        let x = (t - 0.5) * length;

        let y = curvature * (t - 0.5).powi(2);

        // Broadest near the middle, narrower at the tip.
        let taper = (1.0 - 0.65 * t.powf(1.8)).max(0.12);

        let w = width * taper;

        let segment = sd_ellipsoid(
            local - Vec3::new(x, y, 0.0),
            Vec3::new(length * 0.105, w, thickness),
        );

        d = op_smooth_union(d, segment, 0.055);
    }

    d
}

// Leaf center vein following a curved path.
fn sd_leaf_vein(
    p: Vec3,
    center: Vec3,
    rotation: Quat,
    length: f32,
    height: f32,
    radius: f32,
) -> f32 {
    let local = rotation.inverse() * (p - center);

    let mut d: f32 = 10000.0;

    for i in 0..12 {
        let t0 = i as f32 / 12.0;
        let t1 = (i + 1) as f32 / 12.0;

        let x0 = (t0 - 0.5) * length;
        let x1 = (t1 - 0.5) * length;

        let y0 = height * (t0 - 0.5).powi(2);
        let y1 = height * (t1 - 0.5).powi(2);

        let r = radius * (1.0 - 0.65 * t0);

        d = d.min(sd_capsule(
            local,
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x1, y1, 0.0),
            r,
        ));
    }

    d
}

// ------------------------------------------------------------
// Individual bok choy leaf
// ------------------------------------------------------------

fn bok_choy_leaf(
    p: Vec3,
    center: Vec3,
    angle: f32,
    length: f32,
    width: f32,
    thickness: f32,
    curvature: f32,
) -> f32 {
    // Rotate the leaf around the vertical axis.
    let rotation = Quat::from_rotation_y(angle);

    let mut leaf = 10000.0;

    // Main organic leaf blade.
    leaf = op_smooth_union(
        leaf,
        sd_leaf_blade(p, center, rotation, length, width, thickness, curvature),
        0.10,
    );

    // Raised central vein.
    leaf = op_smooth_union(
        leaf,
        sd_leaf_vein(
            p,
            center,
            rotation,
            length * 0.94,
            curvature,
            thickness * 0.65,
        ),
        0.035,
    );

    // Secondary branching veins.
    for i in 0..7 {
        let t = 0.15 + i as f32 * 0.105;

        let x = (t - 0.5) * length;

        let y = curvature * (t - 0.5).powi(2);

        let taper = 1.0 - 0.65 * t;

        let w = width * taper;

        for side in [-1.0, 1.0] {
            let a = Vec3::new(x, y, 0.0);

            let b = Vec3::new(x + length * 0.12, y + w * 0.65 * side, 0.0);

            let vein = sd_capsule(rotation.inverse() * (p - center), a, b, thickness * 0.25);

            leaf = op_smooth_union(leaf, vein, 0.025);
        }
    }

    leaf
}

// ------------------------------------------------------------
// Curved bok choy stalk
// ------------------------------------------------------------

fn bok_choy_stalk(p: Vec3, center: Vec3, angle: f32, height: f32, radius: f32) -> f32 {
    let direction = Vec3::new(angle.cos(), 0.0, angle.sin());

    let mut d = 10000.0;

    // Curved stalk assembled from capsule segments.
    for i in 0..8 {
        let t0 = i as f32 / 8.0;
        let t1 = (i + 1) as f32 / 8.0;

        let bend0 = 0.10 * t0 * t0;
        let bend1 = 0.10 * t1 * t1;

        let a = center + Vec3::Y * (height * t0) + direction * bend0;

        let b = center + Vec3::Y * (height * t1) + direction * bend1;

        let r = radius * (1.0 - 0.12 * t0);

        d = op_smooth_union(d, sd_capsule(p, a, b, r), 0.035);
    }

    d
}

pub fn bokchoy(p: Vec3) -> f32 {
    let mut scene: f32 = 10000.0;

    // --------------------------------------------------------
    // Decorative pedestal
    // --------------------------------------------------------

    // Bottom circular base.
    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 0.12, 0.0), 1.15, 0.12));

    // Rounded pedestal rim.
    scene = scene.min(sd_torus(p - Vec3::new(0.0, 0.22, 0.0), 0.92, 0.10));

    // Upper pedestal.
    scene = scene.min(sd_cylinder(p - Vec3::new(0.0, 0.32, 0.0), 0.90, 0.16));

    // Decorative upper rim.
    scene = scene.min(sd_torus(p - Vec3::new(0.0, 0.46, 0.0), 0.85, 0.055));

    // Central connection between pedestal and vegetable.
    scene = op_smooth_union(
        scene,
        sd_ellipsoid(p - Vec3::new(0.0, 0.68, 0.0), Vec3::new(0.65, 0.30, 0.65)),
        0.12,
    );

    // --------------------------------------------------------
    // Dense central bok choy core
    // --------------------------------------------------------

    scene = op_smooth_union(
        scene,
        sd_ellipsoid(p - Vec3::new(0.0, 1.05, 0.0), Vec3::new(0.52, 0.70, 0.52)),
        0.16,
    );

    // Upper central growth.
    scene = op_smooth_union(
        scene,
        sd_ellipsoid(p - Vec3::new(0.0, 1.65, 0.0), Vec3::new(0.40, 0.65, 0.40)),
        0.12,
    );

    // --------------------------------------------------------
    // Thick white inner stalks
    // --------------------------------------------------------

    // Multiple stalks arranged around the center.
    for i in 0..9 {
        let angle = i as f32 * std::f32::consts::TAU / 9.0;

        let radius = 0.25;

        let center = Vec3::new(angle.cos() * radius, 0.68, angle.sin() * radius);

        scene = op_smooth_union(scene, bok_choy_stalk(p, center, angle, 1.35, 0.16), 0.12);
    }

    // Central thick stalk.
    scene = op_smooth_union(
        scene,
        sd_capsule(
            p,
            Vec3::new(0.0, 0.65, 0.0),
            Vec3::new(0.0, 2.15, 0.0),
            0.22,
        ),
        0.12,
    );

    // --------------------------------------------------------
    // Inner leaves
    // --------------------------------------------------------

    for i in 0..7 {
        let angle = i as f32 * std::f32::consts::TAU / 7.0;

        let center = Vec3::new(angle.cos() * 0.20, 1.85, angle.sin() * 0.20);

        let leaf = bok_choy_leaf(p, center, angle, 1.55, 0.40, 0.095, 0.35);

        scene = op_smooth_union(scene, leaf, 0.12);
    }

    // --------------------------------------------------------
    // Middle layer of leaves
    // --------------------------------------------------------

    for i in 0..9 {
        let angle = i as f32 * std::f32::consts::TAU / 9.0 + 0.22;

        let center = Vec3::new(angle.cos() * 0.28, 1.65, angle.sin() * 0.28);

        let leaf = bok_choy_leaf(p, center, angle, 2.15, 0.55, 0.11, 0.55);

        scene = op_smooth_union(scene, leaf, 0.13);
    }

    // --------------------------------------------------------
    // Outer broad leaves
    // --------------------------------------------------------

    for i in 0..11 {
        let angle = i as f32 * std::f32::consts::TAU / 11.0;

        let center = Vec3::new(angle.cos() * 0.35, 1.45, angle.sin() * 0.35);

        let leaf = bok_choy_leaf(p, center, angle, 2.75, 0.68, 0.13, 0.75);

        scene = op_smooth_union(scene, leaf, 0.14);
    }

    // --------------------------------------------------------
    // Outer drooping leaves
    // --------------------------------------------------------

    for i in 0..8 {
        let angle = i as f32 * std::f32::consts::TAU / 8.0 + 0.35;

        let direction = Vec3::new(angle.cos(), 0.0, angle.sin());

        let center = Vec3::new(direction.x * 0.40, 1.15, direction.z * 0.40);

        let rotation = Quat::from_rotation_y(angle) * Quat::from_rotation_z(-0.28);

        let leaf = sd_leaf_blade(p, center, rotation, 2.45, 0.58, 0.12, 0.85);

        scene = op_smooth_union(scene, leaf, 0.12);
    }

    // --------------------------------------------------------
    // Additional sculpted central leaf ribs
    // --------------------------------------------------------

    for i in 0..9 {
        let angle = i as f32 * std::f32::consts::TAU / 9.0;

        let direction = Vec3::new(angle.cos(), 0.0, angle.sin());

        let a = Vec3::new(direction.x * 0.15, 0.95, direction.z * 0.15);

        let b = Vec3::new(direction.x * 0.48, 1.85, direction.z * 0.48);

        scene = op_smooth_union(scene, sd_capsule(p, a, b, 0.065), 0.07);
    }

    // --------------------------------------------------------
    // Small curled upper leaves
    // --------------------------------------------------------

    for i in 0..5 {
        let angle = i as f32 * std::f32::consts::TAU / 5.0;

        let center = Vec3::new(angle.cos() * 0.12, 2.35, angle.sin() * 0.12);

        let rotation = Quat::from_rotation_y(angle) * Quat::from_rotation_z(0.55);

        let leaf = sd_leaf_blade(p, center, rotation, 1.15, 0.28, 0.085, 0.30);

        scene = op_smooth_union(scene, leaf, 0.10);
    }

    // --------------------------------------------------------
    // Return the complete sculpture SDF
    // --------------------------------------------------------

    scene
}
