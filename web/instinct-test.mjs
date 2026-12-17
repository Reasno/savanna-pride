import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/instinct";
await mkdir(output, {recursive: true});
const server = await serve();
const browser = await chromium.launch({headless: true, args: ["--enable-unsafe-swiftshader"]});
const context = await browser.newContext({viewport: {width: 640, height: 480}});
await context.addInitScript(() => {
  window.testPad = {buttons: [], axes: [0, 0, 0, 0]};
  Object.defineProperty(navigator, "getGamepads", {value: () => [{
    id: "Instinct verification controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testPad.axes,
    buttons: Array.from({length: 17}, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: false, value: +testPad.buttons.includes(i),
    })),
  }]});
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const url = `http://127.0.0.1:${server.address().port}`;
const inspect = () => page.evaluate(() => ({...savannaState, ...savannaInspection}));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
async function tap(key) {
  const start = (await inspect()).frame;
  const button = {Enter: 1, KeyP: 9, Photo: 11, Down:13, X:3, Y:2}[key];
  assert.notEqual(button, undefined);
  await page.evaluate(button => testPad.buttons = [button], button);
  await page.waitForFunction(n => savannaState.frame >= n, start + 3);
  await page.evaluate(() => testPad.buttons = []);
  await page.waitForFunction(n => savannaState.frame >= n, start + 6);
}
async function load(game, zh = true, yaw = 0) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(({game, zh, yaw}) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({schema: 2, game, settings: {zh}, view: {yaw, pitch: 0.4}})), {game, zh, yaw});
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap("Enter");
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
async function shot(name) {
  await page.locator("canvas").screenshot({path: resolve(output, `${name}.png`)});
}
try {
  await page.goto(`${url}/?playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  function gameAt(chapter, instinct = "Threat", pact = "Shared") {
    const game = structuredClone(seed);
    game.chapter = chapter; game.story.chapter = chapter;
    Object.assign(game.campaign, {screenplay: 2, scenes_seen: 65535,
      instinct, pact, hunt_target: "Elephant",
      nara_joined: chapter >= 8, sisters_joined: chapter >= 15,
      food_missions_done: 7, food_mission: null});
    game.pride.recruited = true;
    game.pride.cub = instinct !== "Threat" && chapter >= 7;
    game.pride.stores = 10;
    game.player.hunger = 100; game.player.stamina = 100;
    game.wild.next_event = 600; game.wild.raid_checked = true;
    game.wild.secured = [true, true, true];
    game.animals = [];
    return game;
  }
  for (const zh of [true, false]) {
    const game = gameAt(6, "Undecided");
    game.player.pos = {x: 65, z: -30};
    game.campaign.steps = 1; game.pride.cub = true;
    await load(game, zh);
    const choice = await inspect();
    assert.equal(choice.page, 7);
    for(let i=0;i<3;i++)await tap("Enter");
    await shot(`ravine-options-${zh ? "zh" : "en"}`);
    const start = (await inspect()).frame;
    await page.evaluate(() => testPad.buttons = [2]);
    await page.waitForFunction(n => savannaState.frame >= n, start + 3);
    await page.evaluate(() => testPad.buttons = []);
    let selected = await inspect();
    assert.equal(selected.game.campaign.instinct, "Threat");
    assert.equal(selected.game.pride.cub, false);
    assert.ok(selected.game.campaign.instinct_performance > 0);
    assert.ok(selected.instinct_performance_text.length > 0);
    await shot(`ravine-choice-${zh ? "zh" : "en"}`);
    await page.waitForFunction(() => savannaInspection.game.campaign.instinct_performance < 2.4);
    await shot(`ravine-aftermath-${zh ? "zh" : "en"}`);
    await page.waitForFunction(() => savannaInspection.game.chapter === 7);
    checks.push(`Y kills cub, short performance, then chapter 8 (${zh ? "zh" : "en"})`);
    for (const [chapter, scene] of [[8, 4], [24, 12]]) {
      const savedScene = chapter === 24 ? 14 : chapter === 11 ? 15 : chapter === 17 ? 10 : scene;
      const replay = gameAt(chapter);
      replay.campaign.scenes_seen &= ~(1 << savedScene);
      await load(replay, zh);
      assert.equal((await inspect()).page, 7);
      for (let i = 0; i < 4; i++) {
        const s = await inspect();
        assert.deepEqual(s.story, [scene, i]);
        assert.equal(/[\u3400-\u9fff]/u.test(s.story_text.words), zh);
        await shot(`branch-story-${scene}-${i}-${zh ? "zh" : "en"}`);
        await tap("Enter");
      }
      checks.push(`Branch scene ${scene + 1}: four localized pages and illustration`);
    }
    for (const [chapter, scene, field, values] of [
      [6, 3, "instinct", ["Restraint", "Threat"]],
      [11, 13, "hunt_target", ["Elephant", "Giraffe"]],
      [17, 9, "pact", ["Shared", "Separate"]],
    ]) {
      const savedScene = chapter === 24 ? 14 : chapter === 11 ? 15 : chapter === 17 ? 10 : scene;
      for (let selectedChoice = 0; selectedChoice < 2; selectedChoice++) {
        if (chapter === 6 && selectedChoice === 1) continue; // Death performance verified above.
        const candidate = gameAt(chapter);
        candidate.campaign[field] = "Undecided";
        candidate.campaign.scenes_seen &= ~(1 << savedScene);
        candidate.campaign.steps = chapter === 6 ? 1 : 0;
        candidate.pride.cub = chapter === 6;
        await load(candidate, zh);
        assert.deepEqual((await inspect()).story, [scene, 0]);
        for (let i = 0; i < 3; i++) await tap("Enter");
        assert.equal((await inspect()).game.campaign[field], "Undecided");
        await shot(`choice-${chapter}-${selectedChoice}-${zh ? "zh" : "en"}`);
        if (chapter === 6) await tap("X");
        else {
          if (selectedChoice) await tap("Down");
          await tap("Enter");
        }
        const chosen = await inspect();
        assert.equal(chosen.game.campaign[field], values[selectedChoice]);
        assert.ok(chosen.game.campaign.scenes_seen & (1 << savedScene));
        // Continue from a real saved choice, rather than injecting the selected field.
        await page.goto(`${url}/?playtest=1`); await ready();
        assert.equal((await inspect()).game.campaign[field], values[selectedChoice]);
        checks.push(`Chapter ${chapter + 1} choice ${selectedChoice + 1}: last-page input and saved route (${zh ? "zh" : "en"})`);
      }
    }
  }
  for (const pact of ["Shared", "Separate"]) {
    const game = gameAt(22, "Threat", pact);
    game.player.pos = {x: -12, z: -70};
    game.boss_dead = true;
    await load(game);
    const state = await inspect();
    assert.equal(state.objective.label, "X  与科拉蹭颊");
    assert.equal(state.objective.x, -56);
    assert.equal(state.objective.z, -50);
    assert.equal(state.game.campaign.instinct, "Threat");
    await shot(`own-way-${pact.toLowerCase()}`);
    checks.push(`${pact}: return marker guides the first greeting with Kora`);
  }
  const seasons = [];
  for (const chapter of [23, 24]) {
    const game = gameAt(chapter, "Restraint");
    game.player.pos = {x: 58, z: -1};
    await load(game, true, -2.4);
    const s = await inspect();
    seasons.push(s);
    assert.equal(s.wet_season, chapter === 24);
    await tap("Photo");
    await shot(`season-${chapter === 24 ? "green" : "dry"}-jade`);
    game.player.pos = {x: -44, z: -30};
    await load(game, true, -2.4);
    await tap("Photo");
    await shot(`season-${chapter === 24 ? "green" : "dry"}-spring`);
  }
  assert.ok(seasons[1].water_offset.every((level, i) => level > seasons[0].water_offset[i]));
  assert.equal(seasons[1].game.animals.filter(a => a.id >= 90 && a.id < 96).length, 6);
  checks.push("Ending: both pools rise, six prey slots appear, plains turn green");
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "report.json"), JSON.stringify({status: "passed", checks}, null, 2) + "\n");
  console.log(`Passed ${checks.length} instinct and ending browser checks.`);
} finally {
  await context.close(); await browser.close(); server.close();
}
