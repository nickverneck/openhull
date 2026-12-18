use super::*;
/// Geometry and loading are independent. Editing offsets doesn't implicitly change cargo.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Design {
    pub revision: String,
    pub hulls: Vec<Hull>,
    pub loads: Vec<Load>,
    pub surfaces: Vec<Surface>,
    pub mast_height: f64,
}
#[derive(Debug)]
pub struct Vessel {
    pub design: Design,
    pub mesh: Mesh,
    pub mass: Mass,
    pub length: f64,
}
impl Design {
    pub fn json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }
    pub fn parse(s: &str) -> serde_json::Result<Self> {
        serde_json::from_str(s)
    }
    pub fn build(&self, r: Resolution) -> Result<Vessel> {
        let mesh = Mesh::assembly(&self.hulls, r)?;
        let mass = Mass::assemble(&self.loads)?;
        if !self.mast_height.is_finite()
            || self.mast_height < 0.
            || self.surfaces.iter().any(|s| !s.valid())
        {
            return Err(Error::InvalidDesign);
        }
        let (lo, hi) = mesh.bounds();
        Ok(Vessel {
            design: self.clone(),
            mesh,
            mass,
            length: hi.z - lo.z,
        })
    }
    pub fn monohull() -> Self {
        Self::reference("A", vec![Hull::yacht(10.5, 3.6, 0.52, 0.88, 0.)], 0.32)
    }
    pub fn catamaran() -> Self {
        Self::reference(
            "B",
            [-2.25, 2.25]
                .map(|x| Hull::yacht(10.5, 1.2, 0.7, 0.88, x))
                .to_vec(),
            0.07,
        )
    }
    pub fn trimaran() -> Self {
        Self::reference(
            "C",
            vec![
                Hull::yacht(10.5, 2., 0.66, 0.88, 0.),
                Hull::yacht(8., 0.7, 0.25, 0.88, 3.),
                Hull::yacht(8., 0.7, 0.25, 0.88, -3.),
            ],
            0.09,
        )
    }
    fn reference(id: &str, hulls: Vec<Hull>, ballast: f64) -> Self {
        let mesh = Mesh::assembly(&hulls, Resolution::STUDY).unwrap();
        let w = mesh.submerged(Pose::default());
        let kg = w.volume * 1025.;
        let z = w.buoyancy_center().unwrap().z;
        let (lo, hi) = mesh.bounds();
        let loads = vec![
            Load::new(
                "structure and outfit",
                kg * (0.94 - ballast),
                V::new(hi.x - lo.x, 1.35, 9.6),
                V::new(0., 0.48, z),
            ),
            Load::new(
                "ballast",
                kg * ballast,
                V::new(0.35, 0.38, 1.8),
                V::new(0., -1.68, z),
            ),
            Load::new(
                "rig",
                kg * 0.02,
                V::new(0.15, 13., 0.15),
                V::new(0., 7.38, z),
            ),
            Load::new(
                "payload",
                kg * 0.04,
                V::new(1., 0.9, 2.),
                V::new(0., 1.2, z),
            ),
        ];
        let surfaces = vec![
            Surface::vertical(Kind::Sail, 34., 11., V::new(0., 5.85, 0.55)),
            Surface::vertical(Kind::Keel, 2., 1.5, V::new(0., -1.25, 0.)),
            Surface::vertical(Kind::Rudder, 0.72, 1.1, V::new(0., -0.85, 4.25)),
        ];
        Self {
            revision: format!("{id}-1"),
            hulls,
            loads,
            surfaces,
            mast_height: 13.,
        }
    }
}
impl Vessel {
    pub fn statics(&self, density: f64) -> Statics<'_> {
        Statics {
            mesh: &self.mesh,
            mass: self.mass,
            density,
        }
    }
}
