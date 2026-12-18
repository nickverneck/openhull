# Sails

Kind::Sail uses [the shared polar](aerodynamics.md), air density 1.225 kg/m³, CD0 0.028 and stall scale 0.48. Positive sheet angle turns the trailing edge toward starboard. The three supplied references use 34 m² effective area, 11 m span and a 13 m mast. The assumed center of effort in body XYZ is (0, 5.85, 0.55) m.

The surface vector permits multiple elements with separate base poses and active fractions. Their trim offset is shared. Active fraction scales load without changing the center of effort. The graphical cloth has fixed curvature and rotates with trim. Camber, reef geometry, interaction, type-specific sail polars and deformation have no solver here.
