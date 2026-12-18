use naval_sdk::*;
use std::f64::consts::{PI, TAU};
fn near(x: f64, y: f64, tol: f64) {
    assert!((x - y).abs() < tol, "{x} != {y} ± {tol}")
}
#[test]
fn barge() {
    let size = V::new(4., 2., 10.);
    let mesh = Mesh::cuboid(size).unwrap();
    let mut mass = Mass::assemble(&[Load::new("box", 41000., size, V::ZERO)]).unwrap();
    let s = Statics {
        mesh: &mesh,
        mass,
        density: 1025.,
    };
    let e = s.solve().unwrap();
    let w = e.submerged;
    near(e.draft, 1., 1e-10);
    near(e.cb.y, -0.5, 1e-10);
    near(w.wetted, 68., 1e-10);
    near(w.area, 40., 1e-10);
    near(e.gm_t, 5. / 6., 1e-10);
    near(e.gm_l, 47. / 6., 1e-10);
    assert!(w.flotation().unwrap().length() < 1e-10);
    for a in [-0.2f64, 0.01, 0.18] {
        let e = s.at(a, 0.).unwrap();
        near(e.gz, (5. / 6. + 2. / 3. * a.tan().powi(2)) * a.sin(), 1e-9);
        near(e.residual(mass, 9.81).1.z, -mass.kg * 9.81 * e.gz, 1e-5);
    }
    mass.cg = V::new(0.05, 0., 0.15);
    let e = Statics { mass, ..s }.solve().unwrap();
    let (f, t) = e.residual(mass, 9.81);
    assert!(f.length() < 1e-4 && t.length() < 0.01 && e.heel < 0. && e.trim > 0.);
    mass.kg *= 3.;
    assert!(matches!(
        Statics { mass, ..s }.solve(),
        Err(Error::Overloaded)
    ));
}
fn round(n: usize, sphere: bool) -> Mesh {
    let rings = (0..=if sphere { n / 2 } else { 1 })
        .map(|i| {
            let (z, r) = if sphere {
                ((i as f64 / (n / 2) as f64 - 0.5) * (PI - 0.002)).sin_cos()
            } else {
                (2. * i as f64 - 1., 1.)
            };
            (0..n)
                .map(|j| {
                    let (s, c) = (TAU * j as f64 / n as f64).sin_cos();
                    V::new(c * r, s * r, z)
                })
                .collect()
        })
        .collect::<Vec<_>>();
    Mesh::loft(&rings).unwrap()
}
#[test]
fn cylinder_sphere_converge() {
    for sphere in [false, true] {
        let (volume, y) = if sphere {
            (2. * PI / 3., -0.375)
        } else {
            (PI, -4. / (3. * PI))
        };
        let mut last = 1.;
        for n in [32, 64, 128, 256] {
            let m = round(n, sphere);
            let w = m.submerged(Pose::default());
            let err = (w.volume / volume - 1.).abs();
            println!("sphere={sphere} n={n} V={} rel_err={err}", w.volume);
            assert!(err < last * 0.27);
            last = err;
            near(w.buoyancy_center().unwrap().y, y, err);
        }
        assert!(last < 0.001)
    }
}
#[test]
fn separated_waterplanes_and_deck_clearance() {
    let single = Mesh::cuboid(V::new(1., 2., 8.)).unwrap();
    let mut twin = Mesh::default();
    for x in [-2., 2.] {
        let n = twin.vertices.len();
        twin.vertices
            .extend(single.vertices.iter().map(|&v| v + x * V::X));
        twin.faces
            .extend(single.faces.iter().map(|f| f.map(|i| i + n)));
        twin.deck_edge
            .extend(single.deck_edge.iter().map(|i| n + i));
    }
    let mass = Mass::assemble(&[Load::new("bridge", 16400., V::ONE, V::ZERO)]).unwrap();
    let statics = Statics {
        mesh: &twin,
        mass,
        density: 1025.,
    };
    let e = statics.solve().unwrap();
    near(e.submerged.area, 16., 1e-10);
    near(e.gm_t, 4. + 1. / 12. - 0.5, 1e-10);
    let h = 0.12f64;
    near(
        statics.at(h, 0.).unwrap().freeboard,
        h.cos() - 2.5 * h.sin(),
        1e-10,
    );
}
