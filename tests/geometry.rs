use naval_sdk::*;
use proptest::prelude::*;

#[test]
fn box_mass_and_orientation() {
    let size = V::new(2., 4., 6.);
    let mut m = Mesh::cuboid(size).unwrap();
    assert!((m.validate().unwrap() - 48.).abs() < 1e-11);
    m.faces[0].swap(1, 2);
    assert!(m.validate().is_err());
    let mut a = Load::new("tank", 12., size, V::X);
    a.pose.q = Rot::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let mut b = a.clone();
    b.pose.p = -V::X;
    let mass = Mass::assemble(&[a, b]).unwrap();
    assert_eq!(mass.cg, V::ZERO);
    assert!(
        mass.inertia
            .abs_diff_eq(Mat::from_diagonal(V::new(80., 128., 64.)), 1e-10)
    );
}
#[test]
fn overlap_rejected() {
    let h = Hull::yacht(10., 2., 1., 1., 0.);
    assert!(matches!(
        Mesh::assembly(&[h.clone(), h], Resolution::LIVE),
        Err(Error::Overlap)
    ));
}
proptest! {
#![proptest_config(ProptestConfig::with_cases(48))]
#[test]
fn hulls(length in 3.0..30.,beam in 0.5..6.,draft in 0.2..2.,exponent in 0.5..1.5){
let mut h=Hull::yacht(length,beam,draft,0.7,0.);
h.exponent=exponent;
let m=h.mesh(Resolution::LIVE).unwrap();
prop_assert!(m.validate().unwrap()>0.);
prop_assert!(m.submerged(Pose::default()).buoyancy_center().unwrap().x.abs()<1e-10);
let (a,b)=m.bounds();
prop_assert!((a.x+b.x).abs()<1e-10);
}}
#[test]
fn crossed_station_rejected() {
    let ring = |z| {
        [(-1., -1.), (1., 1.), (1., -1.), (-1., 1.)]
            .map(|(x, y)| V::new(x, y, z))
            .to_vec()
    };
    assert!(Mesh::loft(&[ring(-1.), ring(1.)]).is_err())
}
#[test]
fn pareto_tradeoffs() {
    use naval_sdk::experiment::pareto;
    assert_eq!(
        pareto(&[[1., 1.], [2., 2.], [0., 3.], [1., 1.]]).unwrap(),
        [0, 2, 3]
    );
    assert!(pareto(&[[f64::NAN]]).is_err());
}
#[test]
fn positive_signed_volume_does_not_seal_an_open_face() {
    let triangle = Mesh {
        vertices: vec![V::X, V::Y, V::Z],
        faces: vec![[0, 1, 2]],
        deck_edge: vec![],
    };
    assert!(matches!(triangle.validate(), Err(Error::BadMesh)));
    let mut box_mesh = Mesh::cuboid(V::ONE).unwrap();
    box_mesh.faces.pop();
    assert!(box_mesh.validate().is_err());
}
