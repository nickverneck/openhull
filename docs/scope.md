# Scope by fidelity

| Level | Available quantities | Evidence |
|---|---|---|
| 0 | Flat-water displacement, wetted area, waterplane moments, CB, CF, GM, equilibrium, GZ | Analytical and convergence tests |
| 1 | Pose, velocities, pressure, normal damping, friction, form allowance, sail and foil loads, thrust | Numerical cross-checks and observed simulator behavior |
| 2 | Added mass, radiation, diffraction, unsteady foil response | Planned |
| 3 | Optional external process discovery and trusted case launch | Discovery tested, no solver results |
| 4 | Learned surrogates | Deferred |

Use Design::build at LIVE or STUDY resolution and feed the result to Statics or Simulation. A resolution change alone does not raise the physical fidelity. Naval Lab is currently a parallel command-line experiment runner. Charts are generated offline. Only the vessel host and designer are interactive.
