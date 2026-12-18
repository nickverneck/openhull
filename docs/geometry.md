# Geometry

Design JSON stores ordered half-sections, rigid hull poses, mass elements, lifting surfaces and mast height. The [generator](hull-generation.md) tessellates an engineering definition on demand. The render and study views share a fine resolution. The live pressure mesh is independently tessellated. Load properties do not change with tessellation.

Mesh::validate checks indices, repeated directed edges, closed vertex fans, minimum edge and triangle sizes, finite positive signed volume and used vertices. The volume is Σ a·((b−a)×(c−a))/6 over outward oriented faces. Loft input requires increasing parallel planes and one positive revolution about each section mean. This rejects crossed or inverted station polygons. Symmetric hull sides use mirrored diagonals and monotone offsets. Bounding-box overlap rejects assemblies conservatively, including some separated oblique hulls. Arbitrary edited triangle soups have no general triangle-intersection certificate. Continuity is positional with piecewise facets. Curvature fairness, manufacturing clearances, and CAD tolerances remain open.

OBJ uses meters and the engineering axes. Independent Trimesh import runs without vertex repair. Only displacement hulls are exported. The rigid loads and appendage definitions remain in JSON. STEP, STL, GLB, VTK, collision, CFD and shell-element exports are unverified and unavailable.
