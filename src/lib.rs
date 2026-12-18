//! Vessel geometry and mechanics in SI. Right handed, +X starboard, +Y up, -Z bow.
//! Body origin at design waterline, rotations map body to world.
pub use glam::{DMat3 as Mat, DQuat as Rot, DVec3 as V};
use serde::{Deserialize, Serialize};
mod geometry;
mod mass;
pub use geometry::*;
pub use mass::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error {
    InvalidDesign,
    Constraint,
    BadMesh,
    Overlap,
    InvalidMass,
    NoWaterplane,
    Overloaded,
    NoConvergence,
    Environment,
    InvalidStep,
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Pose {
    pub p: V,
    pub q: Rot,
}
impl Pose {
    pub fn point(self, v: V) -> V {
        self.p + self.q * v
    }
    pub(crate) fn valid(self) -> bool {
        self.p.is_finite() && self.q.is_normalized()
    }
}
mod hydro;
pub use hydro::*;
mod design;
pub use design::*;
mod forces;
pub use forces::*;
mod simulation;
pub use simulation::*;
pub mod experiment;
#[cfg(feature = "vpp")]
pub mod vpp;
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
