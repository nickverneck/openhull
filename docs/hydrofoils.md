# Keels, rudders and foils

Orient the surface pose to place its +Y span and +Z trailing chord in the body. Kind::Rudder adds the helm angle around the local span. Kind::Keel and Kind::Foil use the base orientation. The reference keel represents 2 m² over 1.5 m span. The rudder represents 0.72 m² over 1.1 m span at z = 4.25 m. The central fin on multihulls is an idealized equivalent surface.

These use [the shared polar](aerodynamics.md) with CD0 0.009 and stall scale 0.32. The wet check is binary at the load center. Missing flow velocity falls back to uniform current. No foil volume, surface-piercing integration, ventilation, cavitation or transient takeoff model is present. Direction and quadratic speed scaling are tested independently of performance.
