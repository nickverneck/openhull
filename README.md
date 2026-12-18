# Naval SDK

An experimental Rust 2024 vessel library, numerical lab and WebXR sea trial. Local alpha. Suitable for studying model behavior and testing integration. The resistance, sail, foil and wave response models still need experimental calibration.

![Procedural monohull in the native Vessel Designer](docs/images/designer.png)

## Run locally

The root crate builds independently of Bevy and the adjacent checkouts. The integration workspace expects Okeanous next to this repository.

```sh
cargo test --locked --workspace --all-features
cargo run --release --example hull_generator
cargo run --release --example hydrostatics
cargo run --release --example stability
cargo run --release --example towing_tank
cargo run --release --example wind_tunnel
cargo run --release --example sailing_dynamics
cargo run --release --features vpp --example polar
./dev lab
./dev search 2048 > output/candidates.csv
./dev designer
```

For the immersive example run `npm ci --prefix web`, `./dev package` and `./dev serve`. Open [desktop](http://127.0.0.1:8043/) or [IWER](http://127.0.0.1:8043/?iwer). For a physical browser see [local HTTPS and headset testing](docs/xr-integration.md). The XR host uses the same pinned adapter as the adjacent SDK. No headset result has been recorded.

![Bevy and Okeanous in emulated stereo](docs/images/eyes.png)

## Study a design

[Getting started](docs/getting-started.md) includes an independent Cargo consumer and controls. See [architecture](docs/architecture.md), [scope](docs/scope.md), [validation](docs/validation.md), [performance](docs/performance.md), [limitations](docs/limitations.md) and [roadmap](docs/roadmap.md). Generate the Rust API reference with `cargo doc --locked --all-features --no-deps --open`.

![Righting arms, time histories, a reduced-order sailing polar and design tradeoffs](docs/images/trials.png)

The three designs share overall length and nominal sail area. Their mass, beam, draft and ballast differ. The plots describe these particular examples under the stated assumptions. Source data and plotting scripts are in [validation](validation).

Dual MIT or Apache-2.0. See [notices](NOTICE.md). No publication or redistribution audit has been performed.
