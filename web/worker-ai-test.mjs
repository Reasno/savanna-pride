import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "previews/worker-ai");
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true,
  executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE || undefined,
  args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const errors = [], checks = [];
page.on("pageerror", e => errors.push(e.message));
const url = `http://127.0.0.1:${server.address().port}`;
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const state = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const frames = async n => {
  const start = await page.evaluate(() => savannaState.frame);
  await page.waitForFunction(end => savannaState.frame >= end, start + n, { timeout: 90000 });
};
const tap = async key => {
  await page.keyboard.down(key);
  await frames(5);
  await page.keyboard.up(key);
  await frames(5);
};
async function fixture(duty, food, player, lion, species, preyPos) {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
  const { game } = await state();
  const animal = structuredClone(game.animals.find(a => a.species === species));
  Object.assign(game, { chapter: 24, territories: [true, true, true], boss_dead: true });
  game.story.chapter = 24;
  Object.assign(game.campaign, { scenes_seen: 65535, food_missions_done: 7, food_mission: null,
    nara_joined: true, sisters_joined: true, mainline_hold: 0 });
  Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null });
  Object.assign(game.player, { pos: player, health: 100, hunger: 100 });
  Object.assign(game.pride, { recruited: true, stores: food, command: duty,
    home_duties: ["Idle", "Idle", "Idle"], pos: lion, health: 120, cooldown: 0 });
  Object.assign(animal, { id: 50, pos: preyPos, home: preyPos, health: 11, alert: 0,
    departure: null, arrival: null, corpse: 0, food: 0, respawn: 0, stun: 0, cooldown: 0 });
  game.animals = [animal, ...[96, 97].map(id => ({
    ...structuredClone(animal), id, pos: { x: -55, z: -40 }, home: { x: -55, z: -40 },
    health: 0, corpse: 0, food: 0, respawn: 600,
  }))];
  game.solo_hunters = [{}, {}, {}, {}];
  delete game.food_ledger;
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh: true } })), game);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.evaluate(() => { document.documentElement.classList.add("hosted"); window.dispatchEvent(new Event("resize")); });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  await page.locator("canvas").click();
  await tap("Enter");
  assert.equal((await state()).page, 1);
}
try {
  await fixture("Guard", 8, { x: 0, z: -70 }, { x: 0, z: -2 }, "Hyena", { x: 0, z: -4 });
  await frames(320);
  let s = await state();
  assert.equal(s.game.animals[0].health, 0);
  assert.ok(Math.hypot(s.game.pride.pos.x, s.game.pride.pos.z - 8) < 24);
  checks.push("Guard kills an ordinary invader while player is far away");
  await fixture("Forage", 8, { x: 0, z: -75 }, { x: -30, z: -20 }, "Zebra", { x: -30, z: -23 });
  await frames(360);
  s = await state();
  assert.equal(s.game.animals[0].health, 0);
  assert.equal(s.game.animals[0].food, 0);
  assert.equal(s.game.pride.stores, 10);
  checks.push("Offscreen solo kill adds the actual two portions");
  await fixture("Forage", 0, { x: 0, z: 8 }, { x: -3, z: 3 }, "Zebra", { x: -30, z: -23 });
  await frames(300);
  s = await state();
  assert.equal(s.game.pride.command, "Forage");
  assert.equal(s.game.pride.stores, 0);
  const resting = s.game.pride.pos;
  await frames(60);
  s = await state();
  assert.ok(Math.hypot(s.game.pride.pos.x - resting.x, s.game.pride.pos.z - resting.z) < 0.001);
  assert.ok(Math.hypot(s.game.pride.pos.x, s.game.pride.pos.z - 8) < 12);
  await page.locator("canvas").screenshot({ path: resolve(output, "paused-at-camp.png") });
  checks.push("Empty-food solo worker returns and lies at camp");
  await tap("KeyO");
  for (let i = 0; i < 2; i++) await tap("ArrowRight");
  s = await state();
  assert.equal(s.tab, 3);
  assert.ok(s.duty_delay.includes("食物"));
  await tap("Enter");
  assert.equal((await state()).duty_menu,1);
  await tap("Enter");
  s=await state();
  assert.equal(s.duty_menu,null);
  assert.equal(s.game.pride.command,"Forage");
  assert.ok(s.toast.includes("已保存") && s.toast.includes("食物"));
  await page.locator("canvas").screenshot({path:resolve(output,"paused-assignment.png")});
  checks.push("Confirming paused solo hunt saves assignment and explains missing food");
  await tap("Enter");
  await tap("ArrowUp");
  await tap("Enter");
  s=await state();
  assert.equal(s.game.pride.command,"Hunt");
  assert.equal(s.duty_delay,null);
  assert.ok(s.toast.includes("已保存"));
  checks.push("Follow can be selected with zero food and does not inherit solo pause");
  await page.locator("canvas").screenshot({ path: resolve(output, "management.png") });
  await tap("KeyO");
  assert.equal((await state()).page,1);
  await page.waitForFunction(()=>Math.hypot(
    savannaInspection.game.pride.pos.x-savannaState.x,
    savannaInspection.game.pride.pos.z-savannaState.z)<8,null,{timeout:60000});
  s=await state();
  assert.ok(Math.hypot(s.game.pride.pos.x-s.x,s.game.pride.pos.z-s.z)<8);
  checks.push("Confirmed zero-food follower walks back to player");
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "worker-ai-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(`${checks.length} worker AI browser checks passed`);
} finally {
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
