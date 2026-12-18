# Motion

Simulation stores CG position and velocity, body-to-world orientation, world angular momentum and time. Initial pose comes from the mean-level static solve. Use forces() to retrieve separately accumulated world wrenches and add external forces before State::advance. The built-in thrust acts forward through CG.

For a clipped triangle with area vector A and immersion samples hᵢ, hydrostatic force is −ρgAΣhᵢ/3. The pressure center is (Σrᵢ + Σhᵢrᵢ/Σhᵢ)/4. In waves this approximates instantaneous vertical pressure head, interpolating surface elevation across faces. It lacks dynamic pressure and diffraction. Additional normal damping is −ρA vₙ(0.55 m/s + |vₙ|)/2 with vₙ relative to the current at each face centroid. This empirical term is uncalibrated and can double count part of the viscous resistance. The viscous wrench and gravity act at CG.

Symplectic Euler updates velocity and angular momentum from net force and torque. Advance CG with the new velocity. Recover ω = R I⁻¹ Rᵀ L using the prior rotation, left-multiply the incremental rotation exp(ω Δt) and renormalize. First order. Fixed mass and no added mass, memory, radiation damping or slamming. This is not an energy-conserving integrator. The 0.05 s API ceiling does not imply stability. Use 0.01 s for these references and verify convergence when changing a design.

See [Okeanous](okeanous-integration.md), [resistance](hydrodynamics.md), [sails](sails.md) and [foils](hydrofoils.md).
