# Hull generation

For the supplied family u = 2z/L varies from −1 at bow to +1 at transom. Half breadth is B(1 − u²(0.74 − 0.22u))/2 and depth is T(1 − 0.65u²). The stem is truncated to keep a finite end polygon. Seventeen offsets define each yacht. Stations may be edited independently. Half breadth, depth and sheer interpolate linearly. Below the waterline x = b sign(sin θ)|sin θ|^e and y = −d cos^e θ over half a revolution from port to starboard. Topsides connect to ±b times flare. Deck and end caps close the shell.

LIVE uses a minimum of 16 longitudinal intervals and six subdivisions per bilge quadrant. STUDY requests 64 and twenty. Arbitrary station counts round up to a uniform integer subdivision per interval. Refining does not recover curvature absent in the offsets.

A is a 10.5 × 3.6 m cruiser with hull depth 0.52 m and a modeled fin reaching 2 m. B has two 10.5 × 1.2 m hulls 4.5 m apart with 0.7 m depth. C has a 10.5 × 2 m center hull and two 8 × 0.7 m outriggers at ±3 m. D is the 4 × 2 × 10 m XYZ validation block built with Mesh::cuboid. No validated hydrofoil craft is supplied.

Local Generative Engineering bb13d35 and the Formaweave working tree provide nalgebra-based assembly, implicit solids, surface nets, STL, structural grids, topology optimization, compute and FreeCAD tooling. Surface nets would require resampling these prescribed sections into voxels. The station loft keeps the offsets explicit. [Curvo](https://docs.rs/crate/curvo/latest) offers spline surfaces and lofting worth comparing with the piecewise model before adding CAD dependencies. Neither CAD bridge nor spline kernel is required to run this workspace.
