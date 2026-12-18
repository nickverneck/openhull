use super::*;
use std::collections::HashMap;
use std::fmt::Write;

/// From bow (-Z) to stern (+Z). Half breadth at y=0, depth below.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Station {
    pub z: f64,
    pub half: f64,
    pub depth: f64,
    pub sheer: f64,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hull {
    pub pose: Pose,
    pub stations: Vec<Station>,
    pub flare: f64,
    pub exponent: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Resolution {
    pub longitudinal: usize,
    pub bilge: usize,
}
impl Resolution {
    pub const LIVE: Self = Self {
        longitudinal: 16,
        bilge: 6,
    };
    pub const STUDY: Self = Self {
        longitudinal: 64,
        bilge: 20,
    };
}
impl Hull {
    /// Finite end sections avoid pinched stems. Variable rocker, elliptical sections.
    pub fn yacht(length: f64, beam: f64, draft: f64, freeboard: f64, x: f64) -> Self {
        let stations = (0..=16)
            .map(|i| {
                let u = i as f64 / 8. - 1.;
                Station {
                    z: u * length / 2.,
                    half: beam / 2. * (1. - u * u * (0.74 - 0.22 * u)),
                    depth: draft * (1. - 0.65 * u * u),
                    sheer: freeboard,
                }
            })
            .collect();
        Self {
            pose: Pose {
                p: V::X * x,
                ..Default::default()
            },
            stations,
            flare: 1.,
            exponent: 1.,
        }
    }
    pub fn mesh(&self, r: Resolution) -> Result<Mesh> {
        if !self.pose.valid()
            || !(0.4..=1.6).contains(&self.exponent)
            || !(0.6..=1.5).contains(&self.flare)
            || !(2..=256).contains(&r.bilge)
            || !(1..=4096).contains(&r.longitudinal)
            || self.stations.len() < 2
            || self.stations.len() > 4097
        {
            return Err(Error::InvalidDesign);
        }
        let mut rings = Vec::new();
        let n = self.stations.len() - 1;
        for (i, w) in self.stations.windows(2).enumerate() {
            let [a, b] = [w[0], w[1]];
            if b.z - a.z < 1e-5
                || [a, b].iter().any(|s| {
                    !s.z.is_finite()
                        || [s.half, s.depth, s.sheer]
                            .iter()
                            .any(|v| !v.is_finite() || *v < 1e-4)
                })
            {
                return Err(Error::InvalidDesign);
            }
            let steps = r.longitudinal.div_ceil(n);
            for j in 0..steps + usize::from(i == n - 1) {
                let t = j as f64 / steps as f64;
                let mix = |x, y| x * (1. - t) + y * t;
                let z = mix(a.z, b.z);
                let h = mix(a.half, b.half);
                let d = mix(a.depth, b.depth);
                let y = mix(a.sheer, b.sheer);
                let mut ring = vec![V::new(-h * self.flare, y, z)];
                for k in 0..=2 * r.bilge {
                    let theta = std::f64::consts::FRAC_PI_2 * (k as f64 / r.bilge as f64 - 1.);
                    let (s, c) = theta.sin_cos();
                    ring.push(V::new(
                        h * s.signum() * s.abs().powf(self.exponent),
                        -d * c.max(0.).powf(self.exponent),
                        z,
                    ));
                }
                ring.push(V::new(h * self.flare, y, z));
                rings.push(ring);
            }
        }
        let mut m = Mesh::loft(&rings)?;
        let width = rings[0].len();
        m.deck_edge = (0..rings.len())
            .flat_map(|j| [j * width, j * width + width - 1])
            .collect();
        for v in &mut m.vertices {
            *v = self.pose.point(*v)
        }
        Ok(m)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<V>,
    pub faces: Vec<[usize; 3]>,
    pub deck_edge: Vec<usize>,
}
impl Mesh {
    /// Equal-sized CCW rings in increasing Z, star-shaped about each end ring mean.
    pub fn loft(rings: &[Vec<V>]) -> Result<Self> {
        let n = rings.first().map_or(0, Vec::len);
        if n < 3 || rings.len() < 2 || rings.iter().any(|r| r.len() != n) {
            return Err(Error::BadMesh);
        }
        // Strictly ordered station planes cannot fold back along Z. Each
        // polygon must make one positive turn around its cap center.
        let mut last = f64::NEG_INFINITY;
        for ring in rings {
            let z = ring[0].z;
            if z <= last || ring.iter().any(|p| !p.is_finite() || p.z != z) {
                return Err(Error::BadMesh);
            }
            last = z;
            let center = ring.iter().copied().sum::<V>() / n as f64;
            let mut turn = 0.;
            for j in 0..n {
                let a = ring[j] - center;
                let b = ring[(j + 1) % n] - center;
                let cross = a.cross(b).z;
                if cross <= 0. {
                    return Err(Error::BadMesh);
                }
                turn += cross.atan2(a.dot(b));
            }
            if (turn - std::f64::consts::TAU).abs() > 1e-7 {
                return Err(Error::BadMesh);
            }
        }
        let mut m = Self {
            vertices: rings.concat(),
            faces: vec![],
            deck_edge: vec![],
        };
        let end = (rings.len() - 1) * n;
        for i in (0..end).step_by(n) {
            for k in 0..n {
                let a = i + k;
                let b = i + (k + 1) % n;
                // Mirror the diagonal across the keel. A uniform diagonal biases
                // the center of buoyancy of a symmetric, twisted loft.
                if k < n / 2 {
                    m.faces.extend([[a, b, b + n], [a, b + n, a + n]]);
                } else {
                    m.faces.extend([[a, b, a + n], [b, b + n, a + n]]);
                }
            }
        }
        for i in [0, end] {
            let mid = m.vertices.len();
            m.vertices
                .push(m.vertices[i..i + n].iter().copied().sum::<V>() / n as f64);
            for k in 0..n {
                let a = i + k;
                let b = i + (k + 1) % n;
                m.faces.push(if i == 0 { [mid, b, a] } else { [mid, a, b] });
            }
        }
        m.validate()?;
        Ok(m)
    }
    pub fn cuboid(size: V) -> Result<Self> {
        if size.min_element() <= 0. {
            return Err(Error::BadMesh);
        }
        let mut m = Self::loft(&[-1., 1.].map(|z| {
            [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
                .map(|(x, y)| V::new(x, y, z) * size / 2.)
                .to_vec()
        }))?;
        m.deck_edge = vec![2, 3, 6, 7];
        Ok(m)
    }
    pub fn bounds(&self) -> (V, V) {
        self.vertices.iter().fold(
            (V::splat(f64::INFINITY), V::splat(f64::NEG_INFINITY)),
            |(lo, hi), &v| (lo.min(v), hi.max(v)),
        )
    }
    /// Directed edge pairing, connected vertex fans, feature floor and orientation.
    pub fn validate(&self) -> Result<f64> {
        let mut edges = HashMap::with_capacity(self.faces.len() * 3);
        let mut degree = vec![0; self.vertices.len()];
        let mut vol = 0.;
        for &f in &self.faces {
            if f.iter().any(|&i| i >= degree.len()) {
                return Err(Error::BadMesh);
            }
            let [a, b, c] = f.map(|i| self.vertices[i]);
            let normal = (b - a).cross(c - a);
            if normal.length_squared() < 1e-22 {
                return Err(Error::BadMesh);
            }
            vol += a.dot(normal) / 6.;
            for j in 0..3 {
                let (s, t) = (f[j], f[(j + 1) % 3]);
                if self.vertices[s].distance_squared(self.vertices[t]) < 1e-14
                    || edges.insert((s, t), f[(j + 2) % 3]).is_some()
                {
                    return Err(Error::BadMesh);
                }
                degree[s] += 1;
            }
        }
        if !vol.is_finite() || vol <= 0. || degree.contains(&0) {
            return Err(Error::BadMesh);
        }
        let mut seen = vec![false; degree.len()];
        for &(s, t) in edges.keys() {
            if seen[s] {
                continue;
            }
            seen[s] = true;
            let mut u = t;
            for j in 1..=degree[s] {
                u = *edges.get(&(s, u)).ok_or(Error::BadMesh)?;
                if u == t {
                    if j != degree[s] {
                        return Err(Error::BadMesh);
                    }
                    break;
                }
            }
            // A boundary chain can consume the entire degree without closing.
            if u != t {
                return Err(Error::BadMesh);
            }
        }
        Ok(vol)
    }
    pub fn obj(&self) -> String {
        let mut out = String::new();
        for v in &self.vertices {
            writeln!(out, "v {} {} {}", v.x, v.y, v.z).unwrap()
        }
        for &[a, b, c] in &self.faces {
            writeln!(out, "f {} {} {}", a + 1, b + 1, c + 1).unwrap()
        }
        out
    }
    pub fn assembly(hulls: &[Hull], r: Resolution) -> Result<Self> {
        let mut m = Self::default();
        let mut boxes = vec![];
        if hulls.is_empty() {
            return Err(Error::InvalidDesign);
        }
        for hull in hulls {
            let part = hull.mesh(r)?;
            let (lo, hi) = part.bounds();
            if boxes
                .iter()
                .any(|&(a, b)| lo.cmple(b).all() && hi.cmpge(a).all())
            {
                return Err(Error::Overlap);
            }
            boxes.push((lo, hi));
            let offset = m.vertices.len();
            m.deck_edge
                .extend(part.deck_edge.iter().map(|i| i + offset));
            m.vertices.extend(part.vertices);
            m.faces
                .extend(part.faces.iter().map(|f| f.map(|i| i + offset)));
        }
        Ok(m)
    }
}
