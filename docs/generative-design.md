# Reproducible candidates

`./dev search 2048` samples beam 2.75–4.2 m, design depth 0.4–0.8 m and exponent 0.55–1.4 for parent A-1. Length, mass elements, sail and appendages stay fixed. The hull is regenerated per record. ID combines parent, seed 73021, population size and index. A seeded StdRng draws one offset per stratum and shuffles each coordinate before parallel evaluation. Reproduce with the same lockfile and population size. CSV parameters are rounded for inspection.

A Limits screen requires valid geometry, positive longitudinal GM, beam ≤4 m, equilibrium hull draft ≤0.68 m, minimum deck clearance ≥0.65 m and transverse GM ≥1.5 m. The unchanged inertia budget may be unrealistic after large changes to beam. No cost, buildability, payload feasibility, structural or regulatory conclusions follow. See [optimization](optimization.md).
