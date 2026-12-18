use super::*;
/// Uniform rectangular mass element. Size is in local axes, origin at element CG.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Load {
    pub name: String,
    pub kg: f64,
    pub size: V,
    pub pose: Pose,
}
impl Load {
    pub fn new(name: &str, kg: f64, size: V, p: V) -> Self {
        Self {
            name: name.into(),
            kg,
            size,
            pose: Pose {
                p,
                ..Default::default()
            },
        }
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Mass {
    pub kg: f64,
    pub cg: V,
    pub inertia: Mat,
}
fn complement(v: V) -> Mat {
    Mat::IDENTITY * v.length_squared() - Mat::from_cols(v * v.x, v * v.y, v * v.z)
}
impl Mass {
    /// Aggregate central inertia in the assembly axes, including products of inertia.
    pub fn assemble(parts: &[Load]) -> Result<Self> {
        let kg = parts.iter().map(|l| l.kg).sum::<f64>();
        if !kg.is_finite() || kg <= 0. {
            return Err(Error::InvalidMass);
        }
        let cg = parts.iter().map(|l| l.pose.p * l.kg).sum::<V>() / kg;
        let mut inertia = Mat::ZERO;
        for l in parts {
            if !l.pose.valid() || l.kg <= 0. || !l.size.is_finite() || l.size.min_element() <= 0. {
                return Err(Error::InvalidMass);
            }
            let r = Mat::from_quat(l.pose.q);
            let d = l.size * l.size;
            let local = Mat::from_diagonal((V::splat(d.element_sum()) - d) / 12.);
            inertia += (r * local * r.transpose() + complement(l.pose.p - cg)) * l.kg;
        }
        if !inertia.inverse().is_finite() {
            return Err(Error::InvalidMass);
        }
        Ok(Self { kg, cg, inertia })
    }
}
