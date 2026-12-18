use super::*;
use crate::hydro::{Wet, clip};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Conditions {
    pub density: f64,
    pub gravity: f64,
    pub current: V,
    pub wind: V,
    pub level: f64,
}
impl Default for Conditions {
    fn default() -> Self {
        Self {
            density: 1025.,
            gravity: 9.81,
            current: V::ZERO,
            wind: V::ZERO,
            level: 0.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Sample {
    pub elevation: f64,
    pub normal: V,
    pub surface_velocity: Option<V>,
    pub surface_acceleration: Option<V>,
    pub fluid_velocity: Option<V>,
    pub gauge_pa: Option<f64>,
}
pub trait Environment {
    fn conditions(&self) -> Conditions;
    fn sample(&self, p: V, t: f64) -> Result<Sample>;
    fn batch(&self, points: &[V], t: f64, out: &mut [Sample]) -> Result<()> {
        if points.len() != out.len() {
            return Err(Error::Environment);
        }
        for (&p, s) in points.iter().zip(out) {
            *s = self.sample(p, t)?
        }
        Ok(())
    }
}
impl Environment for Conditions {
    fn conditions(&self) -> Conditions {
        *self
    }
    fn sample(&self, p: V, _: f64) -> Result<Sample> {
        let wet = p.y <= self.level;
        Ok(Sample {
            elevation: self.level,
            normal: V::Y,
            surface_velocity: Some(self.current),
            surface_acceleration: Some(V::ZERO),
            fluid_velocity: wet.then_some(self.current),
            gauge_pa: wet.then_some((self.level - p.y) * self.density * self.gravity),
        })
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Controls {
    pub trim: f64,
    pub rudder: f64,
    pub thrust: f64,
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            trim: 0.95,
            rudder: 0.,
            thrust: 0.,
        }
    }
}
/// All state variables are world-frame. Orientation maps body to world.
/// Angular momentum avoids a separate gyroscopic correction.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct State {
    pub cg: V,
    pub q: Rot,
    pub velocity: V,
    pub angular_momentum: V,
    pub seconds: f64,
}
impl State {
    pub fn pose(self, m: Mass) -> Pose {
        Pose {
            p: self.cg - self.q * m.cg,
            q: self.q,
        }
    }
    pub fn omega(self, m: Mass) -> V {
        self.q * (m.inertia.inverse() * (self.q.inverse() * self.angular_momentum))
    }
    pub fn kinetic(self, m: Mass) -> f64 {
        0.5 * (m.kg * self.velocity.length_squared() + self.angular_momentum.dot(self.omega(m)))
    }
    pub fn advance(&mut self, m: Mass, w: Wrench, dt: f64) -> Result<()> {
        if !(0.0..=0.05).contains(&dt) || dt == 0. {
            return Err(Error::InvalidStep);
        }
        let mut s = *self;
        s.velocity += dt * w.force / m.kg;
        s.cg += dt * s.velocity;
        s.angular_momentum += dt * w.torque;
        s.q = (Rot::from_scaled_axis(dt * s.omega(m)) * s.q).normalize();
        s.seconds += dt;
        if !s.cg.is_finite() || !s.q.is_normalized() || !s.seconds.is_finite() {
            return Err(Error::InvalidStep);
        }
        *self = s;
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Forces {
    pub weight: Wrench,
    pub pressure: Wrench,
    pub damping: Wrench,
    pub viscous: Wrench,
    pub sails: Wrench,
    pub foils: Wrench,
    pub thrust: Wrench,
    pub resistance: Resistance,
    pub wetted: f64,
}
impl Forces {
    pub fn total(self) -> Wrench {
        let mut sum = self.weight;
        for w in [
            self.pressure,
            self.damping,
            self.viscous,
            self.sails,
            self.foils,
            self.thrust,
        ] {
            sum.add(w)
        }
        sum
    }
}
pub struct Simulation {
    vessel: Vessel,
    pub state: State,
    pub controls: Controls,
    points: Vec<V>,
    samples: Vec<Sample>,
}
impl Simulation {
    pub fn vessel(&self) -> &Vessel {
        &self.vessel
    }
    pub fn new(vessel: Vessel, env: &dyn Environment) -> Result<Self> {
        let c = env.conditions();
        let e = vessel.statics(c.density).solve()?;
        let state = State {
            cg: e.cg + V::Y * c.level,
            q: e.pose.q,
            ..Default::default()
        };
        let n = vessel.mesh.vertices.len();
        Ok(Self {
            vessel,
            state,
            controls: Controls::default(),
            points: vec![V::ZERO; n],
            samples: vec![Sample::default(); n],
        })
    }
    /// Pressure quadrature is exact for affine depth on a planar triangle.
    /// In waves, elevation is interpolated at mesh vertices and pressure is
    /// approximated as instantaneous hydrostatic head, without diffraction.
    pub fn forces(&mut self, env: &dyn Environment) -> Result<Forces> {
        let c = env.conditions();
        if !c.density.is_finite() || !c.gravity.is_finite() || c.density <= 0. || c.gravity <= 0. {
            return Err(Error::Environment);
        }
        let v = &self.vessel;
        let m = v.mass;
        let s = self.state;
        let q = s.q;
        let pose = s.pose(m);
        let omega = s.omega(m);
        let mut f = Forces::default();
        f.weight.force = V::NEG_Y * m.kg * c.gravity;
        for (p, &vertex) in self.points.iter_mut().zip(&v.mesh.vertices) {
            *p = pose.point(vertex)
        }
        env.batch(&self.points, s.seconds, &mut self.samples)?;
        if self.samples.iter().any(|a| !a.elevation.is_finite()) {
            return Err(Error::Environment);
        }
        for face in &v.mesh.faces {
            clip(
                face.map(|i| {
                    let p = self.points[i];
                    Wet(p - s.cg, self.samples[i].elevation - p.y)
                }),
                |t| {
                    let [Wet(a, ha), Wet(b, hb), Wet(d, hd)] = t;
                    let area = (b - a).cross(d - a) * 0.5;
                    let sum = ha + hb + hd;
                    let points = a + b + d;
                    if sum <= 0. {
                        return;
                    }
                    let cp = (points + (a * ha + b * hb + d * hd) / sum) * 0.25;
                    f.pressure
                        .apply(-area * (c.gravity * c.density * sum / 3.), cp);
                    f.wetted += area.length();
                    let arm = points / 3.;
                    let vn =
                        (s.velocity + omega.cross(arm) - c.current).dot(area.normalize_or_zero());
                    f.damping
                        .apply(-area * (c.density * 0.5 * vn * (0.55 + vn.abs())), arm);
                },
            );
        }
        let through = s.velocity - c.current;
        f.resistance = resistance(
            through.length(),
            v.length,
            f.wetted,
            c.density,
            c.gravity,
            0.12,
        );
        f.viscous.force = -through.normalize_or_zero() * f.resistance.total();
        for part in &v.design.surfaces {
            let arm = q * (part.pose.p - m.cg);
            let point = s.cg + arm;
            let (flow, rho, angle, out) = if part.kind == Kind::Sail {
                (c.wind, 1.225, self.controls.trim, &mut f.sails)
            } else {
                let a = env.sample(point, s.seconds)?;
                if point.y > a.elevation {
                    continue;
                }
                (
                    a.fluid_velocity.unwrap_or(c.current),
                    c.density,
                    if part.kind == Kind::Rudder {
                        self.controls.rudder
                    } else {
                        0.
                    },
                    &mut f.foils,
                )
            };
            let relative = q.inverse() * (flow - s.velocity - omega.cross(arm));
            out.apply(q * part.force(relative, rho, angle), arm);
        }
        f.thrust.force = q * V::NEG_Z * self.controls.thrust;
        Ok(f)
    }
    pub fn step(&mut self, env: &dyn Environment, dt: f64) -> Result<Forces> {
        let f = self.forces(env)?;
        self.state.advance(self.vessel.mass, f.total(), dt)?;
        Ok(f)
    }
}
