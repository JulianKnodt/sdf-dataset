pub mod animal;
pub mod geometry;
pub mod vehicles;

use geometry::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SDF {
    // TODO encode parameters here
    /// Geometry
    Cone,
    Trefoil,
}

impl SDF {
    pub fn eval(self, p: [f32; 3]) -> f32 {
        use SDF::*;
        let p: glam::Vec3 = p.into();
        match self {
            Cone => cone(p),
            Trefoil => trefoil(p),
        }
    }
}
