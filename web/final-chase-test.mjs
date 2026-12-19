import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/final-chase-browser";
await mkdir(output, { recursive: true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, executablePath: process.env.SAVANNA_BROWSER_EXECUTABLE,
  args: ["--enable-unsafe-swiftshader"] });
const videoEpoch = Date.now();
const page = await browser.newPage({ viewport: { width: 640, height: 480 },
  ...(process.env.SAVANNA_RECORD_VIDEO ? { recordVideo: {
    dir: process.env.SAVANNA_RECORD_VIDEO, size: { width: 640, height: 480 },
  } } : {}),
});
const takes = [];
const errors = [], checks = [];
page.on("pageerror", e => errors.push(e.message));
const state = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
async function frames(n) {
  const { frame } = await state();
  await page.waitForFunction(f => savannaState.frame >= f, frame + n);
}
async function tap(key) {
  await page.keyboard.down(key); await frames(3);
  await page.keyboard.up(key); await frames(3);
}
async function load(game) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey", JSON.stringify({
    schema: 2, game, settings: { zh: true }, view: { yaw: 0, pitch: .39 },
  })), game);
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap("Enter");
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  assert.equal((await state()).page, 1);
}
const shot = name => page.locator("canvas").screenshot({ path: resolve(output, `${name}.png`) });
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await state()).game;
  const source = seed.animals.find(a => a.species === "Gazelle");
  assert.ok(source);
  for (const [pact, instinct] of [["Shared", "Restraint"], ["Separate", "Threat"]]) {
    const game = structuredClone(seed), tag = `${pact}-${instinct}`;
    Object.assign(game, { chapter: 20, territories: [true, true, true], boss_dead: false });
    game.story.chapter = 20;
    Object.assign(game.campaign, {
      active: true, screenplay: 2, outline: 1, geography: 3, pact, instinct,
      nara_joined: true, sisters_joined: true, scenes_seen: 131071, steps: 0,
      food_mission: null, food_missions_done: 7, food_stolen: true, stolen_food: 24,
      absent_prey: [], searches: 2, search_clock: 0, final_chase: 0, final_kill_clock: 0,
    });
    Object.assign(game.player, { pos: { x: -48, z: -8 }, health: 100, hunger: 100,
      attack: 0, jump: 0, jump_v: 0, invulnerable: 0 });
    Object.assign(game.pride, { recruited: true, cub: instinct === "Restraint", stores: 0 });
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null });
    const gazelle = structuredClone(source);
    Object.assign(gazelle, { id: 950, pos: { x: -56, z: -8 }, home: { x: -56, z: -8 },
      departure: null, arrival: null, health: 34, food: 0, corpse: 0, final_departure: false });
    game.animals = [gazelle];
    await load(game);
    await page.waitForFunction(() => savannaInspection.game.campaign.final_chase === 1);
    let s = await state();
    assert.equal(s.chapter, 20);
    assert.ok(s.objective.label.includes("瞪羚"));
    assert.ok(s.field_prompt.includes("追随"));
    assert.ok(s.objective_marker.animal === 950);
    await shot(`${tag}-chase`);
    await frames(30);
    s = await state();
    const saved = structuredClone(s.game);
    await load(saved);
    assert.equal((await state()).game.campaign.final_chase, 1);
    await page.waitForFunction(() => {
      const a = savannaInspection.game.animals.find(a => a.id === 950);
      return a && !a.arrival;
    }, null, { timeout: 30000 });
    s = await state();
    const prey = s.game.animals.find(a => a.id === 950);
    assert.equal(prey.health, 34);
    assert.equal(s.chapter, 20);
    const approach = structuredClone(s.game);
    // Stand inside the open arena rather than across its ring of boulders.
    approach.player.pos = { x: prey.pos.x + 3.5, z: prey.pos.z };
    await load(approach);
    await page.waitForFunction(() => savannaInspection.game.campaign.final_chase === 2);
    const takeStart = (Date.now() - videoEpoch) / 1000;
    await shot(`${tag}-pounce`);
    const pos = (await state()).game.player.pos;
    await page.keyboard.down("ArrowUp");
    await page.keyboard.down("Space");
    await frames(5);
    assert.deepEqual((await state()).game.player.pos, pos);
    await page.keyboard.up("ArrowUp");
    await page.keyboard.up("Space");
    await page.waitForFunction(() => savannaInspection.game.campaign.final_kill_clock >= .4);
    s = await state();
    assert.ok(s.camera_clear, "the kill camera stays outside rocks");
    assert.ok(Math.hypot(...s.camera.position.map((v,i)=>v-s.camera.target[i])) >= 9.5,
      "the kill camera keeps enough room to frame both animals");
    assert.equal(s.game.animals.find(a => a.id === 950).health, 34,
      "the establishing shot precedes the killing blow");
    const wideDistance = s.camera.distance;
    await page.waitForFunction(() => savannaInspection.game.campaign.final_kill_clock >= 1.3);
    s = await state();
    assert.equal(s.game.animals.find(a => a.id === 950).health, 0);
    assert.ok(s.mainline_scene_caption[1].includes("瞪羚"));
    await shot(`${tag}-kill`);
    await page.waitForFunction(() => savannaInspection.game.campaign.final_kill_clock >= 3.2);
    s = await state();
    assert.ok(s.camera_clear);
    assert.ok(s.camera.distance < wideDistance - 3, "the camera pushes in after the kill");
    assert.ok(s.mainline_scene_caption[1].includes("盯住"));
    const king = s.game.animals.find(a => a.id === 40);
    const heading = Math.atan2(s.game.player.pos.x - king.pos.x, s.game.player.pos.z - king.pos.z);
    assert.ok(Math.abs(Math.atan2(Math.sin(king.yaw - heading), Math.cos(king.yaw - heading))) < .3,
      "the king turns toward the player after killing the gazelle");
    await shot(`${tag}-threat`);
    await page.waitForFunction(() => savannaInspection.game.chapter === 21);
    takes.push({ tag, start: takeStart, end: (Date.now() - videoEpoch) / 1000 });
    s = await state();
    assert.equal(s.game.campaign.final_chase, 3);
    assert.equal(s.game.pride.stores, 0);
    assert.ok(s.objective.label.includes("战胜"));
    await shot(`${tag}-battle`);
    checks.push({ pact, instinct, chase: true, saved: true, kill: true, battle: true });
  }
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} finally {
  await writeFile(resolve(output, "partial.json"), JSON.stringify({ checks, errors }, null, 2));
  await writeFile("/tmp/savanna-final-chase-last-state.json", JSON.stringify(await state(), null, 2));
  const video = page.video();
  await page.close();
  if (video) await writeFile(resolve(output, "video.json"), JSON.stringify({
    file: await video.path(), takes,
  }, null, 2));
  await browser.close(); server.close();
}
