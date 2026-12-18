//! Serializable flat-water trials and constrained design screening.
use super::*;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Experiment {
    pub design: Design,
    pub conditions: Conditions,
    pub controls: Controls,
    pub initial: State,
    pub seed: u64,
    pub dt: f64,
    pub steps: u32,
    pub software: String,
}
impl Experiment {
    /// Rebuild fixed LIVE geometry. Initial state is explicit, including trial time.
    pub fn run(&self, mut record: impl FnMut(State, Forces)) -> Result<State> {
        let mut sim = Simulation::new(self.design.build(Resolution::LIVE)?, &self.conditions)?;
        sim.state = self.initial;
        sim.controls = self.controls;
        for _ in 0..self.steps {
            let start = sim.state;
            let f = sim.step(&self.conditions, self.dt)?;
            record(start, f);
        }
        Ok(sim.state)
    }
}
#[derive(Clone, Copy, Serialize, Deserialize)]
pub struct Limits {
    pub max_draft: f64,
    pub min_freeboard: f64,
    pub min_gm: f64,
    pub max_beam: f64,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Score {
    pub draft: f64,
    pub gm: f64,
    pub viscous_n: f64,
}
impl Limits {
    pub fn evaluate(&self, d: &Design, resolution: Resolution, speed: f64) -> Result<Score> {
        let v = d.build(resolution)?;
        let (lo, hi) = v.mesh.bounds();
        if hi.x - lo.x > self.max_beam {
            return Err(Error::Constraint);
        }
        let e = v.statics(1025.).solve()?;
        if e.draft > self.max_draft
            || e.freeboard < self.min_freeboard
            || e.gm_t < self.min_gm
            || e.gm_l <= 0.
        {
            return Err(Error::Constraint);
        }
        let viscous_n = resistance(speed, v.length, e.submerged.wetted, 1025., 9.81, 0.12).total();
        Ok(Score {
            draft: e.draft,
            gm: e.gm_t,
            viscous_n,
        })
    }
}
/// Nondominated indices for finite minimization costs. Equal points are retained.
pub fn pareto<const N: usize>(costs: &[[f64; N]]) -> Result<Vec<usize>> {
    if N == 0 || costs.iter().flatten().any(|c| !c.is_finite()) {
        return Err(Error::InvalidDesign);
    }
    Ok((0..costs.len())
        .filter(|&i| {
            !costs
                .iter()
                .any(|b| *b != costs[i] && b.iter().zip(costs[i]).all(|(&x, y)| x <= y))
        })
        .collect())
}
