use naval_sdk::*;
fn main() -> Result<()> {
    println!("id,speed,re,fn,wetted,displaced_kg,heel_deg,trim_deg,friction,form,viscous_N");
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        let v = d.build(Resolution::STUDY)?;
        for heel in [0f64, 10.] {
            let e = v.statics(1025.).at(heel.to_radians(), 0.)?;
            for i in 0..=12 {
                let u = i as f64 / 4.;
                let r = resistance(u, v.length, e.submerged.wetted, 1025., 9.81, 0.12);
                println!(
                    "{},{u},{:.0},{:.5},{:.4},{:.3},{heel},0,{:.4},{:.4},{:.4}",
                    d.revision,
                    r.re,
                    r.froude,
                    e.submerged.wetted,
                    e.displaced_kg,
                    r.friction,
                    r.form,
                    r.total()
                );
            }
        }
    }
    Ok(())
}
