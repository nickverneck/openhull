# Viscous resistance

The [ITTC correlation line](https://ittc.info/media/1219/75-02-02-02.pdf) gives Cf = 0.075/(log10 Re − 2)². Re = |U|L/ν and Fn = |U|/√(gL). The reference uses ν = 1.19×10⁻⁶ m²/s. Below Re 500,000 the model switches to a laminar plate approximation 1.328/√Re with zero at rest. This abrupt transition is a numerical convention and has a discontinuity. Computations use a hull-length proxy and total wetted shell area.

Friction = ρU²S Cf/2. The time step and tow example add a form allowance k = 0.12 times friction. The user can specify k in resistance(). The virtual tow uses fixed heel and trim, solves static heave, then sweeps speeds to 3 m/s. Columns distinguish form and friction. It excludes appendages, dynamic sinkage, residual wave-making and multihull interference. In motion an additional normal damping term also resists forward motion. The tow CSV is therefore only the viscous component of the simulation.

Holtrop–Mennen would require applicable displacement ship geometry and coefficients. The Delft series is the closer research target for yachts. Michell approaches could provide a slender-hull reference and Savitsky would require a distinct planing regime. None is implemented. No speed prediction here has a validated operating envelope.
