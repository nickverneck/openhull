# Boundaries and frames

The root library owns design data, component masses, meshing, statics, applied loads and an integrator. The optional vpp feature uses the same forces in a steady residual. The experiment module carries trial initial conditions, controls, loads and constraints. See [geometry](geometry.md), [mass](mass-properties.md), [statics](hydrostatics.md), [stability](stability.md), [dynamics](vessel-dynamics.md) and [search](optimization.md).

The second Cargo workspace keeps even manifest resolution of sibling paths and Bevy out of independent builds. The naval-okeanous package adapts an OceanField. Naval Bridge is shared by the two Bevy binaries. The browser target alone links the pinned XR adapter. See [Okeanous](okeanous-integration.md) and [XR](xr-integration.md).

All lengths in m, seconds, kg, radians, N, Pa and N m. Right-handed XYZ. World X east, Y up, Z south. Vessel X starboard, Y up, Z aft. At identity the bow faces north along -Z. Body origin lies at the reference design waterline. Pose maps a local point to p + q times point. Positive Z roll lifts starboard. Positive X pitch lifts the bow. Positive Y yaw turns the bow to port. Displayed heading negates yaw. Apply static heel first and then trim. Dynamic orientation is a unit quaternion. Motion and wrenches use world axes and a CG reference. Render transforms convert to f32 only at the boundary.

## Dependency decisions

Lockfiles, checked manifests and actual builds establish the versions used here. The SDK uses glam 0.33.12 with serde for f64 math, matching Okeanous. Bevy 0.20.1 uses its own math version so the view converts through arrays. wgpu resolves to 30.0.2. nalgebra 0.35.0 (Apache-2.0) provides pivoted LU for the optional root solve. Rayon 1.12.0, rand 0.10.5 and proptest 1.12.0 are native development dependencies. The selected glam, Rayon, rand and proptest releases offer MIT or Apache-2.0. The lockfiles pin the tested dependency graph. No general maintenance or redistribution guarantee is implied.

[Rapier f64](https://docs.rs/crate/rapier3d-f64/latest) is a candidate for contacts and joints. A moment-based integrator allows direct testing of loads without collision world state. No collision engine or GPU physics backend is linked. Reassess batching after accounting for transfers and precision. Surface sampling dominated the current single-vessel timings.
