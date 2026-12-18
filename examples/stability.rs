use naval_sdk::*;
fn main() -> Result<()> {
    println!("id,ballast_dx_m,heel_deg,gz_m,restoring_Nm,draft_m");
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        for dx in [0., 0.25] {
            let mut d = d.clone();
            d.loads[1].pose.p.x += dx;
            let v = d.build(Resolution::STUDY)?;
            for i in -3..=36 {
                let heel = (i * 5) as f64;
                let e = v.statics(1025.).at(heel.to_radians(), 0.)?;
                println!(
                    "{},{dx},{heel},{:.6},{:.3},{:.5}",
                    d.revision,
                    e.gz,
                    e.gz * v.mass.kg * 9.81,
                    e.draft
                );
            }
        }
    }
    Ok(())
}
