import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { serve } from "./server.mjs";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/spring-passage");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
await page.addInitScript(() => {
  window.pad = { axes: [0, 0, 0, 0], buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Spring passage controller", index: 0, mapping: "standard", connected: true,
    axes: pad.axes, timestamp: performance.now(),
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: pad.buttons.includes(i), touched: false, value: Number(pad.buttons.includes(i)),
    })),
  }] });
});
const checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
page.on("console", m => {
  if (m.type() === "error" || /Failed to compile|SHADER:.*fail|TEXTURE:.*fail/.test(m.text())) errors.push(m.text());
});
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12, null, { timeout: 60000 });
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const input = (axes = [0, 0, 0, 0], buttons = []) =>
  page.evaluate(({ axes, buttons }) => Object.assign(pad, { axes, buttons }), { axes, buttons });
async function frames(n = 4) {
  const frame = (await inspect()).frame;
  await page.waitForFunction(target => savannaState.frame >= target, frame + n);
}
async function tap(button) {
  await input(undefined, [button]); await frames();
  await input(); await frames();
}
function check(name, condition, evidence) {
  assert.ok(condition, `${name}: ${JSON.stringify(evidence)}`);
  checks.push(name);
}
async function show(game, target) {
  const pos = game.player.pos;
  const yaw = Math.atan2(target.x - pos.x, target.z - pos.z);
  game.player.yaw = yaw;
  await page.evaluate(({ game, yaw }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh: true }, view: { yaw, pitch: .39 } })), { game, yaw });
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  await page.locator("canvas").click();
  await tap(1);
  await frames(12);
}
async function shot(name) {
  const canvas = page.locator("canvas");
  const gl = await canvas.evaluate(c => (c.getContext("webgl2") ?? c.getContext("webgl")).getError());
  assert.equal(gl, 0);
  await canvas.screenshot({ path: resolve(output, `${name}.png`) });
}
async function walkTo(goal, label) {
  let s = await inspect();
  const origin = s.game.player.pos;
  let walked = 0, maxJump = 0;
  for (let i = 0; i < 240 && s.page === 1 && gap(s.game.player.pos, goal) > 1; i++) {
    const p = s.camera.position, t = s.camera.target, pos = s.game.player.pos;
    const l = Math.hypot(t[0] - p[0], t[2] - p[2]), d = gap(pos, goal);
    const fx = (t[0] - p[0]) / l, fz = (t[2] - p[2]) / l;
    const dx = (goal.x - pos.x) / d, dz = (goal.z - pos.z) / d;
    await input([-fz * dx + fx * dz, -(fx * dx + fz * dz), 0, 0]);
    await frames(8);
    s = await inspect();
    walked += gap(s.game.player.pos, pos);
    maxJump = Math.max(maxJump, s.game.player.jump);
  }
  await input(); await frames();
  s = await inspect();
  check(label, s.page === 1 && gap(s.game.player.pos, goal) <= 1.4
    && walked <= gap(origin, goal) * 1.10 && maxJump < .001,
    { goal, position: s.game.player.pos, page: s.page, walked, maxJump });
}

try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const game = (await inspect()).game;
  const west = { x: -37, z: -7 }, watch = { x: -50.5, z: -25 };
  const bank = { x: -50.5, z: -34 }, stones = { x: -34, z: -43 };
  game.chapter = game.story.chapter = 15;
  game.animals = [];
  Object.assign(game.campaign, { active: true, screenplay: 2, steps: 0, scenes_seen: 65535,
    nara_joined: true, sisters_joined: true, food_missions_done: 7, food_mission: null });
  Object.assign(game.wild, { next_event: 600, raid_checked: true, safe_for: [600, 600, 600], encounter: null });
  Object.assign(game.player, { pos: west, health: 100, hunger: 100 });
  await show(game, watch);
  await shot("west-slope");
  await walkTo(watch, "west slope to the spring lookout on foot");
  await walkTo(bank, "lookout to the bank on foot");
  await shot("spring-bank");
  await tap(9);
  game.player.pos = stones;
  await show(game, bank);
  await shot("painted-stones");
  await walkTo(bank, "painted stones to the bank along the hoofprints");
  const before = await inspect();
  check("spring drinking objective points to the shoreline",
    before.chapter === 15 && gap(before.objective, { x: -52, z: -40 }) < 5
      && before.objective_hint.includes("X"), before.objective);
  await walkTo(before.objective, "bank to the drinking spot on foot");
  await tap(3);
  const after = await inspect();
  check("X starts the chapter drinking sequence", (after.game.campaign.steps & 2) !== 0, after.game.campaign.steps);
  check("no browser errors", errors.length === 0, errors);
  const report = { status: "passed", resolution: [640, 480], checks };
  await writeFile(resolve(output, "report.json"), JSON.stringify(report, null, 2) + "\n");
  console.log(JSON.stringify(report));
} finally {
  await browser.close();
  server.close();
}
