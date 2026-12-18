# Getting started

Run commands from `/home/nick/dev/rust/naval-sdk`. Rustup reads the pinned stable 1.100.1 toolchain. The native integration needs the Linux build prerequisites for Bevy, X11 and a functioning GPU driver. The checked build used Arch Linux x86-64. The browser build needs Python 3 and the following tools.

```sh
rustup target add wasm32-unknown-unknown --toolchain 1.100.1
cargo install wasm-bindgen-cli --version 0.2.130 --locked
npm ci --prefix web
./dev validate
./dev package
./dev serve
```

With the server running, execute `./dev smoke`, `./dev xr` or `./dev benchmark` in another terminal. Chromium defaults to /usr/bin/chromium. Override CHROMIUM if necessary. The tests default to software WebGL. See [XR](xr-integration.md).

## External consumer

In a separate Rust 2024 binary add this dependency.

```toml
[dependencies]
naval-sdk = { path = "/home/nick/dev/rust/naval-sdk" }
```

Use the following as src/main.rs.

```rust
use naval_sdk::{Conditions, Design, Resolution, Simulation, V};

fn main() -> naval_sdk::Result<()> {
    let mut design = Design::catamaran();
    design.hulls[1].pose.p.x += 0.1;
    let vessel = design.build(Resolution::LIVE)?;
    let sea = Conditions { wind: V::X * 6., ..Default::default() };
    let equilibrium = vessel.statics(sea.density).solve()?;
    println!("Hull draft {:.3} m", equilibrium.draft);
    let mut sim = Simulation::new(vessel, &sea)?;
    for _ in 0..100 {
        sim.step(&sea, 0.01)?;
    }
    println!("Velocity {:?} m/s", sim.state.velocity);
    Ok(())
}
```

## Desktop controls

`./dev native` starts aboard in waves. `./dev designer` starts paused in flat water. Use V for deck or exterior, A/D to orbit, C to cycle the three references, H for horizon stabilization, arrows up/down for sheet, left/right for rudder, Space for pause, P for one paused step and R for reset. The window title includes dynamic state and the last static calculation. Static values are for flat water.

In Designer, W toggles a raised section display. Orange traces mark the design waterline. Orange and teal spheres mark mass and buoyancy centers. B/N increase/decrease breadth, =/− adjust spacing, U/J move ballast vertically, T/G scale sail area and K/M scale submerged surface areas. An edit restarts the vessel. S overwrites output/design.json and output/design.obj, L loads that JSON. Edit hull arrays and poses there for custom arrangements. The deck furniture and mast visualization assume the reference layouts.

![Catamaran section display after editing](images/sections.png)

## Reproduction

`./dev lab` writes numbered trial JSON and CSV under output. `./dev lab output/trial0.json` runs a single trial and writes index zero. Preserve source trials elsewhere before starting new runs. `./dev waves` prints paired calm and wave histories. `./dev measure` prints release timings. `python benchmarks/run.py` refreshes local CPU baselines. Commands writing CSV to stdout can be redirected.
