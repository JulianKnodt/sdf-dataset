use glam::{Mat3, Vec2, Vec3};
use std::f32::consts::PI;

const HINGE_ANGLE: f32 = PI / 2.0;
const PLACE_POS: Vec3 = Vec3::new(10.0, 0.0, 40.0);
const EPSILON: f32 = 0.2;
const SCALE: f32 = 0.008;

// -----------------------------------------------------------------------------
// Helpers
// -----------------------------------------------------------------------------

#[inline]
fn fract(x: f32) -> f32 {
    x - x.floor()
}

#[inline]
fn combine(a: f32, b: f32) -> f32 {
    if a < 0.0 || b < 0.0 {
        a.max(b)
    } else {
        (a * a + b * b).sqrt()
    }
}

#[inline]
fn subtract(a: f32, b: f32) -> f32 {
    if b > 0.0 { a } else { (-b).max(a) }
}

// Equivalent to GLM mat2(c, -s, s, c) * vec2(x, y).
#[inline]
fn rotate2(v: Vec2, angle: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    Vec2::new(c * v.x + s * v.y, -s * v.x + c * v.y)
}

#[inline]
fn map_box(pos: Vec3, half_size: Vec3) -> f32 {
    let v = pos.abs() - half_size;

    if v.x < 0.0 || v.y < 0.0 || v.z < 0.0 {
        v.x.max(v.y).max(v.z)
    } else {
        v.length()
    }
}

#[inline]
fn map_box_sim(pos: Vec3, half_size: Vec3) -> f32 {
    (pos.abs() - half_size).max(Vec3::ZERO).length() - 0.1
}

#[inline]
fn map_2box(pos: Vec3, top_half_size: Vec2, bottom_half_size: Vec2, half_h: f32) -> f32 {
    let y = pos.y.abs() - half_h;
    let p = (pos.y * 0.5 / half_h + 0.5).clamp(0.0, 1.0);

    let x = pos.x.abs() - (bottom_half_size.x + (top_half_size.x - bottom_half_size.x) * p);

    let z = pos.z.abs() - (bottom_half_size.y + (top_half_size.y - bottom_half_size.y) * p);

    if x < 0.0 || y < 0.0 || z < 0.0 {
        x.max(y).max(z)
    } else {
        (x * x + y * y + z * z).sqrt()
    }
}

#[inline]
fn map_cylinder(pos: Vec3, r: f32, half_h: f32) -> f32 {
    let y = pos.y.abs() - half_h;
    let rr = Vec2::new(pos.x, pos.z).length() - r;
    combine(y, rr)
}

// -----------------------------------------------------------------------------
// Piano body profile
// -----------------------------------------------------------------------------

#[inline]
fn map_piano_body_shape_dist(x: f32, y: f32) -> f32 {
    if y > 118.0 {
        return ((x + 30.0).powi(2) + (y - 118.0).powi(2)).sqrt() - 45.0;
    }

    if y > 42.0 {
        let vx = -x - 75.0;

        let mut sinv = (((y - 42.0) / 76.0 + 0.5) * PI).sin();
        sinv = x - (sinv * 30.0 + 45.0);

        if x < -30.0 {
            return vx;
        }

        return sinv.max(vx);
    }

    let xx = x.abs() - 75.0;
    combine(xx, 42.0 - y)
}

#[inline]
fn map_cover0(pos: Vec3) -> f32 {
    let re = map_piano_body_shape_dist(-pos.x, pos.z);
    let re2 = pos.y.abs() - 1.0;
    combine(re, re2)
}

// -----------------------------------------------------------------------------
// Main piano body
// -----------------------------------------------------------------------------

fn map_piano_body(world_pos: Vec3) -> f32 {
    let pos = world_pos + PLACE_POS;

    // Back foot
    let mut re = map_2box(
        pos - Vec3::new(30.0, 40.0, 155.0),
        Vec2::new(15.0, 3.2),
        Vec2::new(3.0, 3.0),
        35.0,
    );

    // Foot 1
    let mut re2 = map_2box(
        pos - Vec3::new(-67.0, 40.0, 12.0),
        Vec2::new(5.0, 12.5),
        Vec2::new(3.0, 3.0),
        35.0,
    );
    re = re.min(re2);

    // Foot 2
    re2 = map_2box(
        pos - Vec3::new(67.0, 40.0, 12.0),
        Vec2::new(5.0, 12.5),
        Vec2::new(3.0, 3.0),
        35.0,
    );
    re = re.min(re2);

    // Pedal box
    re2 = map_box_sim(pos - Vec3::new(0.0, 10.0, 12.0), Vec3::new(14.0, 5.0, 5.0));
    re = re.min(re2);

    // Pedal box 2
    re2 = map_2box(
        pos - Vec3::new(0.0, 42.5, 14.0),
        Vec2::new(14.0, 4.0),
        Vec2::new(5.0, 2.0),
        35.0,
    );
    re = re.min(re2);

    // Keyboard bottom
    re2 = map_box_sim(pos - Vec3::new(0.0, 74.5, -9.0), Vec3::new(75.0, 4.5, 9.0));
    re = re.min(re2);

    // Keyboard sides
    re2 = map_box_sim(pos - Vec3::new(68.0, 77.0, -9.0), Vec3::new(7.0, 7.0, 9.0));
    re = re.min(re2);

    re2 = map_box_sim(pos - Vec3::new(-70.0, 77.0, -9.0), Vec3::new(5.0, 7.0, 9.0));
    re = re.min(re2);

    // Open cover
    {
        let mut pos_trans = pos + Vec3::new(-75.0, -99.0, 0.0);

        let angle = (fract((HINGE_ANGLE + 0.05) * 0.05) - 0.5).abs();
        let pt = rotate2(Vec2::new(pos_trans.x, pos_trans.y), angle);

        pos_trans.x = pt.x + 75.0;
        pos_trans.y = pt.y;

        re2 = map_cover0(pos_trans);
        re = re.min(re2);

        re2 = map_box_sim(
            pos_trans - Vec3::new(0.0, 3.0, 63.0),
            Vec3::new(75.0, 1.0, 21.0),
        );
        re = re.min(re2);
    }

    // Frame
    {
        let mut pos_temp = pos - Vec3::new(0.0, 83.0, 21.0);

        let x = pos_temp.x.abs() - 75.0;
        let y = pos_temp.y.abs() - 13.0;
        let mut z = pos_temp.z.abs() - 21.0;

        z = combine(x, z);

        if pos_temp.z > 0.0 && pos_temp.z < 22.0 {
            z = x;
        }

        z = (z + 4.0).abs() - 4.0;

        re2 = combine(z, y);
        re = re.min(re2);

        pos_temp = pos - Vec3::new(0.0, 83.0, 0.0);

        let mut y = map_piano_body_shape_dist(-pos_temp.x, pos_temp.z);

        if pos_temp.z > 40.0 && pos_temp.z < 44.0 {
            y = pos_temp.x.abs() - 75.0;
        }

        y = (y + 4.0).abs() - 4.0;

        let z = pos_temp.y.abs() - 13.0;

        re2 = combine(y, z);
        re = re.min(re2);
    }

    re
}

// -----------------------------------------------------------------------------
// Soundboard
// -----------------------------------------------------------------------------

fn map_body_soundboard(world_pos: Vec3) -> f32 {
    let pos = world_pos + PLACE_POS - Vec3::new(0.0, 80.0, -10.0);

    let re3 = map_piano_body_shape_dist(-pos.x, pos.z);
    let re2 = pos.y.abs() - 6.0;

    combine(re3, re2) + 4.0
}

// -----------------------------------------------------------------------------
// Gold objects, wheels, pedals and internal components
// -----------------------------------------------------------------------------

fn map_gold_objs(world_pos: Vec3) -> f32 {
    let pos = world_pos + PLACE_POS;

    // Wheels
    let p = pos - Vec3::new(-67.0, 3.0, 12.0);

    let mut re = map_cylinder(Vec3::new(p.x, p.z, p.y), 2.5, 5.0);

    let p = pos - Vec3::new(67.0, 3.0, 12.0);

    let mut re2 = map_cylinder(Vec3::new(p.z, p.x, p.y), 2.5, 5.0);
    re = re.min(re2);

    let p = pos - Vec3::new(30.0, 3.0, 155.0);

    re2 = map_cylinder(Vec3::new(p.x, p.z, p.y), 2.5, 5.0);
    re = re.min(re2);

    // Pedals
    re2 = map_box_sim(pos - Vec3::new(0.0, 7.0, 3.0), Vec3::new(2.0, 0.5, 5.0));
    re = re.min(re2);

    re2 = map_box_sim(pos - Vec3::new(9.0, 7.0, 3.0), Vec3::new(2.0, 0.5, 5.0));
    re = re.min(re2);

    re2 = map_box_sim(pos - Vec3::new(-9.0, 7.0, 3.0), Vec3::new(2.0, 0.5, 5.0));
    re = re.min(re2);

    // Inner box
    re2 = map_box_sim(
        pos - Vec3::new(0.0, 80.0, 18.0),
        Vec3::new(70.0, 10.0, 14.0),
    );
    re = re.min(re2);

    // Internal structure
    {
        let mut pos1 = pos - Vec3::new(0.0, 85.0, 0.0);

        let re3 = map_piano_body_shape_dist(-pos1.x, pos1.z);
        re2 = pos1.y.abs() - 14.0;

        let mut re2 = combine(re3, re2) + 10.0;

        // Rotated internal box
        pos1.x -= 40.0;
        pos1.z -= 30.0;

        let pt = rotate2(Vec2::new(pos1.x, pos1.z), -0.66);

        pos1.x = pt.x;
        pos1.z = pt.y;

        let mut re3 = map_box(pos1, Vec3::new(110.0, 25.0, 60.0));

        re2 = subtract(re2, re3);
        re2 += 3.0;

        // Internal lines
        re3 = map_box_sim(
            pos - Vec3::new(-59.0, 85.0, 27.0),
            Vec3::new(1.0, 10.0, 23.0),
        );
        re2 = re2.min(re3);

        re3 = map_box_sim(
            pos - Vec3::new(-30.0, 85.0, 40.0),
            Vec3::new(1.0, 10.0, 36.0),
        );
        re2 = re2.min(re3);

        re3 = map_box_sim(
            pos - Vec3::new(-4.0, 85.0, 50.0),
            Vec3::new(1.0, 10.0, 46.0),
        );
        re2 = re2.min(re3);

        re3 = map_box_sim(
            pos - Vec3::new(26.0, 85.0, 70.0),
            Vec3::new(1.0, 10.0, 66.0),
        );
        re2 = re2.min(re3);

        re3 = map_box_sim(
            pos - Vec3::new(62.0, 85.0, 75.0),
            Vec3::new(1.0, 10.0, 71.0),
        );
        re2 = re2.min(re3);

        // Holes
        re3 = map_cylinder(pos - Vec3::new(-42.0, 85.0, 60.0), 4.0, 10.0);
        re2 = subtract(re2, re3);

        re3 = map_cylinder(pos - Vec3::new(-17.0, 85.0, 82.0), 5.0, 10.0);
        re2 = subtract(re2, re3);

        re3 = map_cylinder(pos - Vec3::new(9.0, 85.0, 115.0), 6.0, 10.0);
        re2 = subtract(re2, re3);

        re = re.min(re2);
    }

    re
}

// -----------------------------------------------------------------------------
// Strings
// -----------------------------------------------------------------------------

fn map_string(world_pos: Vec3) -> f32 {
    let mut pos = world_pos + PLACE_POS - Vec3::new(0.0, 85.0, 80.0);

    let mut re = map_box(
        world_pos + PLACE_POS - Vec3::new(0.0, 85.0, 80.0),
        Vec3::new(56.5, 0.001, 54.0),
    );

    pos.z -= 80.0;

    let pt = rotate2(Vec2::new(pos.x, pos.z), -0.66);

    pos.x = pt.x;
    pos.z = pt.y;

    let re2 = map_box(pos, Vec3::new(130.0, 25.0, 60.0));

    re = subtract(re, re2);

    if re < EPSILON {
        let mut re2 = (world_pos.x + 56.5) / 113.0 * 88.0;

        re2 = (fract(re2) - 0.5).abs();

        if re2 < 0.499 {
            re = re.max(re2 * 2.568181818181818);
        }
    }

    re
}

// -----------------------------------------------------------------------------
// Black keys
// -----------------------------------------------------------------------------

fn map_black_keys(world_pos: Vec3) -> f32 {
    let pos = world_pos + PLACE_POS - Vec3::new(-2.0, 82.75, -5.0);

    let mut re = map_box_sim(pos, Vec3::new(63.0, 0.75, 5.0));

    if re <= EPSILON {
        let mut x = (pos.x / 126.0 + 0.5).clamp(0.0, 1.0);

        if x < 0.03175 {
            re = re.max((0.03175 - x) * 126.0);
        } else if x > 0.984 {
            re = re.max((1.0 - x) * 126.0);
        } else {
            x = (x - 0.02).clamp(0.0, 1.0);
            x = fract(x * 7.428571428571429);

            if x < 0.1 {
                re = re.max((0.1 - x) * 7.428571428571429);
            } else if x > 0.8861 {
                re = re.max((x - 0.8861) * 7.428571428571429);
            } else if x > 0.16 && x < 0.2476 {
                re = re.max((0.2038 - (x - 0.2038).abs()) * 7.428571428571429);
            } else if x > 0.3343 && x < 0.395 {
                re = re.max((0.36465 - (x - 0.36465).abs()) * 7.428571428571429);
            } else if x > 0.4817 && x < 0.6408 {
                re = re.max((0.56125 - (x - 0.56125).abs()) * 7.428571428571429);
            } else if x > 0.7452 && x < 0.8159 {
                re = re.max((0.78055 - (x - 0.78055).abs()) * 7.428571428571429);
            }
        }
    }

    re
}

// -----------------------------------------------------------------------------
// White keys
// -----------------------------------------------------------------------------

fn map_white_keys(world_pos: Vec3) -> f32 {
    let pos = world_pos + PLACE_POS - Vec3::new(-2.0, 80.5, -7.5);

    map_box_sim(pos, Vec3::new(63.0, 1.5, 7.5))
}

// -----------------------------------------------------------------------------
// Combined piano SDF
// -----------------------------------------------------------------------------

fn map(world_pos: Vec3) -> f32 {
    let mut d = map_piano_body(world_pos);

    d = d.min(map_white_keys(world_pos));
    d = d.min(map_black_keys(world_pos));
    d = d.min(map_body_soundboard(world_pos));
    d = d.min(map_string(world_pos));
    d = d.min(map_gold_objs(world_pos));

    d
}

// -----------------------------------------------------------------------------
// Public API
// -----------------------------------------------------------------------------

/// Signed distance to the manufactured grand piano.
///
/// `p_in`: world-space position.
/// `time`: unused, retained for API compatibility.
/// `seed`: unused, retained for API compatibility.
///
/// Returns the signed distance in world-space units.
pub fn grand_piano(p_in: Vec3) -> f32 {
    let mut p = p_in + Vec3::new(0.0, 0.61, -0.2);

    p = Mat3::from_rotation_y(PI) * p;

    p *= 1.0 / SCALE;

    map(p) * SCALE
}
