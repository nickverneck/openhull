// Development entry point only. Import before loading any WASM.
import { XRDevice, metaQuest3 } from "./node_modules/iwer/build/iwer.module.js";

if (
  !new URLSearchParams(location.search).has("iwer") ||
  !["localhost", "127.0.0.1", "[::1]"].includes(location.hostname)
) {
  throw new Error("Embedded IWER requires ?iwer on loopback");
}
if (await navigator.xr?.isSessionSupported("immersive-vr")) {
  throw new Error(
    "An immersive runtime is already installed. Remove ?iwer or disable the extension.",
  );
}
const device = new XRDevice(metaQuest3);
device.stereoEnabled = true;
device.ipd = 0.064;
// Desktop Chromium exposes navigator.xr even without immersive support.
device.installRuntime({ forceInstall: true });
window.xrDevice = device;
