import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/escort");
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 }, locale: "zh-CN" });
const url = `http://127.0.0.1:${server.address().port}`;
const checks = [], errors = [];
page.on("pageerror", error => errors.push(error.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
function check(name, value, detail) {
  assert.ok(value, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
}
async function frames(n) {
  const start = (await inspect()).frame;
  await page.waitForFunction(target => savannaState.frame >= target, start + n, { timeout: 60000 });
}
async function load(game) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh: true } })), game);
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => savannaState.page === 1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  function stage(chapter) {
    const g = structuredClone(seed);
    g.chapter = chapter; g.story.chapter = chapter;
    Object.assign(g.campaign, { screenplay: 2, geography: 1, scenes_seen: 131071, site: 0,
      steps: 0, flagged: true, instinct: "Restraint", pact: "Shared",
      nara_joined: true, sisters_joined: true, food_missions_done: 7, food_mission: null });
    Object.assign(g.wild, { next_event: 600, raid_checked: true, encounter: null, safe_for: [600,600,600] });
    Object.assign(g.pride, { recruited: true, stores: 20, command: "Hunt", home_duties: ["Hunt","Hunt","Hunt"] });
    g.player.health = 100; g.player.hunger = 100; g.boss_dead = true;
    g.animals = []; g.territories = [true,true,true];
    return g;
  }
  for (const [chapter, pos, target, guide = pos] of [
    [22, {x:-48,z:-38}, {x:-50.5,z:-34}, {x:-42.6,z:-50.5}],
    [7, {x:44,z:-23}, {x:35,z:-24}],
    [13, {x:-25,z:-64}, {x:-31,z:-72}],
    [22, {x:-47,z:-41}, {x:-50.5,z:-34}],
    [23, {x:-21,z:-29}, {x:-24,z:-5}],
  ]) {
    const g = stage(chapter);
    g.player.pos = pos; g.pride.companions[0].pos = guide; g.campaign.guide = guide;
    await load(g);
    const before = await inspect();
    check(`chapter ${chapter + 1}: passed marker stays behind`,
      before.game.campaign.site >= 1, before.game.campaign.site);
    const site = before.game.campaign.site;
    await frames(100);
    const after = await inspect();
    check(`chapter ${chapter + 1}: guide moves along the onward route`,
      after.chapter > chapter || gap(after.game.campaign.guide, target) < gap(before.game.campaign.guide, target),
      { before: before.game.campaign.guide, after: after.game.campaign.guide, target });
    await page.reload(); await ready(); await page.locator("canvas").click(); await page.keyboard.press("Enter");
    await page.waitForFunction(() => savannaState.page === 1);
    const resumed = await inspect();
    check(`chapter ${chapter + 1}: reload preserves onward progress`,
      resumed.chapter > chapter || resumed.game.campaign.site >= site);
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640);
    await page.locator("canvas").screenshot({ path: resolve(output, `escort-chapter-${chapter + 1}.png`) });
  }
  const empty = stage(24);
  empty.pride.stores = 0;
  empty.player.pos = { x: 0, z: -25 };
  empty.pride.pos = { x: -2, z: -8 };
  empty.pride.companions.forEach((c, i) => { c.pos = { x: 2 + i * 2, z: -8 }; c.health = 120; });
  await load(empty);
  const initial = (await inspect()).game;
  await frames(180);
  const after = (await inspect()).game;
  for (let i = 0; i < 4; i++) {
    const a = i ? initial.pride.companions[i - 1].pos : initial.pride.pos;
    const b = i ? after.pride.companions[i - 1].pos : after.pride.pos;
    check(`empty stores: hunter ${i} follows`, gap(b, after.player.pos) < gap(a, initial.player.pos) - 3, { a, b });
  }
  await page.locator("canvas").screenshot({ path: resolve(output, "hunters-empty-stores.png") });
  check("browser has no uncaught errors", errors.length === 0, errors);
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} finally {
  await writeFile(resolve(output, "escort-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
