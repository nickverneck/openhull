use naval_sdk::*;
fn case() -> (Simulation, Conditions) {
    let env = Conditions::default();
    let s = Simulation::new(Design::monohull().build(Resolution::LIVE).unwrap(), &env).unwrap();
    (s, env)
}
#[test]
fn analytical_forces() {
    let mut w = Wrench::default();
    w.apply(V::X, V::Y);
    assert_eq!(w.torque, -V::Z);
    let r = resistance(1.19, 10., 12., 1000., 9.81, 0.1);
    assert!((r.re - 1e7).abs() < 1e-6 && (r.cf - 0.003).abs() < 1e-12);
    assert!((r.froude - 1.19 / 98.1f64.sqrt()).abs() < 1e-12);
    assert!((r.friction - 25.4898).abs() < 1e-8);
    let foil = Surface::vertical(Kind::Keel, 2., 2., V::ZERO);
    let drag = foil.force(V::Z, 1000., 0.);
    assert!((drag - V::Z * 9.).length() < 1e-10);
    let f = foil.force(V::Z, 1000., 0.12);
    assert!(f.x < 0. && f.z > 9.);
    assert!((foil.force(V::Z * 2., 1000., 0.12) - 4. * f).length() < 1e-9);
}
#[test]
fn pressure_matches_clipped_volume() {
    let (mut sim, env) = case();
    assert_eq!(env.sample(-V::Y, 0.).unwrap().gauge_pa, Some(1025. * 9.81));
    for h in [0., 0.17, -0.43] {
        sim.state.q = Rot::from_rotation_z(h) * Rot::from_rotation_x(0.04);
        let w = sim.forces(&env).unwrap().pressure;
        let v = sim.vessel();
        let a = v.mesh.submerged(sim.state.pose(v.mass));
        let lift = V::Y * a.volume * env.density * env.gravity;
        assert!((w.force - lift).length() < 1e-7);
        assert!(
            (w.torque - (a.buoyancy_center().unwrap() - sim.state.cg).cross(lift)).length() < 1e-7
        );
    }
}
#[test]
fn momentum_energy_and_step() {
    let m = Mass::assemble(&[Load::new("cube", 12., V::ONE, V::ZERO)]).unwrap();
    let mut s = State {
        velocity: V::X,
        angular_momentum: V::Z,
        ..Default::default()
    };
    for _ in 0..1000 {
        s.advance(m, Wrench::default(), 0.001).unwrap()
    }
    assert!((s.kinetic(m) - 6.25).abs() < 1e-10);
    assert_eq!(s.angular_momentum, V::Z);
    assert!((s.cg - V::X).length() < 1e-10);
    assert!(s.q.angle_between(Rot::from_rotation_z(0.5)) < 1e-7);
    assert!(s.advance(m, Wrench::default(), 0.).is_err())
}
#[test]
fn replay_and_convergence() {
    let (mut s, mut env) = case();
    env.wind = V::X * 6.;
    let initial = s.state;
    let mut run = |n| {
        s.state = initial;
        for _ in 0..n {
            s.step(&env, 1. / n as f64).unwrap();
        }
        s.state
    };
    let a = run(50);
    assert_eq!(a, run(50));
    let b = run(100);
    let c = run(200);
    assert!(b.cg.distance(c.cg) < 0.6 * a.cg.distance(b.cg));
}
#[test]
fn live_resolution() {
    for d in [Design::monohull(), Design::catamaran(), Design::trimaran()] {
        assert_eq!(
            d.json().unwrap(),
            Design::parse(&d.json().unwrap()).unwrap().json().unwrap()
        );
        let a = d.build(Resolution::LIVE).unwrap();
        let b = d.build(Resolution::STUDY).unwrap();
        let volume = |v: &Vessel| v.mesh.submerged(Pose::default()).volume;
        assert!((volume(&a) / volume(&b) - 1.).abs() < 0.012);
        let eq = |v: &Vessel| v.statics(1025.).solve().unwrap();
        assert!((eq(&a).gm_t / eq(&b).gm_t - 1.).abs() < 0.01);
        assert_eq!(a.mass.inertia, b.mass.inertia);
    }
}
#[cfg(feature = "vpp")]
#[test]
fn steady_residual() {
    let p = vpp::solve(&Design::monohull(), V::X * 6., 0.91).unwrap();
    let w = p.forces.total();
    assert!(p.forward > 0. && w.force.length() < 0.01 && w.torque.length() < 0.11);
}
