import { chromium } from "playwright";
import { serve } from "./server.mjs";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/river-mark";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const errors = [], checks = [];
page.on("pageerror", error => errors.push(error.message));
const url = `http://127.0.0.1:${server.address().port}`;
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
async function frames(n) {
  const start = (await inspect()).frame;
  await page.waitForFunction(t => savannaState.frame >= t, start + n);
}
async function tap(key) {
  await page.keyboard.down(key); await frames(2);
  await page.keyboard.up(key); await frames(2);
}
const water = { x: 48, z: -12 };
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  for (const zh of [true, false]) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    const game = structuredClone(seed);
    game.chapter = 1; game.story.chapter = 1;
    game.player.pos = { x: water.x - 9, z: water.z };
    game.player.health = game.player.hunger = 100;
    game.player.stamina = 100;
    game.player.roar = 0;
    game.player.invulnerable = 600;
    game.animals = [];
    game.campaign.steps = 5;
    game.campaign.scenes_seen = 1;
    game.campaign.intro_seen = 0xffffffff;
    game.stats.dodges = game.story.start.dodges;
    game.campaign.food_mission = null;
    game.notices = [];
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null, safe_for: [600,600,600] });
    await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh},view:{yaw:Math.PI,pitch:0.4}})), {game,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.evaluate(() => { document.documentElement.classList.add("hosted"); window.dispatchEvent(new Event("resize")); });
    await page.locator("canvas").click(); await tap("Enter");
    await page.waitForFunction(() => savannaState.chapter === 2 && savannaState.page === 1);
    let state = await inspect();
    assert.ok(state.objective_hint.includes("Y"));
    assert.equal(state.game.stats.dodges, game.stats.dodges);
    const position = state.game.player.pos;
    await page.locator("canvas").screenshot({path:resolve(output,`river-before-mark-${zh ? "zh" : "en"}.png`)});
    const roarKey = await page.evaluate(() => gizletInput.keysFor("y")[0]);
    assert.ok(roarKey);
    await tap(roarKey);
    await page.waitForFunction(() => savannaInspection.game.campaign.sena_drink_clock > 0.25);
    state = await inspect();
    assert.equal(state.chapter, 2);
    assert.ok(state.mainline_scene_caption?.[1].includes(zh ? "喝水" : "drinks"));
    await page.locator("canvas").screenshot({path:resolve(output,`sena-drinking-${zh ? "zh" : "en"}.png`)});
    const partial = structuredClone(state.game);
    assert.ok(partial.campaign.sena_drink_clock < 3);
    await page.waitForFunction(() => savannaState.chapter === 3);
    state = await inspect();
    assert.equal(state.game.territories[0], true);
    const end = state.game.player.pos;
    const drift = Math.hypot(end.x - position.x, end.z - position.z);
    const startWaterGap = Math.hypot(position.x - water.x, position.z - water.z);
    const endWaterGap = Math.hypot(end.x - water.x, end.z - water.z);
    assert.ok(drift < 4 && endWaterGap <= startWaterGap + 1.5,
      `the scene completes without the player retreating: ${JSON.stringify({end, drift, startWaterGap, endWaterGap})}`);
    assert.ok(Math.hypot(end.x - partial.player.pos.x, end.z - partial.player.pos.z) < 0.1,
      "the player stays in place during the drinking performance");
    assert.equal(state.page, 7);
    assert.equal(state.story[0], 1);
    await page.locator("canvas").screenshot({path:resolve(output,`river-mark-complete-${zh ? "zh" : "en"}.png`)});
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh},view:{yaw:0,pitch:0.4}})), {game:partial,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await tap("Enter");
    await page.waitForFunction(() => savannaState.chapter === 3);
    assert.equal((await inspect()).page, 7);
    checks.push({zh, noExtraDodge:true, marked:true, noRetreat:true, drinkingPerformance:true,
      partialDrinkReload:true, storyShown:true});
  }
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "river-mark-checks.json"), JSON.stringify({checks,errors},null,2));
  console.log(JSON.stringify({checks, errors, output}));
} finally { await browser.close(); server.close(); }
