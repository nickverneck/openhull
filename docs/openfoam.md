# Optional OpenFOAM path

`./dev foam` delegates installation discovery to the external Okeanous process module. This session found no blockMesh, interFoam or foamRun on PATH and no version. No solver ran. `./dev foam /absolute/path/to/trusted/case` can invoke a discovered interFoam in a prepared case with a system/controlDict. It creates log.naval-interFoam and refuses to replace a prior log. Execute only trusted cases in an isolated working copy. This launcher path has not been exercised with a solver. The adapter is feature gated and includes no GPL solver code.

## Vessel workflow to develop

1. Record distribution, version, case revision, geometry hash and axes. Convert (x,y,z) to (x,−z,y) for east, north, up. Independently inspect surface normals, waterline and appendage gaps. Add an independently imported meshing export.
2. Build a prescribed-speed calm-water tank first. Establish blockage and domain convergence. Benchmark mesh layers and free-surface refinement with snappyHexMesh. Compare three meshes and three time steps. Record boundaries, schemes, turbulence model, wall treatment, Courant settings, residuals, averaging window, convergence thresholds, wall time and uncertainty.
3. Select a multiphase solver specific to the installed distribution. Integrate pressure and viscous loads separately using [OpenFOAM force postprocessing](https://doc.openfoam.com/2306/tools/post-processing/function-objects/forces/forceCoeffs/). Transform to a common CG and check pressure units and hydrostatic contributions. Compare displacement, trim and resistance with measured references.
4. Add free heave and pitch, dynamic six-axis motion, then multihull and foil trials. Reuse Okeanous environmental cases and extraction. General solver acceleration is independent work.
