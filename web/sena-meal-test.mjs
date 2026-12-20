import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { serve } from "./server.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/sena-meal";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const errors = [];
page.on("pageerror", error => errors.push(error.message));
const url = `http://127.0.0.1:${server.address().port}`;
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const capture = name => page.locator("canvas").screenshot({ path: resolve(output, `${name}.png`) });
const prey = game => game.animals.find(a => a.id === 104);

try {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
  const game = (await inspect()).game;
  game.chapter = game.story.chapter = 3;
  game.player.pos = { x: -19.6, z: -5.4 };
  Object.assign(game.pride, { recruited: false, pos: { x: -24, z: -5 }, stores: 0 });
  Object.assign(game.campaign, { steps: 0, mainline_hold: 0,
    screenplay: 2, scenes_seen: 65535, intro_seen: 0xffffffff, food_mission: null });
  Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null, safe_for: [600, 600, 600] });
  game.animals = [];
  game.notices = [];
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey", JSON.stringify({
    schema: 2, game, settings: { zh: true }, view: { yaw: Math.PI, pitch: 0.36 }
  })), game);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.locator("canvas").click();
  await page.keyboard.press("Enter");

  await page.waitForFunction(() => savannaState.page === 1 && /^X.*让塞娜先吃/.test(savannaInspection.interaction));
  let state = await inspect();
  assert.match(state.mainline_scene_caption[1], /发现了腐肉/);
  assert.equal(state.chapter, 3);
  assert.equal(state.game.campaign.mainline_hold, 0);
  assert.equal(prey(state.game).health, 0);
  const hunts = state.game.stats.hunts;
  assert.ok(Math.hypot(prey(state.game).pos.x + 22, prey(state.game).pos.z + 5) < 0.15);
  await capture("carrion");

  const x = await page.evaluate(() => gizletInput.keysFor("x")[0]);
  assert.ok(x);
  await page.keyboard.press(x);
  await page.waitForFunction(() => {
    const g = savannaInspection.game;
    return g.pride.recruited && g.campaign.mainline_hold > 0.55
      && g.campaign.mainline_hold < 1.05 && /吃了一口/.test(savannaInspection.mainline_scene_caption?.[1]);
  });
  state = await inspect();
  assert.doesNotMatch(state.interaction, /^X/);
  assert.equal(state.game.pride.stores, 0);
  await capture("sena-eats");
  await page.waitForFunction(() => /^X.*收起剩下的肉/.test(savannaInspection.interaction));
  await capture("leftovers");
  await page.keyboard.press(x);
  await page.waitForFunction(() => savannaInspection.game.pride.stores === 1);
  state = await inspect();
  assert.equal(state.chapter, 3);
  assert.equal(state.game.stats.hunts, hunts);
  assert.deepEqual(errors, []);
  console.log("Chapter 4: find an existing carcass, let Sena eat first, then collect leftovers.");
} finally {
  await browser.close();
  server.close();
}
