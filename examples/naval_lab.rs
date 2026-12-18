//! Replay one JSON experiment or run the three reference cases in parallel.
use naval_sdk::{experiment::Experiment, *};
use rayon::prelude::*;
fn main() -> Result<()> {
    let conditions = Conditions {
        wind: V::X * 6.,
        ..Default::default()
    };
    let cases = if let Some(path) = std::env::args().nth(1) {
        vec![serde_json::from_str::<Experiment>(&std::fs::read_to_string(path).unwrap()).unwrap()]
    } else {
        [Design::monohull(), Design::catamaran(), Design::trimaran()]
            .into_iter()
            .map(|design| {
                let sim = Simulation::new(design.build(Resolution::LIVE)?, &conditions)?;
                Ok(Experiment {
                    design,
                    conditions,
                    controls: Controls::default(),
                    initial: sim.state,
                    seed: 0,
                    dt: 0.01,
                    steps: 1000,
                    software: env!("CARGO_PKG_VERSION").into(),
                })
            })
            .collect::<Result<Vec<_>>>()?
    };
    std::fs::create_dir_all("output").unwrap();
    cases.par_iter().enumerate().try_for_each(|(i, e)| {
        use std::fmt::Write;
        std::fs::write(
            format!("output/trial{i}.json"),
            serde_json::to_string_pretty(e).unwrap(),
        )
        .unwrap();
        let mut log = String::from("seconds,vx,vy,vz,fx,fy,fz,mx,my,mz\n");
        e.run(|s, f| {
            let w = f.total();
            let a = s.velocity;
            let b = w.force;
            let c = w.torque;
            writeln!(
                log,
                "{},{},{},{},{},{},{},{},{},{}",
                s.seconds, a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z
            )
            .unwrap();
        })?;
        std::fs::write(format!("output/trial{i}.csv"), log).unwrap();
        Ok(())
    })
}
