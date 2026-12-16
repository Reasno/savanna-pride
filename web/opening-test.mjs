import { chromium } from "playwright";
import { serve } from "./server.mjs";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = process.env.SAVANNA_OPENING_OUTPUT || "/tmp/savanna-pride-build/opening";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({
  headless: true, executablePath: process.env.SAVANNA_BROWSER_EXECUTABLE,
  args: ["--enable-unsafe-swiftshader"],
});
const checks = [], errors = [];
try {
  const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
  page.on("pageerror", error => errors.push(error.message));
  const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
  async function frames(n) {
    const start = (await inspect()).frame;
    await page.waitForFunction(target => savannaState.frame >= target, start + n);
  }
  async function tap(key) {
    await page.keyboard.down(key); await frames(2);
    await page.keyboard.up(key); await frames(2);
  }
  const url = `http://127.0.0.1:${server.address().port}/?playtest=1`;
  await page.goto(url);
  await page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => {
    const canvas = document.querySelector("canvas");
    return canvas.width === 640 && canvas.height === 480;
  });
  await page.locator("canvas").click();
  await tap("Enter");
  let s = await inspect();
  assert.equal(s.page, 1);
  assert.ok(s.opening_elapsed >= 0 && s.opening_elapsed < 1);
  const origin = s.game.player.pos;
  const simulation = s.time;
  await page.keyboard.down("ArrowUp");
  await page.keyboard.down("KeyE");
  await page.keyboard.down("Space");
  await page.waitForFunction(() => savannaInspection.opening_elapsed > 1.2);
  s = await inspect();
  assert.deepEqual(s.game.player.pos, origin);
  assert.equal(s.time, simulation);
  assert.equal(s.game.player.attack, 0);
  await page.screenshot({ path: resolve(output, "opening-wide.png") });
  checks.push("Opening freezes movement, attack, and simulation while the camera travels");
  await page.keyboard.up("ArrowUp");
  await page.keyboard.up("KeyE");
  await page.keyboard.up("Space");
  await tap("KeyP");
  assert.equal((await inspect()).page, 2);
  const paused = (await inspect()).opening_elapsed;
  await frames(20);
  assert.equal((await inspect()).opening_elapsed, paused);
  await tap("KeyP");
  assert.equal((await inspect()).page, 1);
  checks.push("Start pauses and resumes the opening without restarting it");
  await page.waitForFunction(() => savannaInspection.opening_elapsed === null);
  s = await inspect();
  const direction = [s.objective.x - origin.x, s.objective.z - origin.z];
  const heading = Math.atan2(direction[0], direction[1]);
  assert.ok(Math.abs(s.camera.yaw - heading) < 0.0001);
  assert.ok(Math.abs(s.game.player.yaw - heading) < 0.0001);
  assert.ok(Math.abs(s.camera.pitch - 0.30) < 0.0001);
  assert.equal(s.camera.distance, 13.5);
  const view = [s.camera.target[0] - s.camera.position[0], s.camera.target[2] - s.camera.position[2]];
  assert.ok((view[0] * direction[0] + view[1] * direction[1]) / Math.hypot(...view) / Math.hypot(...direction) > 0.9999);
  assert.ok(s.objective_marker.overhead);
  assert.ok(Math.abs(s.objective_marker.screen.x - 320) < 32,
    `Target's head marker stays near center: ${JSON.stringify(s.objective_marker)}`);
  assert.ok(s.camera_clear);
  assert.equal(s.game.pride.recruited, false);
  assert.equal(s.game.campaign.nara_joined, false);
  assert.equal(s.game.campaign.sisters_joined, false);
  await page.screenshot({ path: resolve(output, "opening-handoff.png") });
  checks.push("Lion and wide camera face the first objective, with its marker centered");
  await page.keyboard.down("ArrowUp"); await frames(16);
  await page.keyboard.up("ArrowUp");
  const moved = await inspect();
  assert.ok((moved.x - origin.x) * direction[0] + (moved.z - origin.z) * direction[1] > 0.3 * Math.hypot(...direction));
  checks.push("Forward input moves toward the first objective after handoff");
  await tap("KeyP");
  await page.reload();
  await page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  await page.locator("canvas").click(); await tap("Enter");
  assert.equal((await inspect()).opening_elapsed, null);
  checks.push("Continuing the saved journey does not replay the opening");
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ checks, output }, null, 2));
} finally {
  await browser.close();
  server.close();
}
