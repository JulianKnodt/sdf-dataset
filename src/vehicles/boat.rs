
use glam::{Vec2, Vec3};

/// Port of GeometryCollective/sdf-dataset Boat.hpp
///
/// Original copyright: 2017 @dr2
/// Original license: CC BY-NC-SA 3.0
///
/// Preserve attribution and license when redistributing this adaptation.

#[derive(Clone, Copy, Debug, Default)]
pub struct ShipState {
    pub q_hit: Vec3,
    pub b_deck: Vec3,
    pub sz_fac: f32,
    pub dst_far: f32,
}

// ------------------------------------------------------------
// GLSL compatibility helpers
// ------------------------------------------------------------

#[inline]
fn glsl_mod(x: f32, y: f32) -> f32 {
    x - y * (x / y).floor()
}

#[inline]
fn glsl_step(edge: f32, x: f32) -> f32 {
    if x < edge { 0.0 } else { 1.0 }
}

#[inline]
fn glsl_smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ------------------------------------------------------------
// Primitive SDFs
// ------------------------------------------------------------

#[inline]
fn pr_box_df(p: Vec3, b: Vec3) -> f32 {
    let d = p.abs() - b;

    d.x.max(d.y.max(d.z)).min(0.0)
        + d.max(Vec3::ZERO).length()
}

#[inline]
fn pr_box2_df(p: Vec2, b: Vec2) -> f32 {
    let d = p.abs() - b;

    d.x.max(d.y).min(0.0)
        + d.max(Vec2::ZERO).length()
}

#[inline]
fn pr_cyl_df(p: Vec3, r: f32, h: f32) -> f32 {
    Vec2::new(p.x, p.y).length().max(0.0) - r
        .max(p.z.abs() - h)
}

#[inline]
fn pr_caps_df(p: Vec3, r: f32, h: f32) -> f32 {
    let z = h * (p.z / h).clamp(-1.0, 1.0);
    (p - Vec3::new(0.0, 0.0, z)).length() - r
}

#[inline]
fn pr_ee_caps_df(p: Vec3, v1: Vec3, v2: Vec3, r: f32) -> f32 {
    let s = p - v1;
    let t = v2 - v1;

    let h = (s.dot(t) / t.dot(t)).clamp(0.0, 1.0);

    (s - h * t).length() - r
}

// ------------------------------------------------------------
// Ship distance function
// ------------------------------------------------------------

pub fn boat(p_in: Vec3, state: &mut ShipState) -> f32 {
    state.sz_fac = 0.6;
    state.dst_far = 100.0;

    let r_rig = 0.02;
    let r_spar = 0.05;

    // Ship configuration
    let mut p = p_in;

    p.y -= 4.1 * state.sz_fac;
    p /= state.sz_fac;

    let mut d_min = state.dst_far / state.sz_fac;

    let mut fy = 1.0 - 0.07 * p.y;
    let mut fz = 1.0 - 0.14 * glsl_step(1.0, p.z.abs());

    let z_lim = p.z.abs() - 4.5;

    let mut q = p;
    let mut d = z_lim;

    q.z = glsl_mod(q.z + 1.4, 2.8) - 1.2;

    d = d.max(pr_caps_df(
        Vec3::new(q.x, q.z, q.y)
            - Vec3::new(0.0, 0.0, 3.7 * (fz - 1.0)),
        0.1 * fy,
        3.7 * fz,
    ));

    state.q_hit = q;

    q = p;

    let y_lim = (q.y - 0.2 * fz).abs() - 3.0 * fz;

    let mut qq = q;

    qq.y = glsl_mod(qq.y - 3.3 * (fz - 1.0), 2.0 * fz) - fz;
    qq.z = glsl_mod(qq.z + 1.4, 2.8) - 1.4 + 0.1 * fz;

    d = d
        .min(pr_cyl_df(
            Vec3::new(qq.x, qq.z, qq.y)
                - Vec3::new(
                    0.0,
                    0.1 * fz - 0.23,
                    0.05 * fy * fz,
                ),
            0.15 * fy,
            0.11 * fy * fz,
        ))
        .max(y_lim)
        .max(z_lim);

    d = pr_caps_df(
        Vec3::new(qq.y, qq.z, qq.x),
        0.05,
        1.23 * fy * fz,
    )
    .max(y_lim)
    .max(z_lim);

    q = p;

    d = d.min(pr_ee_caps_df(
        q,
        Vec3::new(0.0, -3.5, 4.3),
        Vec3::new(0.0, -2.6, 6.7),
        r_spar,
    ).min(pr_ee_caps_df(
        q,
        Vec3::new(0.0, -4.0, 4.1),
        Vec3::new(0.0, -2.9, 6.0),
        r_spar,
    )));

    d = d.min(pr_ee_caps_df(
        q,
        Vec3::new(0.0, -1.2, -3.0),
        Vec3::new(0.0, -0.5, -4.5),
        r_spar,
    ).min(pr_ee_caps_df(
        q,
        Vec3::new(0.0, -2.7, -3.0),
        Vec3::new(0.0, -2.7, -4.5),
        r_spar,
    )));

    q = p;
    qq = q;

    qq.y = glsl_mod(qq.y - 3.1 * (fz - 1.0), 2.0 * fz) - fz;

    qq.z = glsl_mod(qq.z + 1.4, 2.8)
        - 1.4
        + 0.2 * (fz - qq.y.abs()).powi(2)
        - 0.1 * fz;

    d = pr_box_df(
        qq,
        Vec3::new(
            (1.2 - 0.07 * q.y) * fz,
            fz,
            0.01,
        ),
    )
    .min(
        qq.y.min(
            1.5 * fy * fz
                - Vec2::new(qq.x, qq.y + 0.9 * fy * fz).length(),
        ),
    )
    .max((q.y - 3.0 * (fz - 1.0)).abs() - 2.95 * fz)
    .max(-pr_box2_df(
        Vec2::new(qq.y, qq.z),
        Vec2::splat(0.01 * fz),
    ));

    d = d.max(z_lim);

    // Vertical structure

    q = p;
    q.z -= -3.8;
    q.y -= -1.75 - 0.2 * q.z;

    d = d.min(pr_box_df(
        q,
        Vec3::new(0.01, 0.9 - 0.2 * q.z, 0.6),
    ));

    // Rear structure

    q = p;
    q.y -= -1.0;
    q.z -= 4.5;

    let w = Vec3::new(1.0, q.y, q.z);

    d = d.min(
        (q.x.abs() - 0.01)
            .max(-w.dot(Vec3::new(2.3, 1.0, -0.35)))
            .max(-w.dot(Vec3::new(0.68, -0.74, -1.0)))
            .max(-w.dot(Vec3::new(0.41, 0.4, 1.0))),
    );

    // Rigging

    q = p;

    let mut gz = (q.z - 0.5) / 5.0 + 0.3;
    gz *= gz;
    gz = 1.05 * (1.0 - 0.45 * gz * gz);

    q.x = q.x.abs();
    q.z = glsl_mod(q.z + 1.4, 2.8) - 1.4;

    d = z_lim.max(
        pr_ee_caps_df(
            q,
            Vec3::new(1.05 * gz, -3.25, -0.5),
            Vec3::new(1.4 * fz, -2.95, -0.05),
            0.7 * r_rig,
        )
        .min(pr_ee_caps_df(
            Vec3::new(
                q.x,
                q.y,
                (q.z + 0.2).abs() - 0.01 * (0.3 - 2.0 * q.y),
            ),
            Vec3::new(gz, -3.2, 0.0),
            Vec3::new(0.05, -0.9 + 2.0 * (fz - 1.0), 0.0),
            r_rig,
        )),
    );

    q = p;

    d = d.min(pr_ee_caps_df(
        q,
        Vec3::new(0.0, -3.0, -4.45),
        Vec3::new(0.0, -2.7, -4.5),
        0.8 * r_rig,
    ));

    d = d.min(
        pr_ee_caps_df(
            q,
            Vec3::new(0.0, 2.45, 2.65),
            Vec3::new(0.0, -2.7, 6.5),
            r_rig,
        )
        .min(pr_ee_caps_df(
            q,
            Vec3::new(0.0, 2.5, 2.65),
            Vec3::new(0.0, -3.2, 4.9),
            r_rig,
        ))
        .min(pr_ee_caps_df(
            q,
            Vec3::new(0.0, 2.6, -3.0),
            Vec3::new(0.0, -0.5, -4.5),
            r_rig,
        )),
    );

    q.x = q.x.abs();

    d = d.min(pr_ee_caps_df(
        q,
        Vec3::new(0.65, -3.5, 3.5),
        Vec3::new(0.05, -2.7, 6.4),
        r_rig,
    ));

    let s = glsl_step(1.8, q.y) - glsl_step(q.y, -0.2);

    d = d.min(
        pr_ee_caps_df(
            q,
            Vec3::new(0.95, 0.4, 2.7)
                + Vec3::new(-0.1, 1.7, 0.0) * s,
            Vec3::new(0.05, 1.1, -0.15)
                + Vec3::new(0.0, 2.0, 0.0) * s,
            r_rig,
        )
        .min(pr_ee_caps_df(
            q,
            Vec3::new(1.05, 1.0, -0.1)
                + Vec3::new(-0.1, 2.0, 0.0) * s,
            Vec3::new(0.05, 0.5, -2.95)
                + Vec3::new(0.0, 1.7, 0.0) * s,
            r_rig,
        ))
        .min(pr_ee_caps_df(
            q,
            Vec3::new(0.95, 0.4, -2.9)
                + Vec3::new(-0.1, 1.7, 0.0) * s,
            Vec3::new(0.05, 0.9, -0.25)
                + Vec3::new(0.0, 2.0, 0.0) * s,
            r_rig,
        )),
    );

    // Mast

    q = p;
    q.y -= 3.4;
    q.z -= 0.18;

    d = d.min(pr_box_df(
        q,
        Vec3::new(0.01, 0.2, 0.3),
    ));

    // Lower hull structures

    q = p;

    q.z = glsl_mod(q.z + 1.4, 2.8) - 1.4;

    q.y -= -3.4;
    q.z -= -0.4;

    d = z_lim.max(pr_box_df(
        q,
        Vec3::new(0.3, 0.1, 0.5),
    ));

    // Deck

    q = p;
    q.x = q.x.abs();

    q.y -= -3.8;
    q.z -= 0.5;

    fz = q.z / 5.0 + 0.3;
    fz *= fz;

    fy = 1.0 - glsl_smoothstep(-1.3, -0.1, q.y);
    gz = glsl_smoothstep(2.0, 5.0, q.z);

    state.b_deck = Vec3::new(
        (1.0 - 0.45 * fz * fz)
            * (1.1 - 0.5 * fy * fy)
            * (1.0
                - 0.5
                    * glsl_smoothstep(-5.0, -2.0, q.y)
                    * glsl_smoothstep(2.0, 5.0, q.z)),
        0.78
            - 0.8 * gz * gz
            - 0.2 * (1.0 - glsl_smoothstep(-5.2, -4.0, q.z)),
        5.0,
    );

    let deck = state.b_deck;

    d = d.min(
        pr_box_df(
            Vec3::new(q.x, q.y + deck.y - 0.6, q.z),
            deck,
        )
        .min(
            pr_box_df(
                q - Vec3::new(0.0, 0.72, -4.6),
                Vec3::new(deck.x, 0.12, 0.4),
            )
            .max(-pr_box2_df(
                Vec2::new(q.x.abs() - 0.4, q.y - 0.65),
                Vec2::new(0.2, 0.08),
            )),
        ),
    );

    d = d.max(-pr_box_df(
        Vec3::new(
            q.x,
            q.y - 0.58 - 0.1 * fz,
            q.z,
        ),
        Vec3::new(
            deck.x - 0.07,
            0.3,
            deck.z - 0.1,
        ),
    ));

    // Deck grooves

    q = p;

    d = d.max(
        -pr_box2_df(
            Vec2::new(
                q.y + 3.35,
                glsl_mod(q.z + 0.25, 0.5) - 0.25,
            ),
            Vec2::new(0.08, 0.1),
        )
        .max((q.z + 0.5).abs() - 3.75),
    );

    d_min = d_min.min(d);

    // Final detail

    q = p;

    d = pr_box_df(
        q + Vec3::new(0.0, 4.4, 4.05),
        Vec3::new(0.03, 0.35, 0.5),
    );

    d_min = d_min.min(d);

    0.7 * d_min * state.sz_fac
}
