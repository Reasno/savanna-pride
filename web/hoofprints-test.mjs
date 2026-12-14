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
  window.testPad = { buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Hoofprint controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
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
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  for (const zh of [true, false]) {
    const game = structuredClone(seed), label = zh ? "zh" : "en";
    game.chapter = 12; game.story.chapter = 12;
    Object.assign(game.campaign, { screenplay: 2, steps: 0, scenes_seen: 65535,
      instinct: "Restraint", nara_joined: true, food_missions_done: 7, food_mission: null });
    Object.assign(game.player, { pos: { x: -22, z: -60 }, health: 100, hunger: 100 });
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
    check(`${label}: marker matches ground clue`, s.objective.x === -24 && s.objective.z === -62, s.objective);
    check(`${label}: inspect prompt`, s.objective_hint.startsWith("X"), s.objective_hint);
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
      // Two hoof pairs ahead of the player, clear of the lion, rocks and HUD.
      const pixels = ctx.getImageData(130, 145, 100, 45).data;
      let count = 0;
      for (let i = 0; i < pixels.length; i += 4) {
        if (Math.abs(pixels[i] - 99) <= 2 && Math.abs(pixels[i + 1] - 68) <= 2
          && Math.abs(pixels[i + 2] - 47) <= 2) count++;
      }
      return count;
    }, screenshot.toString("base64"));
    check(`${label}: hoof pairs are visible on the ground`, hoofPixels >= 80, hoofPixels);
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
