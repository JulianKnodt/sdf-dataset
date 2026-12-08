pub mod animal;
pub mod architecture;
pub mod geometry;
pub mod vehicles;

use architecture::*;
use geometry::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SDF {
    // TODO encode parameters here
    /// Geometry
    Cone,
    Trefoil,

    /// Architecture
    ShintoShrine,
    NamsanTower,
}

macro_rules! mapping {
  ([ $($var: path => $name: literal $(,)?)* ]) => {
    pub fn to_str(&self) -> &'static str {
      match self {
        $( $var => $name, )*
      }
    }
    pub fn all() -> [Self; { [$({ $var; },)*].len() }] {
      [$( $var, )*]
    }
    pub fn from_str(s: &str) -> Option<Self> {
      let v = match s {
        $( $name => $var, )*
        _ => return None,
      };
      Some(v)
    }
  }
}

impl SDF {
    pub fn eval(&self, p: [f32; 3]) -> f32 {
        use SDF::*;
        let p: glam::Vec3 = p.into();
        match self {
            Cone => cone(p),
            Trefoil => trefoil(p),
            ShintoShrine => shinto_shrine(p),
            NamsanTower => namsan_tower(p),
        }
    }
    mapping!([
        SDF::Cone => "cone",
        SDF::Trefoil => "trefoil",
        SDF::ShintoShrine => "shinto-shrine",
        SDF::NamsanTower => "namsan-tower",
    ]);
}
