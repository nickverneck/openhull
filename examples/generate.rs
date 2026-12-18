use naval_sdk::{experiment::*, *};
use rand::{RngExt, SeedableRng, rngs::StdRng, seq::SliceRandom};
use rayon::prelude::*;
fn main() -> Result<()> {
    let n = std::env::args()
        .nth(1)
        .and_then(|a| a.parse().ok())
        .unwrap_or(2048usize);
    let seed = 73021;
    let mut rng = StdRng::seed_from_u64(seed);
    let base = Design::monohull();
    let limits = Limits {
        max_draft: 0.68,
        min_freeboard: 0.65,
        min_gm: 1.5,
        max_beam: 4.,
    };
    let start = std::time::Instant::now();
    // Latin hypercube draws happen before parallel work to keep trial IDs stable.
    let axes: [[f64; 2]; 3] = [[2.75, 4.2], [0.4, 0.8], [0.55, 1.4]];
    let variables = axes.map(|[lo, hi]| {
        let mut a: Vec<_> = (0..n)
            .map(|i| lo + (hi - lo) * (i as f64 + rng.random::<f64>()) / n as f64)
            .collect();
        a.shuffle(&mut rng);
        a
    });
    let design = |i: usize| {
        let mut d = base.clone();
        d.revision = format!("A-1/{seed}/{n}/{i}");
        let mut h = Hull::yacht(10.5, variables[0][i], variables[1][i], 0.88, 0.);
        h.exponent = variables[2][i];
        d.hulls[0] = h;
        d
    };
    let accepted: Vec<_> = (0..n)
        .into_par_iter()
        .filter_map(|i| {
            limits
                .evaluate(&design(i), Resolution::LIVE, 2.)
                .ok()
                .map(|s| (i, s))
        })
        .collect();
    let front = |a: &[(usize, Score)]| {
        pareto(
            &a.iter()
                .map(|(_, s)| [s.viscous_n, -s.gm])
                .collect::<Vec<_>>(),
        )
    };
    let selected = front(&accepted)?;
    let detailed: Vec<_> = selected
        .par_iter()
        .filter_map(|&j| {
            let i = accepted[j].0;
            limits
                .evaluate(&design(i), Resolution::STUDY, 2.)
                .ok()
                .map(|s| (i, s))
        })
        .collect();
    let final_ids = front(&detailed)?;
    let elapsed = start.elapsed().as_secs_f64();
    eprintln!(
        "n={n} accepted={} promoted={} refined={} final={} seconds={elapsed:.4} designs/s={:.1}",
        accepted.len(),
        selected.len(),
        detailed.len(),
        final_ids.len(),
        n as f64 / elapsed
    );
    println!(
        "parent,seed,count,index,beam,depth,exponent,gm_live,drag_live,gm_study,drag_study,pareto"
    );
    for (i, s) in &accepted {
        print!(
            "A-1,{seed},{n},{i},{:.6},{:.6},{:.6},{:.6},{:.6},",
            variables[0][*i], variables[1][*i], variables[2][*i], s.gm, s.viscous_n
        );
        if let Some(j) = detailed.iter().position(|(k, _)| k == i) {
            let r = detailed[j].1;
            println!("{:.6},{:.6},{}", r.gm, r.viscous_n, final_ids.contains(&j))
        } else {
            println!(",,false")
        }
    }
    Ok(())
}
