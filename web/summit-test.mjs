import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/summit");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { axes: [0, 0, 0, 0], buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Summit controller", index: 0, mapping: "standard", connected: true,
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
const input = (axes = [0, 0, 0, 0], buttons = []) =>
  page.evaluate(({ axes, buttons }) => Object.assign(testPad, { axes, buttons }), { axes, buttons });
const frames = async (n = 3) => {
  const start = (await inspect()).frame;
  await page.waitForFunction(goal => savannaState.frame >= goal, start + n);
};
const tap = async b => { await input(undefined, [b]); await frames(); await input(); await frames(); };
const check = (name, pass, detail) => {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
};
const shot = name => page.locator("canvas").screenshot({ path: resolve(output, `${name}.png`) });
async function resume() {
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap(1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
async function walk(target, finishing = false) {
  for (let i = 0; i < 180; i++) {
    const s = await inspect();
    if (finishing && s.game.chapter === 24) { await input(); return s; }
    const dx = target[0] - s.x, dz = target[1] - s.z, d = Math.hypot(dx, dz);
    if (d < .22) { await input(); await frames(); return inspect(); }
    const p = s.camera.position, t = s.camera.target;
    const n = Math.hypot(t[0] - p[0], t[2] - p[2]);
    const f = [(t[0] - p[0]) / n, (t[2] - p[2]) / n], r = [-f[1], f[0]];
    const strength = Math.min(1, d / .6);
    await input([(dx * r[0] + dz * r[1]) / d * strength,
      -(dx * f[0] + dz * f[1]) / d * strength, 0, 0]);
    await frames();
  }
  throw Error(`Route stalled: ${JSON.stringify(await inspect())}`);
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  for (const [instinct, pact, zh] of [
    ["Restraint", "Shared", true], ["Threat", "Separate", false],
  ]) {
    const game = structuredClone(seed);
    game.chapter = 23; game.story.chapter = 23;
    Object.assign(game.campaign, { screenplay: 2, scenes_seen: 65535 & ~(1 << 14),
      site: 3, flagged: false, instinct, pact, nara_joined: true, sisters_joined: true,
      guide: { x: 0, z: 8 }, food_missions_done: 7, instinct_camp_seen: 7 });
    Object.assign(game.player, { pos: { x: 0, z: 8 }, hunger: 100, health: 100,
      jump: 0, jump_v: 0, ledge_jump: false });
    Object.assign(game.pride, { recruited: true, stores: 24 });
    game.pride.pos = { x: -2, z: 8 };
    game.pride.companions.forEach((c, i) => { c.pos = { x: 1 + i, z: 8 }; });
    Object.assign(game.wild, { next_event: 600, raid_checked: true, safe_for: [600, 600, 600] });
    game.animals = []; game.territories = [true, true, true]; game.boss_dead = true;
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: 0, pitch: .38 } })), { game, zh });
    await resume();
    check(`${instinct}: ending remains locked before reunion`, (await inspect()).page === 1);
    await tap(3);
    let s = await inspect();
    check(`${instinct}: X reunites without completing`, s.game.chapter === 23 && s.game.campaign.flagged, s.game.campaign);
    check(`${instinct}: slope marker appears`, Math.hypot(s.objective.x - 5.2, s.objective.z - 5.5) < .1, s.objective);
    if (zh) await shot("summit-route");
    await tap(9); // Menu writes the real reunion checkpoint.
    await resume();
    s = await inspect();
    check(`${instinct}: reload retains reunion and route`, s.game.campaign.flagged && s.game.chapter === 23);
    await walk([5.2, 5.5]);
    s = await walk([5.2, 18.5]);
    check(`${instinct}: upper slope does not finish`, s.game.chapter === 23 && s.ground_height > 4, s.ground_height);
    if (zh) await shot("summit-ascent");
    s = await walk([0, 18.5], true);
    check(`${instinct}: summit waits for the final roar`, s.game.chapter === 23 && s.page === 1
      && /狮吼|Roar/.test(s.interaction), s.interaction);
    await tap(2);
    await page.waitForFunction(() => savannaInspection.game.chapter === 24);
    s = await inspect();
    check(`${instinct}: summit completes and opens ending`, s.game.chapter === 24 && s.page === 7, { chapter: s.game.chapter, page: s.page });
    for (let line = 0; line < 3; line++) await tap(1);
    s = await inspect();
    check(`${instinct}: final page tells summit homecoming`, zh
      ? s.story_text.words.includes("裂石泉") && s.story_text.words.includes("旱季和流浪")
      : s.story_text.words.includes("Splitrock") && s.story_text.words.includes("wandering"), s.story_text);
    if (zh) await shot("summit-ending");
    await tap(1);
    check(`${instinct}: exploration resumes`, (await inspect()).page === 1);
    if (zh) await shot("summit-home");
    await tap(9); await resume();
    check(`${instinct}: completed ending survives reload`, (await inspect()).game.chapter === 24 && (await inspect()).page === 1);
  }
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "summit-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} catch (error) {
  await writeFile(resolve(output, "summit-failure.json"), JSON.stringify({
    error: error.message, checks, errors, state: await inspect().catch(() => null),
  }, null, 2));
  throw error;
} finally {
  await browser.close(); server.close();
}
