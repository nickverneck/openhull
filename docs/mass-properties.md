# Loading

A Load is a uniform box with a named role and a rigid pose centered on its CG. Total M = Σm, G = Σmr/M. With local side lengths a,b,c the central inertia is m/12 times diag(b²+c², a²+c², a²+b²). Rotate as RIRᵀ and add m((d·d)I − ddᵀ) for d = r − G. Components with nonpositive dimensions or mass and noninvertible aggregate tensors are rejected.

Reference mass is the STUDY volume below zero multiplied by 1025 kg/m³. Each reference puts all longitudinal mass centroids at the corresponding computed LCB to start in trim. Ballast fractions are 32%, 7% and 9% at y = −1.68 m. The rig takes 2% at 7.38 m and payload 4% at 1.2 m. The balance is an equivalent outfit box at 0.48 m. These are illustrative inertia and CG budgets. They do not resolve the actual shell, rig or hardware weights. Edits retain the original loading unless loads are changed explicitly.

Move a Load and rebuild before a new trial. Tanks, batteries and crew can be approximated by boxes. Internal transfer, tank free surface, flooding and continuous changes to momentum are absent.
