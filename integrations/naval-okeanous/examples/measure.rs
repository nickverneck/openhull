use naval_okeanous::*;
use naval_sdk::*;
use std::{hint::black_box, time::Instant};
fn measure<T>(label: &str, n: usize, mut work: impl FnMut() -> T) {
    for _ in 0..30 {
        black_box(work());
    }
    let mut samples = Vec::with_capacity(n);
    for _ in 0..n {
        let start = Instant::now();
        black_box(work());
        samples.push(start.elapsed().as_nanos());
    }
    samples.sort_unstable();
    println!(
        "{label},{n},{},{},{}",
        samples[n / 2 - 1],
        samples[n * 95 / 100 - 1],
        samples[n * 99 / 100 - 1]
    );
}
fn main() -> Result<()> {
    let field = demonstration(1.).unwrap();
    let env = OceanRef {
        field: &field,
        wind: V::X * 6.,
    };
    println!("operation,count,median_ns,p95_ns,p99_ns");
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        let v = d.build(Resolution::LIVE)?;
        let name = |s: &str| format!("{}_{s}", d.revision);
        measure(&name("generate"), 300, || {
            d.build(black_box(Resolution::LIVE)).unwrap()
        });
        measure(&name("clip"), 1000, || {
            v.mesh.submerged(black_box(Pose::default()))
        });
        let mut out = vec![Sample::default(); v.mesh.vertices.len()];
        measure(&name("sample"), 1000, || {
            env.batch(&v.mesh.vertices, black_box(1.), &mut out)
                .unwrap()
        });
        let mut state = State::default();
        measure(&name("advance"), 10000, || {
            state
                .advance(
                    v.mass,
                    black_box(Wrench {
                        force: V::X,
                        torque: V::Y,
                    }),
                    0.01,
                )
                .unwrap();
            state
        });
        let mut sim = Simulation::new(v, &env)?;
        measure(&name("forces"), 1000, || sim.forces(&env).unwrap());
        measure(&name("step"), 1000, || sim.step(&env, 0.01).unwrap());
    }
    Ok(())
}
