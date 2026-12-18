use naval_sdk::*;
fn main() {
    let d = Design::monohull();
    println!(
        "wind,twa,sheet_deg,speed,vmg_upwind,leeway_deg,heel_deg,rudder_deg,force_error_N,moment_error_Nm,status"
    );
    for ws in [4., 6., 8.] {
        for angle in (30..=180).step_by(10) {
            let a = (angle as f64).to_radians();
            let wind = V::new(a.sin(), 0., a.cos()) * ws;
            let sheet = (a * 0.58).min(1.53);
            match vpp::solve(&d, wind, sheet) {
                Ok(p) => {
                    let w = p.forces.total();
                    println!(
                        "{ws},{angle},{:.3},{:.5},{:.5},{:.5},{:.5},{:.5},{:.6},{:.6},ok",
                        sheet.to_degrees(),
                        p.velocity.length(),
                        -p.velocity.dot(wind) / ws,
                        p.leeway.to_degrees(),
                        p.heel.to_degrees(),
                        p.rudder.to_degrees(),
                        w.force.length(),
                        w.torque.length()
                    );
                }
                Err(e) => println!("{ws},{angle},{:.3},,,,,,,,{e:?}", sheet.to_degrees()),
            }
        }
    }
}
