# Hydrostatics

Statics uses a horizontal plane at world y = 0. Translate the frame to the mean surface before use. Each face is clipped by signed vertex immersion and the resulting polygon split into triangles. For oriented triangle a,b,c let A = (b−a)×(c−a)/2. Wetted area sums |A|. The signed tetrahedron has volume a·A/3 and centroid (a+b+c)/4. A closing cap on the plane contributes zero volume and first moment. The first moment divided by volume gives CB. Buoyant force is ρgV vertically through CB.

The missing cap has signed projected weights w = −A.y on the wet triangles. Integrate projected area Σw, first moments ΣwΣx/3 and second moments Σw((Σx)² + Σx²)/12. Repeat for z. Divide first moments by area for CF and translate the second moments to CF using the parallel-axis theorem. Distinct hulls contribute to the same waterplane, retaining their spacing. Work near the origin to reduce cancellation.

For prescribed angles, bracket the entire body between dry and submerged translations. Newton updates y by (V−M/ρ)/area and falls back to bisection outside the bracket. Stop below 1e−10 relative displacement residual. A fully immersed body lacks a unique floating draft. The coupled solve uses finite differences of the two horizontal arms at 1e−5 rad, with increments capped at 0.2 rad. It accepts arm norm below 1e−8 m. Inspect residual forces and moments independently. This solves calm, unloaded-water equilibrium with gravity alone.

Draft measures the lowest shell vertex. Freeboard measures the minimum marked deck-edge height. Generic unmarked meshes report top clearance instead. Neither includes separate appendages.
