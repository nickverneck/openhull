use naval_sdk::*;
fn main() -> Result<()> {
    println!("design,bilge,kg,draft,freeboard,CB_y,CG_y,GM_t,GM_l,area,wetted,trim_rad");
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        for r in [Resolution::LIVE, Resolution::STUDY] {
            let v = d.build(r)?;
            let e = v.statics(1025.).solve()?;
            println!(
                "{},{},{:.3},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6},{:.6}",
                d.revision,
                r.bilge,
                v.mass.kg,
                e.draft,
                e.freeboard,
                e.cb.y,
                e.cg.y,
                e.gm_t,
                e.gm_l,
                e.submerged.area,
                e.submerged.wetted,
                e.trim
            );
        }
    }
    Ok(())
}
