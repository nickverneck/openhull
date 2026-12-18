use naval_sdk::*;
fn main() -> Result<()> {
    let env = Conditions {
        wind: V::X * 6.,
        ..Default::default()
    };
    println!("revision,t,x,y,z,speed,roll,pitch,yaw,drive,drag");
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        let mut sim = Simulation::new(d.build(Resolution::LIVE)?, &env)?;
        for i in 0..3000 {
            sim.controls.rudder = if (1500..1800).contains(&i) { 0.16 } else { 0. };
            let f = sim.step(&env, 0.01)?;
            if i % 100 == 99 {
                let s = sim.state;
                let (yaw, pitch, roll) = s.q.to_euler(glam::EulerRot::YXZ);
                println!(
                    "{},{:.2},{:.4},{:.4},{:.4},{:.4},{roll:.5},{pitch:.5},{yaw:.5},{:.2},{:.2}",
                    d.revision,
                    s.seconds,
                    s.cg.x,
                    s.cg.y,
                    s.cg.z,
                    s.velocity.length(),
                    -f.sails.force.z,
                    f.resistance.total()
                );
            }
        }
    }
    Ok(())
}
