import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/water-interaction");
await mkdir(output, {recursive: true});
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({headless: true, args: ["--enable-unsafe-swiftshader"]});
const context = await browser.newContext({viewport: {width: 640, height: 480}});
await context.addInitScript(() => {
  window.testPad = {buttons: [], axes: [0, 0, 0, 0]};
  Object.defineProperty(navigator, "getGamepads", {value: () => [{
    id: "Water interaction controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testPad.axes,
    buttons: Array.from({length: 17}, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: testPad.buttons.includes(i),
      value: testPad.buttons.includes(i) ? 1 : 0,
    })),
  }]});
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
page.on("console", m => {if (m.type() === "error") errors.push(m.text());});
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({...savannaState, ...savannaInspection}));
const frames = async n => {
  const start = (await inspect()).frame;
  await page.waitForFunction(target => savannaState.frame >= target, start + n);
};
const pad = (buttons = [], axes = [0, 0, 0, 0]) =>
  page.evaluate(({buttons, axes}) => Object.assign(testPad, {buttons, axes}), {buttons, axes});
async function tap(button) {
  await pad([button]); await frames(3);
  await pad(); await frames(3);
}
function check(name, pass, detail) {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({name, pass: true});
}
async function load(game) {
  await pad();
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({schema: 2, game, settings: {zh: true}, view: {yaw: 0, pitch: .4}})), game);
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click();
  await tap(1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  assert.equal((await inspect()).page, 1);
  return inspect();
}
try {
  await page.goto(`${url}/?playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  function stage(pos, stamina, chapter = 24) {
    const game = structuredClone(seed);
    game.chapter = chapter; game.story.chapter = chapter;
    Object.assign(game.campaign, {scenes_seen: 65535, food_mission: null, food_missions_done: 7});
    Object.assign(game.wild, {next_event: 600, raid_checked: true, encounter: null, safe_for: [600, 600, 600]});
    Object.assign(game.player, {pos, stamina, hunger: 40, health: 100});
    game.pride.recruited = false; game.pride.stores = 4;
    game.animals = [];
    return game;
  }
  for (const [bank, pos] of [["east", {x: 44, z: -12}], ["spring", {x: -52, z: -38}]]) {
    for (const stamina of [50, 100]) {
      const initial = await load(stage(pos, stamina));
      check(`${bank}/${stamina}: loaded shore offers drinking`, initial.interaction === "X  饮水", initial.interaction);
      for (let i = 1; i <= 3; i++) {
        await tap(3);
        const s = await inspect();
        check(`${bank}/${stamina}: X press ${i} drinks without eating`,
          s.game.stats.drinks === initial.game.stats.drinks + i
          && s.interaction === "X  饮水" && s.game.player.stamina === 100
          && s.game.pride.stores === initial.game.pride.stores
          && s.game.campaign.meals === initial.game.campaign.meals,
          {prompt: s.interaction, food: s.game.pride.stores, drinks: s.game.stats.drinks});
      }
      if (stamina === 100) {
        await page.locator("canvas").screenshot({path: resolve(output, `${bank}-full-stamina.png`)});
      }
    }
  }
  for (const pos of [{x: 31, z: -12}, {x: -52, z: -30}]) {
    let s = await load(stage(pos, 50));
    check("distant bank offers no drinking", s.interaction !== "X  饮水", s.interaction);
    const drinks = s.game.stats.drinks;
    await tap(3);
    s = await inspect();
    check("distant bank X does not drink", s.game.stats.drinks === drinks, s.game.stats.drinks);
  }
  let s = await load(stage({x: 28, z: -12}, 100));
  check("away from shore X offers eating", s.interaction === "X  进食", s.interaction);
  await tap(3);
  s = await inspect();
  check("away from shore X consumes one meal", s.game.pride.stores === 3 && s.game.player.hunger > 60, s.interaction);

  const pickup = stage({x: 44, z: -12}, 100);
  const prey = structuredClone(seed.animals.find(a => a.species === "Gazelle"));
  Object.assign(prey, {id: 82, pos: {x: 45, z: -12}, home: {x: 45, z: -12}, health: 0, corpse: 30, food: 1});
  pickup.animals = [prey];
  s = await load(pickup);
  check("nearby catch can still be collected at the shore", s.interaction === "X  收集食物", s.interaction);
  await tap(3);
  s = await inspect();
  check("after collection X returns to drinking", s.game.pride.stores === 5 && s.interaction === "X  饮水", s.interaction);

  s = await load(stage({x: 44, z: -12}, 50, 14));
  check("dry eastern riverbed offers no drinking", s.interaction !== "X  饮水", s.interaction);
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "checks.json"), JSON.stringify({checks, errors}, null, 2));
  console.log(JSON.stringify({status: "passed", checks: checks.length, output}));
} finally {
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
