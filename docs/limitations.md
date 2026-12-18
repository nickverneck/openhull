# Current limitations

- Research alpha. Hydrostatic reference tests and model cross-checks support the numerical implementation. There are no measured sea trials, class approvals or certified engineering analyses.
- Symmetric sections, finite ends, linear station interpolation and an intentionally conservative assembly overlap rule. No general self-intersection, curvature or manufacturing certificate. Only OBJ import was independently checked.
- Approximate inertia boxes. No shell integration, real scantlings, flooded compartments or moving internal fluids. Appendage buoyancy and exact structural placement are absent.
- Static analysis assumes closed decks and constant density. Dynamic pressure head, normal damping, resistance and polar curves require independent calibration. No added mass, wave resistance, diffraction, ventilation or planing transition. VPP failures stay in the data.
- Desktop editing is a keyboard prototype. The rendered mast, furniture, fin locations and sail cloth are schematic. Rendering of arbitrary loaded designs is incomplete. The sliders and immersive sticks drive shared controls. Detailed diagnostics are on the host page. No in-headset numerical panel, native OpenXR test, physical headset or Apple Silicon result.
- A WebGL startup warning reported an Okeanous shader import before Bevy registered its dependency. Water rendered in captured desktop and stereo frames. Shader startup on other devices is unverified.
- No GPU physics parity test, browser CAD export, structural solver, CFD campaign or surrogate. Long-running optimization checkpoint/resume and multi-machine execution remain open.
