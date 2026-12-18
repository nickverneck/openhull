# Validation ledger

Local run on 2026-12-18. Use `./dev validate` for all-feature SDK tests, a real Okeanous test and the portable WASM library build. The two workspaces have separate lockfiles. Commands and baseline files are versioned. Tests use numerical tolerances rather than wall-time thresholds.

| Evidence | Observed checks |
|---|---|
| Geometry and mass | Analytical box volume, rotated inertia, displaced loads, overlap, open boundary and crossed-ring rejection. 48 generated section combinations check topology and transverse symmetry |
| Flat hydrostatics | 41,000 kg box in 1025 kg/m³ water, draft 1 m, CB y −0.5 m, wetted 68 m², GM_T 5/6 m, GM_L 47/6 m. Off-center load, overload, twin waterplane inertia and inclined deck clearance tests |
| Inclination | Wall-sided GZ at −0.2, 0.01 and 0.18 rad. Static moment checks. Triangular pressure integration agrees with displaced volume force and moment within 1e−7 N and N m at three roll settings |
| Curved shapes | Four polygon refinements. At 256 segments, relative half-cylinder volume error 0.0100% and hemisphere error 0.0251%. See [raw convergence](../validation/numerics.txt) |
| Physics mesh | Three references within 1.2% of study volume at fixed waterline, 1% of GM at equal mass and identical inertia. These bounds apply to the examples only |
| Motion | Constant angular momentum and kinetic energy for a torque-free isotropic body. Exact repeated state with fixed inputs. Position difference reduces by at least 40% when the 20/10 ms comparison becomes 10/5 ms |
| Loads | Hydrostatic pressure, transformed torque, Re, Fn, ITTC line, foil sign and speed-squared checks. VPP beam-reach root residual and Pareto tie handling |
| Integration | Real Okeanous samples and motion, separate Cargo consumer, desktop Vulkan rendering, interactive Designer edit/save/load via Xvfb, WASM and Chromium, two IWER eyes and restart |

Planar polynomial integrals use near-roundoff absolute tolerances at these scales. The curved meshes approximate a circle with chords. The sphere has small planar polar caps at ±(π−0.002)/2 latitude. The required error ratio below 0.27 allows small deviations from the expected factor 1/4. Timestep convergence is one trajectory check. No global convergence order for arbitrary multihull transitions is asserted.

## Independent checks

- Run `cargo run --release --example hull_generator`, then `uv run --with numpy==2.5.5 --with trimesh==5.2.5 validation/import_obj.py`. [Trimesh results](../validation/obj.txt) check positive volume, topology and winding without repair for each exported assembly.
- Run `bash validation/native.sh` in a graphical build environment with Vulkan, Xvfb, XTest and ImageMagick. It creates a separate X display, edits a catamaran, exports, reloads and switches to sections. Desktop and emulator screenshots are under images.
- Run `./dev waves` for the [paired histories](../validation/wave_trial.csv). At 0.1 s output intervals over 30 s the monohull CG moved vertically from −0.169 to +0.174 m relative to its initial level in waves, compared with −0.00123 to +0.00057 m in calm water. Wave roll ranged from −10.42° to +7.96° and pitch from −3.09° to +3.01°. Both runs had 6 m/s wind, a 0.16 rad helm pulse at 15–18 s and a trim change at 20 s.
- The trial JSON replay and same-seed population CSV reproduced byte for byte on this machine. No cross-architecture identity guarantee. Regenerate the summary chart with `uv run --with matplotlib==3.11.2 validation/plot.py`.

## Experimental evidence still needed

[TU Delft's dataset listing](https://research.tudelft.nl/en/datasets/data-underlying-the-publication-data-driven-models-for-yacht-hull/) identifies yacht model resistance and geometry descriptors. Verify original files, license, units, loading and component definitions before reuse. The [Wigley parabolic benchmark](https://eventos.upm.es/_files/_event/_59094/_editorFiles/file/EHF2021.pdf#page=53) offers an independent analytic target. Series 60, KCS, DTMB and public sailing polars have no verified local reference set. No benchmark dataset was imported. Large-ship validation would not establish yacht applicability.

The portable CI workflow runs formatting, Clippy, all-feature tests and a WASM build on a fresh checkout. These commands were exercised locally. The hosted workflow has not run. The local adapter tests also need the sibling Okeanous checkout.
