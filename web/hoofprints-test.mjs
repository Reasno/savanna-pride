import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/hoofprints");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { axes: [0, 0, 0, 0], buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Hoofprint controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testPad.axes,
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: false,
      value: +testPad.buttons.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
async function frames(n = 3) {
  const start = (await inspect()).frame;
  await page.waitForFunction(goal => savannaState.frame >= goal, start + n);
}
async function tap(b) {
  await page.evaluate(b => { testPad.buttons = [b]; }, b); await frames();
  await page.evaluate(() => { testPad.buttons = []; }); await frames();
}
function check(name, pass, detail) {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
}
async function resume() {
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap(1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
async function followTo(target) {
  let s = await inspect();
  for (let i = 0; i < 650 && s.chapter === 13
    && (gap(s.game.campaign.guide, target) > 4 || gap(s.game.player.pos, target) > 5); i++) {
    const guide = s.game.campaign.guide;
    const length = Math.max(.01, gap(guide, target));
    const goal = { x: guide.x + (target.x - guide.x) / length * 2,
      z: guide.z + (target.z - guide.z) / length * 2 };
    const dx = goal.x - s.x, dz = goal.z - s.z, distance = Math.max(.01, Math.hypot(dx, dz));
    const p = s.camera.position, t = s.camera.target;
    const cameraLength = Math.hypot(t[0] - p[0], t[2] - p[2]);
    const fx = (t[0] - p[0]) / cameraLength, fz = (t[2] - p[2]) / cameraLength;
    await page.evaluate(axes => { testPad.axes = axes; },
      distance < .6 ? [0, 0, 0, 0] : [
        (-dx * fz + dz * fx) / distance, -(dx * fx + dz * fz) / distance, 0, 0]);
    await frames(6);
    s = await inspect();
  }
  await page.evaluate(() => { testPad.axes = [0, 0, 0, 0]; });
  await frames();
  return inspect();
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  for (const zh of [true, false]) {
    const game = structuredClone(seed), label = zh ? "zh" : "en";
    game.chapter = 12; game.story.chapter = 12;
    Object.assign(game.campaign, { screenplay: 2, steps: 0, scenes_seen: 65535,
      instinct: "Restraint", nara_joined: true, food_missions_done: 7, food_mission: null });
    Object.assign(game.player, { pos: { x: -37, z: -4 }, health: 100, hunger: 100 });
    game.pride.recruited = true; game.pride.stores = 10;
    game.animals = [];
    Object.assign(game.wild, { next_event: 600, raid_checked: true,
      safe_for: [600, 600, 600], encounter: null });
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: Math.PI, pitch: .62 } })), { game, zh });
    await resume();
    let s = await inspect();
    check(`${label}: threat chapter resumes at the clue`, s.chapter === 12 && s.page === 1, s.chapter);
    check(`${label}: marker matches western evidence`, s.objective.x === -37 && s.objective.z === -7, s.objective);
    check(`${label}: inspect prompt`, s.objective_hint.includes("X"), s.objective_hint);
    const gl = await page.locator("canvas").evaluate(c => (c.getContext("webgl2") ?? c.getContext("webgl")).getError());
    check(`${label}: geometry submitted without WebGL error`, gl === 0, gl);
    const screenshot = await page.locator("canvas").screenshot({
      path: resolve(output, `ridge-hoofprints-${label}.png`),
    });
    const hoofPixels = await page.evaluate(async png => {
      const image = new Image();
      image.src = `data:image/png;base64,${png}`;
      await image.decode();
      const canvas = document.createElement("canvas");
      canvas.width = image.width; canvas.height = image.height;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(image, 0, 0);
      const pixels = ctx.getImageData(0, 0, image.width, image.height).data;
      let count = 0;
      for (let i = 0; i < pixels.length; i += 4) {
        if (pixels[i] > pixels[i + 1] * 1.3 && pixels[i + 1] > pixels[i + 2]
          && pixels[i] < 150 && pixels[i + 1] < 90) count++;
      }
      return count;
    }, screenshot.toString("base64"));
    check(`${label}: blood trail appears in the scene`, hoofPixels >= 20, hoofPixels);
    await tap(3); s = await inspect();
    check(`${label}: X inspects and offers scent marking`, s.chapter === 12
      && (s.game.campaign.steps & 2) !== 0 && s.objective_hint.startsWith("Y"), s.game.campaign.steps);
    await tap(9); await resume(); s = await inspect();
    check(`${label}: reload retains inspected clue`, s.chapter === 12
      && (s.game.campaign.steps & 2) !== 0 && s.objective_hint.startsWith("Y"));
    await tap(2); s = await inspect();
    check(`${label}: marking progresses to follow the tracks`, s.chapter === 13, s.chapter);
    await page.locator("canvas").screenshot({ path: resolve(output, `ridge-hoofprints-follow-${label}.png`) });
  }
  for (const zh of [true, false]) {
    const game = structuredClone(seed), label = zh ? "zh" : "en";
    game.chapter = 13; game.story.chapter = 13;
    Object.assign(game.campaign, { active: true, screenplay: 2, steps: 0, site: 0,
      flagged: false, scenes_seen: 131071, instinct: "Restraint", nara_joined: true,
      sisters_joined: true, food_missions_done: 7, food_mission: null, guide: { x: -37, z: -7 } });
    Object.assign(game.player, { pos: { x: -37, z: -5 }, health: 100, hunger: 100 });
    Object.assign(game.pride, { recruited: true, stores: 20 });
    game.pride.companions[0].pos = { x: -37, z: -7 };
    game.animals = [];
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null,
      safe_for: [600, 600, 600] });
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: Math.PI, pitch: .62 } })), { game, zh });
    await resume();
    let s = await inspect();
    check(`${label}: uninspected marker targets the real hoofprints`,
      s.objective.x === -24 && s.objective.z === -62, s.objective);
    const start = s.game.campaign.guide;
    s = await followTo({ x: -24, z: -62 });
    check(`${label}: controller follows Nara from the west slope to the clue`,
      s.chapter === 13 && gap(s.game.campaign.guide, { x: -24, z: -62 }) <= 4
      && gap(start, s.game.campaign.guide) > 40 && !s.game.campaign.flagged, s.game.campaign);
    check(`${label}: displayed clue offers the actual X interaction`,
      s.field_prompt.includes("X") && /蹄印|tracks/.test(s.field_prompt), s.field_prompt);
    await page.locator("canvas").screenshot({ path: resolve(output, `chapter14-clue-${label}.png`) });
    await tap(3); s = await inspect();
    check(`${label}: controller inspects the clue`, s.game.campaign.flagged
      && (s.game.campaign.steps & 2) !== 0, s.game.campaign);
    await tap(9); await tap(9); await resume();
    s = await inspect();
    check(`${label}: save resumes the inspected escort`, s.chapter === 13
      && s.game.campaign.flagged, s.game.campaign);
    s = await followTo({ x: -31, z: -72 });
    if (s.chapter === 13) await frames(30);
    s = await inspect();
    check(`${label}: controller completes chapter fourteen`, s.chapter === 14, s.game.campaign);
    await page.locator("canvas").screenshot({ path: resolve(output, `chapter14-complete-${label}.png`) });
  }
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "hoofprints-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} catch (error) {
  await writeFile(resolve(output, "hoofprints-failure.json"), JSON.stringify({
    error: error.message, checks, errors, state: await inspect().catch(() => null),
  }, null, 2));
  throw error;
} finally {
  await browser.close(); server.close();
}
