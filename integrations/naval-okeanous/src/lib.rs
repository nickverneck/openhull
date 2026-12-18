//! Borrow the renderer's actual field. Surface derivatives remain separate
//! from subsurface fluid data. Wind is supplied by the application.
use naval_sdk::{Conditions, Environment, Error, Result, Sample, V};
use okeanous::{Analytical, DVec2, OceanField, Wave};

pub struct OceanRef<'a> {
    pub field: &'a dyn OceanField,
    pub wind: V,
}
impl Environment for OceanRef<'_> {
    fn conditions(&self) -> Conditions {
        let e = self.field.environment();
        Conditions {
            density: e.density,
            gravity: e.gravity,
            current: V::new(e.current.x, 0., e.current.y),
            wind: self.wind,
            level: e.level,
        }
    }
    fn sample(&self, p: V, t: f64) -> Result<Sample> {
        let s = self.field.sample(p, t).map_err(|_| Error::Environment)?;
        Ok(Sample {
            elevation: s.surface.position.y,
            normal: s.surface.normal,
            surface_velocity: s.surface.velocity,
            surface_acceleration: s.surface.acceleration,
            fluid_velocity: s.fluid_velocity,
            gauge_pa: s.gauge_pa,
        })
    }
}
pub fn demonstration(strength: f64) -> std::result::Result<Analytical, okeanous::Error> {
    Analytical::new(
        Default::default(),
        &[(18., 0.115, 0.92), (10., 0.065, 2.6), (5., 0.025, 0.15)].map(|(wavelength, a, d)| {
            Wave {
                wavelength,
                amplitude: a * strength,
                direction: DVec2::from_angle(d),
                phase: d,
                chop: 0.5,
            }
        }),
    )
}
#[test]
fn capabilities_and_motion() {
    use naval_sdk::{Design, Resolution, Simulation};
    let field = demonstration(1.).unwrap();
    let e = OceanRef {
        field: &field,
        wind: V::X * 6.,
    };
    let a = e.sample(-V::Y, 1.).unwrap();
    assert!(a.gauge_pa.is_none() && a.fluid_velocity.is_none() && a.surface_acceleration.is_some());
    let mut s = Simulation::new(Design::monohull().build(Resolution::LIVE).unwrap(), &e).unwrap();
    let start = s.state;
    for _ in 0..300 {
        s.step(&e, 0.01).unwrap();
    }
    assert!((s.state.cg.y - start.cg.y).abs() > 0.001);
    assert!(s.state.q.angle_between(start.q) > 0.001 && s.state.velocity.z < 0.);
}
