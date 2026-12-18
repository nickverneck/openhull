use super::*;

/// Vertex with signed vertical immersion. Positive below local surface.
#[derive(Clone, Copy, Default)]
pub(crate) struct Wet(pub V, pub f64);
/// Clip a triangle against linearly interpolated depth. No cap is necessary
/// for signed tetrahedra with apex on the flat reference plane.
pub(crate) fn clip(t: [Wet; 3], mut visit: impl FnMut([Wet; 3])) {
    let mut out = [Wet::default(); 4];
    let mut n = 0;
    let mut a = t[2];
    for b in t {
        if (a.1 > 0.) != (b.1 > 0.) {
            out[n] = Wet(a.0.lerp(b.0, a.1 / (a.1 - b.1)), 0.);
            n += 1;
        }
        if b.1 > 0. {
            out[n] = b;
            n += 1
        }
        a = b;
    }
    for i in 2..n {
        visit([out[0], out[i - 1], out[i]])
    }
}
#[derive(Default, Debug, Clone, Copy)]
pub struct Submerged {
    pub volume: f64,
    pub wetted: f64,
    pub first: V,
    pub area: f64,
    plane_first: V,
    plane_second: V,
}
impl Submerged {
    pub fn buoyancy_center(self) -> Option<V> {
        (self.volume > 1e-12).then(|| self.first / self.volume)
    }
    pub fn flotation(self) -> Result<V> {
        if self.area < 1e-10 {
            return Err(Error::NoWaterplane);
        }
        Ok(self.plane_first / self.area)
    }
    /// Central integrals of x² and z² in m⁴, for transverse and longitudinal BM.
    pub fn moments(self) -> Result<(f64, f64)> {
        let f = self.flotation()?;
        let central = self.plane_second - self.area * f * f;
        Ok((central.x, central.z))
    }
}
impl Mesh {
    /// World Y=0. Use a local horizontal origin near the hull for numerical accuracy.
    pub fn submerged(&self, pose: Pose) -> Submerged {
        let mut s = Submerged::default();
        for face in &self.faces {
            clip(
                face.map(|i| {
                    let p = pose.point(self.vertices[i]);
                    Wet(p, -p.y)
                }),
                |tri| {
                    let [a, b, c] = tri.map(|v| v.0);
                    let da = (b - a).cross(c - a) * 0.5;
                    let dv = a.dot(da) / 3.;
                    let sum = a + b + c;
                    s.volume += dv;
                    s.first += dv * sum / 4.;
                    s.wetted += da.length();
                    // Vertical projection of the wet shell has opposite sign to the cap.
                    s.area -= da.y;
                    s.plane_first -= da.y * sum.with_y(0.) / 3.;
                    s.plane_second -= da.y * (sum * sum + a * a + b * b + c * c) / 12.;
                },
            )
        }
        s
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Equilibrium {
    pub pose: Pose,
    pub heel: f64,
    pub trim: f64,
    pub draft: f64,
    /// Lowest deck edge height. Falls back to highest point on unmarked meshes.
    pub freeboard: f64,
    pub submerged: Submerged,
    pub displaced_kg: f64,
    pub cb: V,
    pub cg: V,
    pub gm_t: f64,
    pub gm_l: f64,
    /// Signed resisting arm about world +Z. Positive for positive stable heel.
    pub gz: f64,
}
impl Equilibrium {
    pub fn residual(self, mass: Mass, g: f64) -> (V, V) {
        let lift = V::Y * (self.displaced_kg * g);
        (lift - V::Y * (mass.kg * g), (self.cb - self.cg).cross(lift))
    }
}
/// Flat water at zero. Heel about Z then trim about X. Both in radians.
pub struct Statics<'a> {
    pub mesh: &'a Mesh,
    pub mass: Mass,
    pub density: f64,
}
impl Statics<'_> {
    /// Constrain heel and trim. Solve displacement with safeguarded Newton iterations.
    pub fn at(&self, heel: f64, trim: f64) -> Result<Equilibrium> {
        let q = Rot::from_rotation_x(trim) * Rot::from_rotation_z(heel);
        let target = self.mass.kg / self.density;
        if !target.is_finite() || target <= 0. || !q.is_normalized() {
            return Err(Error::InvalidDesign);
        }
        let (bottom, top) = self
            .mesh
            .vertices
            .iter()
            .map(|&v| (q * v).y)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| {
                (a.min(y), b.max(y))
            });
        let (mut lo, mut hi) = (-top, -bottom);
        if lo >= hi {
            return Err(Error::BadMesh);
        }
        let mut y = 0f64.clamp(lo, hi);
        for _ in 0..64 {
            let pose = Pose { p: V::Y * y, q };
            let submerged = self.mesh.submerged(pose);
            let diff = submerged.volume - target;
            if diff.abs() < 1e-10 * target {
                let cb = submerged.buoyancy_center().ok_or(Error::NoWaterplane)?;
                let cg = pose.point(self.mass.cg);
                let (it, il) = submerged.moments()?;
                return Ok(Equilibrium {
                    pose,
                    heel,
                    trim,
                    draft: -bottom - y,
                    freeboard: self
                        .mesh
                        .deck_edge
                        .iter()
                        .map(|&i| pose.point(self.mesh.vertices[i]).y)
                        .fold(top + y, f64::min),
                    submerged,
                    displaced_kg: submerged.volume * self.density,
                    cb,
                    cg,
                    gm_t: cb.y - cg.y + it / submerged.volume,
                    gm_l: cb.y - cg.y + il / submerged.volume,
                    gz: cg.x - cb.x,
                });
            }
            if diff > 0. {
                lo = y
            } else {
                hi = y
            }
            let next = y + diff / submerged.area;
            y = if next > lo && next < hi {
                next
            } else {
                (lo + hi) / 2.
            };
        }
        if lo == -top {
            Err(Error::Overloaded)
        } else {
            Err(Error::NoConvergence)
        }
    }
    /// Local zero-moment root near upright. Does not guarantee stable equilibrium.
    pub fn solve(&self) -> Result<Equilibrium> {
        let (mut h, mut t) = (0., 0.);
        let arms = |e: Equilibrium| (e.gz, e.cb.z - e.cg.z);
        for _ in 0..16 {
            let e = self.at(h, t)?;
            let (x, z) = arms(e);
            if x.hypot(z) < 1e-8 {
                return Ok(e);
            }
            let d = 1e-5;
            let (a, c) = arms(self.at(h + d, t)?);
            let (b, f) = arms(self.at(h, t + d)?);
            let (a, b, c, f) = (a - x, b - x, c - z, f - z);
            let det = a * f - b * c;
            if det.abs() < 1e-20 {
                break;
            }
            h -= (d * (x * f - b * z) / det).clamp(-0.2, 0.2);
            t -= (d * (a * z - x * c) / det).clamp(-0.2, 0.2);
        }
        Err(Error::NoConvergence)
    }
}
