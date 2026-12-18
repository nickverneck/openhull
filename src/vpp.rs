//! Steady flat-water balance with prescribed sheet and heading. No time stepping.
use super::*;
use nalgebra::{SMatrix, SVector};
type X = SVector<f64, 6>;
#[derive(Debug, Clone, Copy)]
pub struct Prediction {
    pub forward: f64,
    pub leeway: f64,
    pub heel: f64,
    pub pitch: f64,
    pub heave: f64,
    pub rudder: f64,
    pub forces: Forces,
    pub velocity: V,
}
/// Solve all force and moment components with numerical Jacobian and backtracking.
/// Input is true wind velocity in world axes. Heading remains -Z.
pub fn solve(v: &Design, wind: V, sheet: f64) -> Result<Prediction> {
    let env = Conditions {
        wind,
        ..Default::default()
    };
    let mut trial = Simulation::new(v.build(Resolution::LIVE)?, &env)?;
    let base = trial.state;
    trial.controls.trim = sheet;
    let l = trial.vessel().length;
    let mut eval = |x: X| -> Result<(X, Prediction)> {
        let velocity = V::new(x[1], 0., -x[0]);
        let q = Rot::from_rotation_x(x[4]) * Rot::from_rotation_z(x[3]);
        trial.state = State {
            cg: base.cg + V::Y * x[2],
            q,
            velocity,
            ..base
        };
        trial.controls.rudder = x[5];
        let forces = trial.forces(&env)?;
        let w = forces.total();
        let residual = X::new(
            w.force.z,
            w.force.x,
            w.force.y,
            w.torque.z / l,
            w.torque.x / l,
            w.torque.y / l,
        );
        Ok((
            residual,
            Prediction {
                forward: x[0],
                leeway: x[1].atan2(x[0]),
                heel: x[3],
                pitch: x[4],
                heave: x[2],
                rudder: x[5],
                forces,
                velocity,
            },
        ))
    };
    let sign = wind.x.signum();
    let mut x = X::new(1.4, 0.06 * sign, 0., -0.01 * sign, 0., 0.);
    for _ in 0..24 {
        let (r, p) = eval(x)?;
        if r.norm() < 0.01 {
            if p.forward > 0.
                && p.leeway.abs() < 0.35
                && p.rudder.abs() < 0.52
                && p.heel.abs() < 0.7
                && p.pitch.abs() < 0.2
            {
                return Ok(p);
            }
            break;
        }
        let mut j = SMatrix::<f64, 6, 6>::zeros();
        for i in 0..6 {
            let mut y = x;
            y[i] += 1e-6;
            j.set_column(i, &((eval(y)?.0 - r) * 1e6));
        }
        let dx = j.lu().solve(&r).ok_or(Error::NoConvergence)?;
        let mut scale = 1.;
        loop {
            let y = x - dx * scale;
            if y[0] > 0. && eval(y)?.0.norm() < r.norm() {
                x = y;
                break;
            }
            scale *= 0.5;
            if scale < 1e-4 {
                return Err(Error::NoConvergence);
            }
        }
    }
    Err(Error::NoConvergence)
}
