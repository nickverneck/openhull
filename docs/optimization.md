# Pareto search

Use experiment::pareto with finite vectors of minimization objectives. Point A dominates B if all A costs are no higher and at least one is lower. Exact ties remain. The reference screen uses [viscous N at 2 m/s, −GM in m]. A linear scan against each point generalizes the two-objective test inspected in local Generative Engineering without linking FEM into the vessel core. Complexity is quadratic.

The example evaluates 2,048 LIVE lofts and refines only nominally nondominated points at STUDY resolution. 978 passed screening, 104 were re-evaluated and 84 survived the second Pareto test. [Accepted designs](../validation/candidates.csv) include both sets of costs where measured. The refined front is conditional on that promotion rule. Mesh error could hide better points among discarded candidates.

Next measure discrepancies on randomly promoted rejected points, then add uncertainty bands and VPP and wave-trial screening. Adopt an existing evolutionary or Bayesian library only after evaluating license, deterministic seeding, constraints and checkpoint support. Reserve costly CFD for independently selected finalists. No ML models or trained surrogates are present.
