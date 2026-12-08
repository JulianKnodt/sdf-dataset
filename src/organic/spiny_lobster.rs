use glam::Vec3;

#[inline]
fn sd_sphere(p: Vec3, r: f32) -> f32 {
    p.length() - r
}

#[inline]
fn sd_capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = (pa.dot(ba) / ba.dot(ba).max(1e-8)).clamp(0.0, 1.0);
    (pa - ba * h).length() - r
}

#[inline]
fn sd_ellipsoid(p: Vec3, radii: Vec3) -> f32 {
    let k0 = (p / radii).length();
    let k1 = (p / (radii * radii)).length();

    if k1 > 1e-8 {
        k0 * (k0 - 1.0) / k1
    } else {
        -radii.min_element()
    }
}

/// Spiny
pub fn spiny_lobster(p: Vec3, time: f32) -> f32 {
    let mut d = 1e6_f32;

    // Carapace
    d = d.min(sd_ellipsoid(
        p - Vec3::new(0.30, 0.0, 0.0),
        Vec3::new(0.62, 0.31, 0.43),
    ));

    // Rostrum
    d = d.min(sd_capsule(
        p,
        Vec3::new(0.70, 0.03, 0.0),
        Vec3::new(1.05, 0.13, 0.0),
        0.12,
    ));

    // Segmented abdomen
    let abdomen = [
        (-0.34, 0.27, 0.31),
        (-0.60, 0.245, 0.28),
        (-0.85, 0.215, 0.25),
        (-1.08, 0.18, 0.21),
        (-1.28, 0.145, 0.17),
        (-1.45, 0.11, 0.13),
    ];

    for (x, ry, rz) in abdomen {
        d = d.min(sd_ellipsoid(
            p - Vec3::new(x, -0.015, 0.0),
            Vec3::new(0.19, ry, rz),
        ));
    }

    // Tail fan
    for side in [-1.0_f32, 0.0, 1.0] {
        d = d.min(sd_capsule(
            p,
            Vec3::new(-1.46, -0.02, side * 0.035),
            Vec3::new(-1.78, -0.07, side * 0.16),
            0.075,
        ));
    }

    // Eyes and eye stalks
    for side in [-1.0_f32, 1.0] {
        let eye_base = Vec3::new(0.82, 0.17, side * 0.20);

        let eye_top = Vec3::new(0.94, 0.37 + 0.015 * (time * 2.0).sin(), side * 0.29);

        d = d.min(sd_capsule(p, eye_base, eye_top, 0.035));
        d = d.min(sd_sphere(p - eye_top, 0.085));

        // Pupil
        let pupil_pos = eye_top + Vec3::new(0.055, 0.005, 0.0);
        d = d.min(sd_sphere(p - pupil_pos, 0.032));
    }

    // Antennae
    for side in [-1.0_f32, 1.0] {
        let root = Vec3::new(0.91, 0.16, side * 0.13);
        let mid = Vec3::new(1.42, 0.37, side * 0.30);

        let tip = Vec3::new(2.00, 0.48 + 0.025 * (time * 1.5).sin(), side * 0.42);

        d = d.min(sd_capsule(p, root, mid, 0.022));
        d = d.min(sd_capsule(p, mid, tip, 0.012));
    }

    // Walking legs: three pairs
    let leg_roots = [
        Vec3::new(0.48, -0.14, 0.31),
        Vec3::new(0.12, -0.15, 0.35),
        Vec3::new(-0.20, -0.14, 0.32),
    ];

    for (i, root) in leg_roots.iter().enumerate() {
        for side in [-1.0_f32, 1.0] {
            let r = Vec3::new(root.x, root.y, root.z * side);

            let phase = time * 3.0 + i as f32 * 0.8;
            let swing = 0.035 * phase.sin();

            let knee = Vec3::new(r.x + 0.10, -0.38 + swing, side * 0.57);

            let foot = Vec3::new(r.x + 0.30, -0.67 + swing, side * 0.82);

            d = d.min(sd_capsule(p, r, knee, 0.065));
            d = d.min(sd_capsule(p, knee, foot, 0.035));
        }
    }

    // Small anterior appendages
    for side in [-1.0_f32, 1.0] {
        let root = Vec3::new(0.72, -0.10, side * 0.24);
        let tip = Vec3::new(0.94, -0.32, side * 0.37);

        d = d.min(sd_capsule(p, root, tip, 0.045));

        d = d.min(sd_capsule(
            p,
            tip,
            tip + Vec3::new(0.10, -0.06, side * 0.04),
            0.018,
        ));
    }

    // Dorsal carapace spines
    let spine_positions = [
        Vec3::new(-0.12, 0.27, 0.0),
        Vec3::new(0.12, 0.29, 0.0),
        Vec3::new(0.37, 0.29, 0.0),
        Vec3::new(0.59, 0.25, 0.0),
        Vec3::new(0.76, 0.17, 0.0),
    ];

    for (i, base) in spine_positions.iter().enumerate() {
        let height = 0.13 + (i as f32 * 0.37).sin().abs() * 0.045;

        for side in [-1.0_f32, 0.0, 1.0] {
            let a = *base + Vec3::new(0.0, 0.0, side * 0.17);
            let b = a + Vec3::new(-0.035, height, 0.0);

            d = d.min(sd_capsule(p, a, b, 0.025));
        }
    }

    // Lateral carapace spines
    for side in [-1.0_f32, 1.0] {
        for x in [-0.10_f32, 0.18, 0.46, 0.66] {
            let base = Vec3::new(x, 0.03, side * 0.38);

            let tip = base + Vec3::new(0.02, 0.045, side * 0.12);

            d = d.min(sd_capsule(p, base, tip, 0.022));
        }
    }

    // Abdomen segmentation ridges
    for x in [-0.47_f32, -0.72, -0.96, -1.18] {
        d = d.min(sd_capsule(
            p,
            Vec3::new(x, 0.13, -0.18),
            Vec3::new(x, 0.13, 0.18),
            0.025,
        ));
    }

    d
}
