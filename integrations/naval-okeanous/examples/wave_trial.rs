//! Paired test with identical wind, rudder history and fixed step.
use naval_okeanous::*;
use naval_sdk::*;
fn main() -> Result<()> {
    println!("waves,t,heave,roll,pitch,yaw,speed,rudder,trim");
    let d = Design::monohull();
    for waves in [false, true] {
        let field = if waves {
            demonstration(1.).unwrap()
        } else {
            okeanous::Analytical::new(Default::default(), &[]).unwrap()
        };
        let env = OceanRef {
            field: &field,
            wind: V::X * 6.,
        };
        let mut sim = Simulation::new(d.build(Resolution::LIVE)?, &env)?;
        let initial = sim.state.cg.y;
        for step in 0..3000 {
            sim.controls.rudder = if (1500..1800).contains(&step) {
                0.16
            } else {
                0.
            };
            if step == 2000 {
                sim.controls.trim = 0.65
            }
            sim.step(&env, 0.01)?;
            if step % 10 == 9 {
                let s = sim.state;
                let forward = s.q * V::NEG_Z;
                let up = s.q * V::Y;
                let right = s.q * V::X;
                let yaw = (-forward.x).atan2(-forward.z);
                let pitch = forward.y.asin();
                let roll = right.y.atan2(up.y);
                println!(
                    "{waves},{:.1},{:.6},{roll:.6},{pitch:.6},{yaw:.6},{:.6},{},{}",
                    s.seconds,
                    s.cg.y - initial,
                    s.velocity.length(),
                    sim.controls.rudder,
                    sim.controls.trim
                );
            }
        }
    }
    Ok(())
}
