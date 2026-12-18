# Lifting surfaces

Local incoming flow is fluid velocity minus CG velocity minus ω×r. Remove the spanwise component, then resolve incidence α using atan2 across and along the rotated chord. With AR = span²/area and a = sin α, the illustrative curve is

```text
slope = 2π AR / (AR + 2)
CL = slope a cos α / (1 + (a/stall)⁴)^0.35
CD_profile = CD0 + 1.25 a²
CD_induced = CL² / (π 0.8 AR)
```

The last term follows the [finite-wing induced drag relation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/induced-drag-coefficient/). Efficiency 0.8, stall scale and profile drag are assumptions. Along-flow drag and perpendicular lift in the direction span × flow multiply ρ |flow|² area active_fraction / 2. Each resulting force contributes r×F about CG. The wind tunnel example sweeps one incidence at a time at 6 m/s. Its reported moments use the design origin. These are synthetic polar curves with qualitative stall decay and no measured coefficients.
