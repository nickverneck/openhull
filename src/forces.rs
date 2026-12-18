use super::*;
use std::f64::consts::PI;
/// World axes. Torque about the world position of the center of gravity.
#[derive(Clone, Copy, Default, Debug)]
pub struct Wrench {
    pub force: V,
    pub torque: V,
}
impl Wrench {
    pub fn apply(&mut self, force: V, arm: V) {
        self.force += force;
        self.torque += arm.cross(force)
    }
    pub fn add(&mut self, other: Self) {
        self.force += other.force;
        self.torque += other.torque
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Resistance {
    pub re: f64,
    pub froude: f64,
    pub cf: f64,
    pub friction: f64,
    pub form: f64,
}
impl Resistance {
    pub fn total(self) -> f64 {
        self.friction + self.form
    }
}
/// ITTC 1957 correlation line above Re=500,000, laminar plate at low Re.
/// Kinematic viscosity fixed at 1.19e-6 m²/s. No residual or wave drag.
pub fn resistance(
    speed: f64,
    length: f64,
    wetted: f64,
    density: f64,
    g: f64,
    k: f64,
) -> Resistance {
    let re = speed.abs() * length / 1.19e-6;
    let froude = speed.abs() / (g * length).sqrt();
    let cf = if re == 0. {
        0.
    } else if re < 5e5 {
        1.328 / re.sqrt()
    } else {
        0.075 / (re.log10() - 2.).powi(2)
    };
    let friction = 0.5 * density * speed.powi(2) * wetted * cf;
    Resistance {
        re,
        froude,
        cf,
        friction,
        form: k * friction,
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub enum Kind {
    Sail,
    Keel,
    Rudder,
    Foil,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Surface {
    pub kind: Kind,
    pub area: f64,
    pub span: f64,
    pub pose: Pose,
    pub active_fraction: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Polar {
    pub alpha: f64,
    pub cl: f64,
    pub profile: f64,
    pub induced: f64,
}
impl Surface {
    pub fn vertical(kind: Kind, area: f64, span: f64, p: V) -> Self {
        Self {
            kind,
            area,
            span,
            pose: Pose {
                p,
                ..Default::default()
            },
            active_fraction: 1.,
        }
    }
    pub(crate) fn valid(&self) -> bool {
        self.pose.valid()
            && self.span.is_finite()
            && self.span > 0.
            && self.area.is_finite()
            && self.area > 0.
            && (0.0..=1.).contains(&self.active_fraction)
    }
    /// Reduced-order symmetric foil with smooth post-stall decay. Uncalibrated.
    pub fn polar(&self, alpha: f64) -> Polar {
        let ar = self.span.powi(2) / self.area;
        let sail = self.kind == Kind::Sail;
        let slope = 2. * PI * ar / (ar + 2.);
        let a = alpha.sin();
        let cl = slope * a * alpha.cos()
            / (1. + (a / if sail { 0.48 } else { 0.32 }).powi(4)).powf(0.35);
        Polar {
            alpha,
            cl,
            profile: if sail { 0.028 } else { 0.009 } + 1.25 * a * a,
            induced: cl * cl / (PI * 0.8 * ar),
        }
    }
    /// Body-relative incoming fluid velocity at center of effort. Chord toward +Z,
    /// span +Y in surface axes. Positive deflection rotates trailing edge toward +X.
    pub fn force(&self, flow: V, density: f64, deflection: f64) -> V {
        let q = self.pose.q * Rot::from_rotation_y(deflection);
        let span = q * V::Y;
        let v = flow - span * flow.dot(span);
        let u = v.normalize_or_zero();
        let polar = self.polar(u.dot(q * V::X).atan2(u.dot(q * V::Z)));
        let pressure = 0.5 * density * v.length_squared() * self.area * self.active_fraction;
        pressure * (u * (polar.profile + polar.induced) + span.cross(u) * polar.cl)
    }
}
