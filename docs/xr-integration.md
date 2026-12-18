# Naval XR

The adjacent XR reference at e4d4b33864360bd4653886fb12beab40ab8fb227 is an example package. The host consumes its public integration layer, bevy_wxr 0.6.0 pinned at 890e5faafc80789cfa264511290ce2c6eb981717, with WXR 2e85a0a. Browser staging finds runtime.js and blit.js through locked Cargo metadata. The adapted test and development harnesses retain their notices. No sibling files are changed.

## Browser and headset

1. Follow [the build steps](getting-started.md). Use [desktop](http://127.0.0.1:8043/) for sliders, view selection and reset. Use [IWER](http://127.0.0.1:8043/?iwer) for embedded emulation on loopback only. Disable competing XR extensions.
2. After `./dev package`, run `./dev lan`. Only dist is served on the selected LAN address. The tested address is [https://192.168.50.56:8445/](https://192.168.50.56:8445/). The command prints the current address if routing changes. This package omits the emulator. Use a trusted private network and stop the server after testing.
3. [WebXR requires a secure context](https://developer.mozilla.org/en-US/docs/Web/API/WebXR_Device_API/Startup_and_shutdown). Prefer an existing device-trusted certificate with HOST, CERT and KEY set. The development fallback issues a short-lived certificate for the IP, removes its local CA signing key and displays the CA fingerprint. Verify the fingerprint independently before trusting the public `.tls/192.168.50.56/root.crt` on a dedicated test device. Keep server.key private. Remove test trust when finished. A TLS warning bypass may leave XR unavailable. Host-side TLS verification succeeded. Device trust and runtime support have not been tested.
4. Start with [gentle waves](https://192.168.50.56:8445/?waves=0.3&horizon=1&cells=80&physics=100). Enter VR with local-floor tracking in a clear stationary space. Verify floor height, stereo, body scale and safe boundaries before applying controls. Use the left stick vertically for sail trim, the right stick horizontally for rudder, left trigger to switch hulls, right trigger to restart and recenter horizontal position. Check response, tracking after reset, session interruption and re-entry. Exit if uncomfortable.
5. Save the session report locally and record runtime, headset refresh setting, dimensions, timing percentiles, test duration and thermal conditions. Reports can contain device and pose data. Inspect before sharing. No network telemetry is required.

## Frame ownership

Bevy updates only the XrRig transform. The SDK owns child head, eye and controller poses and asymmetric projections. Horizon stabilization keeps yaw and the moving deck anchor, suppressing simulated pitch and roll of the viewer. Set horizon=0 to inherit vessel rotation. Deck motion may still be uncomfortable. The tracking origin is attached to an assumed reference cockpit. The host has no native OpenXR backend enabled.

Query parameters include preset 0/1/2, waves 0–2, cells 32–384, physics 50–200 Hz and the XR runtime's scale. With the default physics=100, the fixed interval is 10 ms. The single frame update accumulates at most 80 ms per render frame across both eyes, so slow rendering loses wall time. No pose interpolation yet. Geometry is rebuilt on vessel edits or reset. Reusing the same field and integrated time avoids a second independent ocean clock.

The target budgets of 13.89, 11.11 and 8.33 ms at 72, 90 and 120 Hz include both eyes and all rendering. See [measurements](performance.md). The emulator exercises functional integration. Physical frame pacing and tracking comfort remain release gates.
