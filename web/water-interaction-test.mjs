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
  let eatStage = stage({x: 28, z: -12}, 100);
  eatStage.player.health = 70;
  let s = await load(eatStage);
  check("away from shore X offers eating", s.interaction === "X  进食", s.interaction);
  await tap(3);
  s = await inspect();
  check("away from shore X consumes one meal", s.game.pride.stores === 3 && s.game.player.hunger > 60, s.interaction);

  // Eating repeats without a cooldown until health is full; the full-health
  // prompt then blocks further consumption.
  const chain = stage({x: 28, z: -12}, 100);
  chain.player.health = 1;
  chain.pride.stores = 30;
  s = await load(chain);
  let chainMeals = 0;
  while (s.interaction === "X  进食" && chainMeals < 30) {
    const before = s.game.player.health;
    const storesBefore = s.game.pride.stores;
    await tap(3);
    s = await inspect();
    chainMeals++;
    check(`consecutive meal ${chainMeals} heals and spends one portion`,
      s.game.player.health > before && s.game.pride.stores === storesBefore - 1,
      [before, s.game.player.health, storesBefore, s.game.pride.stores]);
  }
  check("meals stop exactly at full health", s.interaction === "生命已满，无需进食。", s.interaction);
  const fullStores = s.game.pride.stores;
  await tap(3);
  s = await inspect();
  check("extra X at full health spends nothing", s.game.pride.stores === fullStores, s.game.pride.stores);

  // A hungry lion can eat at full health to restore hunger; health does not
  // move, and the next portion is refused once hunger is no longer low.
  // Chapter 10 keeps the double-spring automatic meal path inactive.
  const hungryFull = stage({x: 28, z: -12}, 100, 10);
  const maxHealth = 100 + (hungryFull.player.skills?.[2] ?? 0) * 22;
  hungryFull.player.health = maxHealth;
  hungryFull.player.hunger = 10;
  s = await load(hungryFull);
  check("full health but hungry still offers eating", s.interaction === "X  进食",
    {prompt: s.interaction, hp: s.game.player.health, hunger: s.game.player.hunger,
      skills: s.game.player.skills, combat: s.in_combat, stores: s.game.pride.stores,
      pos: s.game.player.pos});
  const hungryStores = s.game.pride.stores;
  await tap(3);
  s = await inspect();
  check("meal at full health spends food and restores hunger",
    s.game.player.health === maxHealth && s.game.pride.stores === hungryStores - 1
      && s.game.player.hunger >= 25,
    {hp: s.game.player.health, hunger: s.game.player.hunger, stores: s.game.pride.stores});
  check("full and no longer hungry blocks eating", s.interaction === "生命已满，无需进食。", s.interaction);
  await tap(3);
  s = await inspect();
  check("blocked meal spends nothing", s.game.pride.stores === hungryStores - 1, s.game.pride.stores);

  // An alerted dangerous animal within 12 m puts the player in combat, where
  // X only shows the block hint and never spends food.
  const fight = stage({x: 28, z: -12}, 100);
  fight.player.health = 70;
  const foeTemplate = seed.animals.find(a => ["Buffalo", "Hyena", "Rival", "Nomad", "Warthog"].includes(a.species))
    ?? seed.animals[0];
  const foe = structuredClone(foeTemplate);
  Object.assign(foe, {id: 901, species: "Buffalo", health: 100, alert: 5, windup: 0, cooldown: 0,
    pos: {x: 28, z: -8}, home: {x: 28, z: -8}, departure: null, arrival: null});
  fight.animals = [foe];
  s = await load(fight);
  check("near alerted animal flags combat", s.in_combat === true, String(s.in_combat));
  check("combat replaces the eat prompt", s.interaction === "战斗中无法进食。", s.interaction);
  const combatStores = s.game.pride.stores;
  const combatMeals = s.game.campaign.meals;
  await tap(3);
  s = await inspect();
  check("combat X never eats", s.game.pride.stores === combatStores && s.game.campaign.meals === combatMeals,
    [s.game.pride.stores, s.game.campaign.meals]);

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
