# Experimental VPP

Enable the vpp feature. vpp::solve takes a design, true wind velocity and fixed sheet angle. It makes no time steps. It holds vessel heading at −Z and solves six balance equations for forward and transverse speeds, CG height offset, heel, pitch and rudder. The residual is [Fz,Fx,Fy,Mz/L,Mx/L,My/L]. A numerical Jacobian, LU solve and backtracking seek a residual norm below 0.01 N in 24 iterations. Bounds reject reverse speed and large leeway, helm and inclination. The fixed initial guess can miss branches.

In the example, wind velocity is U(sin θ,0,cos θ), sheet = min(0.58θ,1.53) rad and upwind VMG = −v·wind/U. Three wind speeds and sixteen true wind angles produce 48 cases. At 4 m/s the 30° and 40° trials did not converge. At 6 and 8 m/s the 30° trials did not converge. No interpolation across missing angles was used. The remaining solutions satisfy a numerical residual for uncalibrated models. There is no measured polar comparison.
