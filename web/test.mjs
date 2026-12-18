import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const benchmark = process.argv.includes("--benchmark");
const smoke = process.argv.includes("--smoke");

const injection = process.argv.includes("--injection");
const url = new URL(process.env.XR_URL || "http://localhost:8043/");
if (!smoke) url.searchParams.set("iwer", "");

const dir = `artifacts/${benchmark ? (process.env.LARGE ? "large" : "benchmark") : smoke ? "smoke" : injection ? "injection" : (url.searchParams.get("scene")?.replace(/[^a-z]/g,"") || "stereo")}`;
await mkdir(dir, { recursive: true });
const browser = await chromium.launch({
  executablePath: process.env.CHROMIUM || "/usr/bin/chromium",
  headless: !process.env.HEADED,
  args: process.env.HEADED
    ? []
    : ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
});
const page = await browser.newPage({ viewport: process.env.LARGE ? { width: 3456, height: 1728 } : { width: 960, height: 540 } });
page.setDefaultTimeout(120000);
const errors = [],
  log = [];
page.on("console", (m) => {
  log.push(m.text());
  if (m.type() === "error" || /GL_INVALID|WebGL: INVALID/.test(m.text())) {
    errors.push(m.text());
    console.error(m.text());
  }
});
page.on("pageerror", (e) => {
  errors.push(e.stack || e.message);
  console.error(e.message);
});

async function run() {
  if (injection) {
    await page.route(url.href, (r) =>
      r.fulfill({ contentType: "text/html", body: "<canvas></canvas>" }),
    );
    await page.goto(url.href);
    const pixels = await page.evaluate(async () => {
      const { submit } = await import("./pkg/xr/blit.js");
      const canvas = document.createElement("canvas");
      canvas.width = 2;
      canvas.height = 1;
      const gl = canvas.getContext("webgl2", {
        antialias: false,
        alpha: false,
      });
      gl.clearColor(1, 0, 0, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.enable(gl.SCISSOR_TEST);
      gl.scissor(1, 0, 1, 1);
      gl.clearColor(0, 0, 1, 1);
      gl.clear(gl.COLOR_BUFFER_BIT);
      const target = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, target);
      gl.bindRenderbuffer(gl.RENDERBUFFER, gl.createRenderbuffer());
      gl.renderbufferStorage(gl.RENDERBUFFER, gl.RGBA8, 2, 1);
      gl.framebufferRenderbuffer(
        gl.FRAMEBUFFER,
        gl.COLOR_ATTACHMENT0,
        gl.RENDERBUFFER,
        gl.getParameter(gl.RENDERBUFFER_BINDING),
      );
      const read = gl.createFramebuffer(),
        draw = gl.createFramebuffer();
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, read);
      gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, draw);
      const checkState = () => {
        if (
          gl.getParameter(gl.READ_FRAMEBUFFER_BINDING) !== read ||
          gl.getParameter(gl.DRAW_FRAMEBUFFER_BINDING) !== draw ||
          !gl.isEnabled(gl.SCISSOR_TEST)
        )
          throw Error("Leaked GL state");
      };
      submit(gl, target, true);
      checkState();
      let rejected = false;
      try {
        submit(gl, draw, true);
      } catch (e) {
        rejected = e.message === "Incomplete XR framebuffer";
      }
      if (!rejected) throw Error("Accepted incomplete framebuffer");
      checkState();
      gl.bindFramebuffer(gl.READ_FRAMEBUFFER, target);
      const result = new Uint8Array(8);
      gl.readPixels(0, 0, 2, 1, gl.RGBA, gl.UNSIGNED_BYTE, result);
      if (gl.getError()) throw Error("Framebuffer GL error");
      return [...result];
    });
    assert.deepEqual(pixels, [255, 0, 0, 255, 0, 0, 255, 255]);
    const eyes = await page.evaluate(async () => {
      await import("./emulate.js");
      const session = await navigator.xr.requestSession("immersive-vr");
      const gl = document.querySelector("canvas").getContext("webgl2");
      await gl.makeXRCompatible();
      const baseLayer = new XRWebGLLayer(session, gl);
      session.updateRenderState({ baseLayer });
      const space = await session.requestReferenceSpace("local");
      xrDevice.quaternion.set(0, Math.sin(0.15), 0, Math.cos(0.15));
      xrDevice.position.x += 0.25;
      for (const c of Object.values(xrDevice.controllers)) {
        c.updateButtonValue("trigger", 1);
        c.updateAxes("thumbstick", 0.5, -0.75);
      }
      const result = await new Promise((resolve) =>
        session.requestAnimationFrame((_, frame) => {
          const pose = frame.getViewerPose(space);
          resolve({
            eyes: pose.views.map((v) => v.eye),
            x: pose.transform.position.x,
            yaw: pose.transform.orientation.y,
            pads: Array.from(session.inputSources, (source) => [
              source.gamepad.buttons[0].value,
              ...source.gamepad.axes.slice(2),
            ]),
          });
        }),
      );
      await session.end();
      return result;
    });
    assert.deepEqual(eyes.eyes, ["left", "right"]);
    assert(Math.abs(eyes.x - 0.25) < 1e-4);
    assert(Math.abs(eyes.yaw - Math.sin(0.15)) < 1e-4);
    assert.deepEqual(eyes.pads, [
      [1, 0.5, -0.75],
      [1, 0.5, -0.75],
    ]);
    const protectedRuntime = await page.evaluate(async () => {
      const installed = navigator.xr;
      try {
        await import("./emulate.js?duplicate");
      } catch (e) {
        return (
          e.message.includes("already installed") && navigator.xr === installed
        );
      }
      return false;
    });
    assert(protectedRuntime, "Replaced an existing immersive runtime");
    return;
  }
  if(process.env.LARGE){
    await page.route(url.href,async route=>{
      const response=await route.fetch();
      const body=(await response.text()).replace('width="960" height="540"','width="3456" height="1728"');
      await route.fulfill({response,body});
    });
  }
  await page.goto(url.href);
  if (smoke) {
    await page.waitForFunction(
      () =>
        window.xrTick &&
        window.report &&
        "immersive-vr" in report.modes &&
        !window.xrDevice,
    );
    await page.waitForFunction(()=>report.desktopIntervalsMs?.count>=240);
    await page.screenshot({path:dir+"/desktop.png"});
    console.log(await page.evaluate(()=>report.desktopIntervalsMs));
    return;
  }
  await page.waitForFunction(() => window.xrDevice);
  assert(
    await page.evaluate(() => navigator.xr.isSessionSupported("immersive-vr")),
  );
  await page.evaluate(() => {
    // Read one presented frame per session inside the callback before the browser
    // discards the default drawing buffer. This hook is never shipped.
    // Count only in the test harness. GL draws include Bevy post-processing.
    for(const name of ["drawArrays","drawElements","drawArraysInstanced","drawElementsInstanced"]){
      const gl=WebGL2RenderingContext.prototype;
      const draw=gl[name];
      gl[name]=function(...args){window.draws++;return draw.apply(this,args)};
    }
    const raf = XRSession.prototype.requestAnimationFrame;
    XRSession.prototype.requestAnimationFrame = function (callback) {
      return raf.call(this, (time, frame) => {
        window.draws=0;
        callback(time, frame);
        if(window.report?.running && report.frames%30===0 && report.frames>=60 && report.gpuMs!=null){
          (window.timers??=[]).push(report.gpuMs);
        }
        const gl = this.renderState.baseLayer?.context;
        if (!gl) return;
        const error = gl.getError();
        if (error) throw Error("WebGL error " + error);
        if (!window.captureNext) return;
        window.captureNext = false;
        const { drawingBufferWidth: w, drawingBufferHeight: h } = gl;
        const pixels = new Uint8Array(w * h * 4);
        const prev = gl.getParameter(gl.READ_FRAMEBUFFER_BINDING);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, null);
        gl.readPixels(0, 0, w, h, gl.RGBA, gl.UNSIGNED_BYTE, pixels);
        gl.bindFramebuffer(gl.READ_FRAMEBUFFER, prev);
        const colors = new Uint32Array(pixels.buffer);
        const left = new Set(),
          right = new Set();
        let different = 0;
        for (let y = 0; y < h; y++)
          for (let x = 0; x < w / 2; x++) {
            const a = colors[y * w + x],
              b = colors[y * w + x + Math.floor(w / 2)];
            left.add(a);
            right.add(b);
            if (a !== b) different++;
          }
        window.eyes = {
          w,
          h,
          draws:window.draws,
          left: left.size,
          right: right.size,
          different,
          leftRGB: [...pixels.slice(0, 3)],
          rightRGB: [...pixels.slice(w * 2, w * 2 + 3)],
        };
      });
    };
  });
  const enter = async () => {
    await page.click("#enter");
    await page.waitForFunction(
      () => window.report?.running && report.views === 2 && report.frames >= 5,
    );
  };
  const exit = async () => {
    // The emulator places the canvas above the original page during a session.
    await page.locator("#exit").evaluate((button) => button.click());
    await page.waitForFunction(() => !report.running);
  };
  await enter();
  await page.waitForFunction(()=>report.frames>=30);
  if (benchmark) await page.waitForFunction(() => report.frames >= 60);
  assert.match(await page.evaluate(()=>window.boat), /A-1.*roll.*pitch/);
  const before = await page.evaluate(() => ({
    frame: report.frames,
    t: performance.now(),
    head: report.head,
    controllers: report.controllers,
  }));
  await page.waitForFunction((n) => report.frames >= n, before.frame + (benchmark ? 240 : 12));
  const metrics = await page.evaluate(
    ({ t, frame }) => ({
      frames: report.frames - frame,
      elapsedMs: performance.now() - t,
    }),
    before,
  );
  await page.evaluate(() => (window.captureNext = true));
  await page.waitForFunction(() => window.eyes);
  const eyes = await page.evaluate(() => window.eyes);
  console.log({ metrics, eyes });
  if(process.env.LARGE)assert.deepEqual([eyes.w,eyes.h],[3456,1728]);
  await writeFile(
    dir + "/metrics.json",
    JSON.stringify({ browser: browser.version(), metrics, eyes }, null, 2),
  );
  await page.screenshot({ path: dir + "/eyes.png" });
  assert(eyes.different > 100, "Identical or empty eyes");
  {
    if(!url.searchParams.has("baseline")){
      assert(eyes.left>500 && eyes.right>500, "Missing shaded ocean");
      await page.evaluate(()=>{delete window.eyes;window.captureNext=true;});
      await page.waitForFunction(()=>window.eyes);
      const later=await page.evaluate(()=>eyes);
      assert.notDeepEqual([eyes.left,eyes.right],[later.left,later.right],"Static frame");
    }
    await writeFile(dir + "/timings.json", JSON.stringify(await page.evaluate(()=>({
      xrIntervalsMs:report.xrIntervalsMs, cpuMs:report.cpuMs, gpuMs:report.gpuMs,gpuPollsMs:window.timers,
      frames:report.frames, nominalHz:report.nominalHz, fps:report.fps, estimatedMissed: report.estimatedMissed
    })),null,2));
    assert(eyes.left > 1 && eyes.right > 1, "Flat eye image");
    const projections = await page.evaluate(() => report.projections);
    assert.equal(projections.length, 2);
    for (const p of projections)
      assert(
        p.length === 16 && p.every(Number.isFinite) && p[0] > 0 && p[5] > 0,
      );
    console.log(
      "Asymmetric projection observed",
      projections.some((p) => p[8] !== 0 || p[9] !== 0),
    );
    await page.evaluate(() => {
      xrDevice.position.set(0.18, 1.55, -0.1);
      xrDevice.quaternion.set(0, Math.sin(0.15), 0, Math.cos(0.15));
      for (const hand of ["left", "right"]) {
        const c = xrDevice.controllers[hand];
        c.position.set(hand === "left" ? -0.4 : 0.4, 1.3, -0.45);
        c.updateButtonValue("trigger", 1);
        c.updateButtonValue("squeeze", hand === "left" ? 1 : 0.5);
        c.updateAxes("thumbstick", 0.5, -0.75);
      }
    });
    await page.waitForFunction(
      () => report.triggers?.filter((v) => v > 0.9).length === 2,
    );
    await page.waitForFunction(()=>window.boat?.includes("B-1") && window.boat.includes("rudder +14°") && !window.boat.includes("sheet 54°"));
    const moved = await page.evaluate(() => window.report);
    assert.equal(moved.pressed, 2, "Bevy controller components did not receive both triggers");
    assert.equal(moved.head.length, 7);
    assert.equal(moved.eyePoses.length,2);
    const [l,r] = moved.eyePoses;
    assert(Math.abs(Math.hypot(...l.slice(0,3).map((v,i)=>v-r[i]))-0.064)<0.001);
    assert.notDeepEqual(moved.head.slice(0, 3), before.head.slice(0, 3));
    assert.notDeepEqual(moved.head.slice(3), before.head.slice(3));
    await writeFile(dir + "/input.json", JSON.stringify(moved, null, 2));
    assert.equal(moved.controllers.length, 2);
    moved.controllers.forEach((c, i) =>
      assert.notDeepEqual(c, before.controllers[i]),
    );
    // WXR maps WebXR's down-positive axis to up-positive.
    assert.deepEqual(moved.sticks, [
      [0.5, 0.75],
      [0.5, 0.75],
    ]);
    await page.evaluate(() => {
      for (const c of Object.values(xrDevice.controllers)) {
        c.updateButtonValue("trigger", 0);
        c.updateButtonValue("squeeze", 0);
        c.updateAxes("thumbstick", 0, 0);
      }
    });
    await page.waitForFunction(
      () => report.pressed === 0 && report.triggers.filter((v) => v === 0).length === 2,
    );
  }
  await page.evaluate(()=>xrDevice.updateVisibilityState("visible-blurred"));
  await page.waitForFunction(()=>report.interruptions>0);
  await page.evaluate(()=>xrDevice.updateVisibilityState("visible"));
  await page.waitForFunction(()=>report.visibility==="visible" && report.views===2);
  await exit();
  {
    const summary = await page.evaluate(() => report.inputSummary);
    for (const side of ["left", "right"]) {
      assert(summary[side].validGripSamples > 0);
      assert.equal(summary[side].maxTrigger, 1);
      assert.equal(summary[side].maxAbsStickAxis, 0.75);
      assert.equal(summary[side].maxSqueeze, side === "left" ? 1 : 0.5);
    }
  }
  await enter();
  {
    const summary = await page.evaluate(() => report.inputSummary);
    assert.equal(summary.left.maxSqueeze, 0);
    assert.equal(summary.right.maxTrigger, 0);
  }
  await page.evaluate(() => {
    delete window.eyes;
    window.captureNext = true;
  });
  await page.waitForFunction(() => window.eyes);
  const restarted = await page.evaluate(() => window.eyes);
  assert(restarted.different > 100, "Empty stereo after restart");
  await exit();
}
try {
  await run();
  assert.deepEqual(errors, []);
  console.log("Passed", url.href);
} finally {
  await writeFile(dir + "/console.log", [...log, ...errors].join("\n"));
  if (!page.isClosed()) {
    const state = await page.evaluate(() => window.report).catch(() => null);
    if (state)
      await writeFile(dir + "/report.json", JSON.stringify(state, null, 2));
  }
  await browser.close();
}
