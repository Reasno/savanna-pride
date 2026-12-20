import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = process.env.SAVANNA_RADAR_OUTPUT || "/tmp/savanna-radar-browser";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({
  headless: true,
  executablePath: process.env.SAVANNA_BROWSER_EXECUTABLE,
  args: ["--enable-unsafe-swiftshader"],
});
const checks = [], errors = [];
const check = (name, pass) => { assert.ok(pass, name); checks.push(name); };
try {
  const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
  await context.addInitScript(() => {
    window.radarPad = { buttons: [], axes: [0, 0, 0, 0] };
    Object.defineProperty(navigator, "getGamepads", { value: () => [{
      id: "Radar controller", index: 0, mapping: "standard", connected: true,
      timestamp: performance.now(), axes: radarPad.axes,
      buttons: Array.from({ length: 17 }, (_, i) => ({
        pressed: radarPad.buttons.includes(i), touched: radarPad.buttons.includes(i),
        value: radarPad.buttons.includes(i) ? 1 : 0,
      })),
    }] });
  });
  const page = await context.newPage();
  page.on("pageerror", error => errors.push(error.message));
  const url = `http://127.0.0.1:${server.address().port}/`;
  const ready = () => page.waitForFunction(
    () => globalThis.savannaInspection && savannaState.frame > 12, null, { timeout: 60000 });
  const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
  const input = (buttons = [], axes = [0, 0, 0, 0]) => page.evaluate(({ buttons, axes }) => {
    radarPad.buttons = buttons; radarPad.axes = axes;
  }, { buttons, axes });
  async function frames(n) {
    const start = (await inspect()).frame;
    await page.waitForFunction(n => savannaState.frame >= n, start + n, { timeout: 60000 });
  }
  async function tap(button) {
    await input([button]); await frames(3); await input(); await frames(3);
  }
  async function hosted(width, height) {
    await page.setViewportSize({ width, height });
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(({ width, height }) =>
      document.querySelector("canvas").width === width
      && document.querySelector("canvas").height === height, { width, height });
  }
  async function settings() {
    await tap(9);
    check("Start opens game menu", (await inspect()).page === 2);
    for (let i = 0; i < 2; i++) await tap(13);
    await tap(1);
    check("controller opens settings", (await inspect()).page === 4);
    for (let i = 0; i < 8; i++) await tap(13);
    check("radar is reachable as ninth setting", (await inspect()).choice === 8);
  }
  await page.goto(`${url}?scene=pride&playtest=1`); await ready();
  const game = structuredClone((await inspect()).game);
  game.chapter = 24; game.story.chapter = 24;
  game.campaign.screenplay = 2; game.campaign.scenes_seen = 131071;
  game.campaign.food_stolen = false; game.campaign.mainline_hold = 0;
  game.wild.next_event = 600;
  game.wild.safe_for = [600, 600, 600];
  game.player.pos = { x: 0, z: -20 };
  game.player.hunger = 100;
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh: true }, view: { yaw: 0, pitch: 0.4 } })), game);
  await page.goto(`${url}?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap(1);
  await hosted(640, 480);
  check("old save defaults radar off", (await inspect()).radar_map === false);
  await page.locator("canvas").screenshot({ path: resolve(output, "radar-off-640.png") });
  await settings();
  await tap(1);
  check("A enables radar without leaving settings", (await inspect()).radar_map === true
    && (await inspect()).page === 4);
  await page.locator("canvas").screenshot({ path: resolve(output, "radar-setting-zh.png") });
  await tap(0);
  check("return saves enabled radar", await page.evaluate(() =>
    JSON.parse(gizletInput.storage.getItem("savanna.journey")).settings.radar_map === true));
  await tap(9);
  for (const [width, height] of [[640, 480], [1024, 768], [1280, 720]]) {
    await hosted(width, height); await frames(3);
    check(`radar stays enabled at ${width}x${height}`, (await inspect()).radar_map);
    check(`WebGL renders at ${width}x${height}`, await page.locator("canvas").evaluate(canvas =>
      (canvas.getContext("webgl2") ?? canvas.getContext("webgl")).getError()) === 0);
    await page.locator("canvas").screenshot({
      path: resolve(output, `radar-on-${width}.png`),
    });
  }
  await hosted(640, 480);
  const before = await inspect();
  await input([], [1, 0, 0.6, 0]); await frames(20); await input();
  const after = await inspect();
  check("radar leaves movement and camera controls working",
    Math.hypot(after.x - before.x, after.z - before.z) > 0.3
    && Math.abs(after.camera.yaw - before.camera.yaw) > 0.05);
  await settings();
  await tap(12); // Previous row: control hints.
  await tap(1);
  check("control hints can coexist with radar", (await inspect()).hud_controls
    && (await inspect()).radar_map);
  await tap(0); await tap(9);
  await page.locator("canvas").screenshot({ path: resolve(output, "radar-with-controls-640.png") });
  await settings();
  await tap(14);
  check("Left disables radar", (await inspect()).radar_map === false);
  await tap(15);
  check("Right enables radar", (await inspect()).radar_map === true);
  for (let i = 0; i < 8; i++) await tap(12);
  await tap(1);
  check("language changes while radar remains enabled", (await inspect()).zh === false
    && (await inspect()).radar_map);
  for (let i = 0; i < 8; i++) await tap(13);
  await page.locator("canvas").screenshot({ path: resolve(output, "radar-setting-en.png") });
  await tap(0);
  await page.reload(); await ready(); await page.locator("canvas").click(); await tap(1);
  check("reload preserves radar and control hints", (await inspect()).radar_map
    && (await inspect()).hud_controls && (await inspect()).zh === false);
  await settings(); await tap(1); await tap(0);
  await page.reload(); await ready();
  check("reload preserves disabled radar", (await inspect()).radar_map === false);
  game.chapter = 11; game.story.chapter = 11; game.campaign.steps = 0;
  game.campaign.hunt_target = "Elephant";
  game.pride.command = "Forage"; game.pride.home_duties = ["Forage", "Forage", "Forage"];
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh: true, radar_map: true } })), game);
  await page.reload(); await ready(); await page.locator("canvas").click(); await tap(1);
  await hosted(640, 480);
  check("radar works with a live mainline objective", (await inspect()).page === 1
    && (await inspect()).radar_map && (await inspect()).objective !== null);
  await page.locator("canvas").screenshot({ path: resolve(output, "radar-objective-640.png") });
  check("no browser errors", errors.length === 0);
  const report = { status: "passed", checks, errors };
  await writeFile(resolve(output, "radar-checks.json"), JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify(report, null, 2));
  await context.close();
} finally {
  await browser.close();
  server.close();
}
