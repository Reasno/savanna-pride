import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/progression-recovery");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { axes: [0, 0, 0, 0], buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Progression recovery controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testPad.axes,
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: false, value: +testPad.buttons.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", error => errors.push(error.message));
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
function check(name, pass, detail) {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
}
async function frames(n = 4) {
  const start = (await inspect()).frame;
  await page.waitForFunction(goal => savannaState.frame >= goal, start + n);
}
async function tap(button) {
  await page.evaluate(button => { testPad.buttons = [button]; }, button);
  await frames();
  await page.evaluate(() => { testPad.buttons = []; });
  await frames();
}
async function load(game, zh) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: Math.PI, pitch: .62 } })), { game, zh });
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap(1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
async function walkTo(target, reach = 1.5) {
  let s = await inspect();
  for (let i = 0; i < 350 && s.page === 1 && gap(s.game.player.pos, target) > reach; i++) {
    const dx = target.x - s.x, dz = target.z - s.z, length = Math.max(.01, Math.hypot(dx, dz));
    const p = s.camera.position, t = s.camera.target;
    const cameraLength = Math.hypot(t[0] - p[0], t[2] - p[2]);
    const fx = (t[0] - p[0]) / cameraLength, fz = (t[2] - p[2]) / cameraLength;
    await page.evaluate(axes => { testPad.axes = axes; },
      [(-dx * fz + dz * fx) / length, -(dx * fx + dz * fz) / length, 0, 0]);
    await frames(6); s = await inspect();
  }
  await page.evaluate(() => { testPad.axes = [0, 0, 0, 0]; });
  await frames();
  return inspect();
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  function stage(chapter) {
    const game = structuredClone(seed);
    game.chapter = chapter; game.story.chapter = chapter;
    Object.assign(game.campaign, { active: true, screenplay: 2, steps: 1, meals: 0,
      scenes_seen: 131071, food_mission: null, food_missions_done: 7 });
    Object.assign(game.player, { health: 100, hunger: 40, stamina: 100, invulnerable: 600 });
    game.pride.stores = 2; game.animals = []; game.notices = [];
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null,
      safe_for: [600, 600, 600] });
    return game;
  }
  for (const zh of [true, false]) {
    const label = zh ? "zh" : "en";
    for (const [name, pos, center] of [
      ["pearl", { x: 46, z: -12 }, { x: 48, z: -12 }],
      ["spring", { x: -54, z: -40 }, { x: -52, z: -40 }],
    ]) {
      const game = stage(0); game.player.pos = pos;
      await load(game, zh);
      let s = await inspect();
      check(`${label}/${name}: meal marker points off the bank`, gap(s.objective, center) > gap(pos, center) + 1
        && /离开水边|Leave the bank/.test(s.objective_hint), s.objective);
      const drinks = s.game.stats.drinks, meals = s.game.campaign.meals, stores = s.game.pride.stores;
      check(`${label}/${name}: bank X retains drinking`, /饮水|Drink/.test(s.field_prompt), s.field_prompt);
      await tap(3); s = await inspect();
      check(`${label}/${name}: drinking leaves meal and food intact`,
        s.game.stats.drinks === drinks + 1 && s.game.campaign.meals === meals
        && s.game.pride.stores === stores, s.game.campaign.meals);
      s = await walkTo(s.objective);
      check(`${label}/${name}: controller reaches the meal area`, gap(s.game.player.pos, center) > gap(pos, center) + 1
        && /进食|Eat/.test(s.field_prompt), s.field_prompt);
      await tap(3); s = await inspect();
      check(`${label}/${name}: X advances the opening meal`, (s.game.campaign.steps & 2) !== 0
        && s.game.campaign.meals === meals + 1, s.game.campaign);
      await page.locator("canvas").screenshot({ path: resolve(output, `meal-${name}-${label}.png`) });
    }
    const game = stage(2);
    game.player.pos = { x: 17, z: -17 };
    Object.assign(game.pride, { pos: { x: 40, z: -17 }, speed: 0 });
    game.campaign.sena_drink_clock = .5;
    await load(game, zh);
    let s = await inspect();
    check(`${label}: distant saved chapter points back to Sena`, s.chapter === 2
      && gap(s.objective, s.game.pride.pos) < .1
      && /回到岸边|Return to Sena/.test(s.objective_hint), s.objective_hint);
    const clock = s.game.campaign.sena_drink_clock;
    await frames(30); s = await inspect();
    check(`${label}: distant waiting does not claim progress`, s.chapter === 2
      && s.game.campaign.sena_drink_clock === clock, s.game.campaign.sena_drink_clock);
    await page.locator("canvas").screenshot({ path: resolve(output, `sena-return-${label}.png`) });
    await walkTo(s.objective);
    await page.waitForFunction(() => savannaState.chapter === 3);
    s = await inspect();
    check(`${label}: returning by controller finishes drinking`, s.chapter === 3 && s.page === 7, s.chapter);
    await page.locator("canvas").screenshot({ path: resolve(output, `sena-complete-${label}.png`) });

    function stageSpring(steps, player, cub) {
      const game = stage(15);
      Object.assign(game.pride, { recruited: true, cub: true, stores: 6 });
      game.campaign.nara_joined = true; game.campaign.sisters_joined = true;
      game.campaign.instinct = "Restraint"; game.campaign.steps = steps;
      game.player.pos = player; game.player.hunger = 100;
      game.pride.pos = { x: -53.5, z: -34 };
      game.pride.companions[0].pos = { x: -50.5, z: -33 };
      game.pride.companions[1].pos = { x: -55.5, z: -32 };
      game.pride.companions[2].pos = { x: -47.5, z: -32 };
      game.narrative.actors[0].pos = cub;
      game.campaign.group_drink_clock = 0;
      return game;
    }
    await load(stageSpring(1, { x: -50.5, z: -34 }, { x: 0, z: 8 }), zh);
    let spring = await inspect();
    const drinkSite = spring.objective;
    spring = await walkTo(drinkSite, 1);
    check(`${label}: spring drink offers X together`,
      /一起饮水|Drink together/.test(spring.field_prompt), spring.field_prompt);
    await tap(3); spring = await inspect();
    check(`${label}: spring X begins collective drinking`,
      (spring.game.campaign.steps & 2) !== 0, spring.game.campaign.steps);
    check(`${label}: spring prompt stops repeating X together`,
      !/一起饮水|Drink together/.test(spring.field_prompt), spring.field_prompt);
    await page.waitForFunction(() => savannaState.chapter === 16,
      null, { timeout: 45000 });
    spring = await inspect();
    const cub = spring.field_actors.find(a => a.role === "Cub"),
      nara = spring.field_actors.find(a => a.role === "Nara");
    check(`${label}: spring drink finishes while the cub is still walking in`,
      gap(cub.pos, nara.pos) > 3, { cub: cub.pos, nara: nara.pos });
    check(`${label}: spring drink opens the withdrawal chapter`,
      /退到草边|Move into the grass/.test(spring.objective_hint), spring.objective_hint);
    await page.locator("canvas").screenshot({ path: resolve(output, `spring-drink-${label}.png`) });

    await load(stageSpring(3, { x: -50.5, z: -25 }, { x: -49.1, z: -33 }), zh);
    spring = await inspect();
    check(`${label}: strayed spring waiter points back to the bank`,
      gap(spring.objective, drinkSite) < .1
      && /回到岸边|Return to the bank/.test(spring.objective_hint), spring.objective_hint);
    const drinkClock = spring.game.campaign.group_drink_clock;
    await frames(30); spring = await inspect();
    check(`${label}: waiting away from the bank claims no progress`,
      spring.game.campaign.group_drink_clock === drinkClock, spring.game.campaign.group_drink_clock);
    await walkTo(spring.objective, 1);
    await page.waitForFunction(() => savannaState.chapter === 16,
      null, { timeout: 45000 });
    spring = await inspect();
    check(`${label}: returning to the bank resumes drinking`,
      spring.chapter === 16
      && /退到草边|Move into the grass/.test(spring.objective_hint), spring.objective_hint);
    await page.locator("canvas").screenshot({ path: resolve(output, `spring-return-${label}.png`) });

    const trail = stage(16);
    trail.player.pos = { x: -50.5, z: -34 };
    Object.assign(trail.pride, { recruited: true, cub: false, stores: 6 });
    Object.assign(trail.campaign, { steps: 0, nara_joined: true, sisters_joined: true });
    await load(trail, zh);
    let tracks = await inspect();
    check(`${label}: withdrawal starts without a hoofprint inspection`,
      /退到草边|Move into the grass/.test(tracks.objective_hint)
      && !/蹄印|hoofprints/.test(tracks.field_prompt), tracks.objective_hint);
    await tap(3); tracks = await inspect();
    check(`${label}: X at the bank cannot bypass the withdrawal`,
      tracks.chapter === 16 && (tracks.game.campaign.steps & 4) === 0, tracks.game.campaign.steps);
    await walkTo(tracks.objective); tracks = await inspect();
    check(`${label}: withdrawing waits for actual drinking`,
      tracks.chapter === 16 && (tracks.game.campaign.steps & 8) === 0, tracks.game.campaign.steps);
    const inspected = structuredClone(tracks.game);
    await load(inspected, zh); tracks = await inspect();
    check(`${label}: saved withdrawal keeps chapter 17 active`,
      tracks.chapter === 16, tracks.chapter);
    await page.waitForFunction(() => (savannaInspection.game.campaign.steps & 4) !== 0,
      null, { timeout: 120000 });
    tracks = await inspect();
    check(`${label}: drinking opens the ambush rather than the Thorn choice`,
      tracks.chapter === 16 && /扑击|Pounce/.test(tracks.objective_hint), tracks.objective_hint);
    check(`${label}: no Thorn actor appears before chapter 18`,
      !tracks.game.animals.some(a => [120, 121, 122].includes(a.id) && a.health > 0),
      tracks.game.animals.map(a => a.id));
    await page.locator("canvas").screenshot({ path: resolve(output, `spring-ambush-${label}.png`) });
    const hunting = structuredClone(tracks.game);
    for (const a of hunting.animals.filter(a => [96, 97].includes(a.id))) {
      a.health = 1;
    }
    await load(hunting, zh);
    await page.evaluate(() => { testPad.buttons = [6, 0]; });
    for (let i = 0; i < 35; i++) {
      tracks = await inspect();
      if (/收取|Collect/.test(tracks.objective_hint)) break;
      await walkTo(tracks.objective);
      await frames(12);
    }
    await page.evaluate(() => { testPad.buttons = []; });
    tracks = await inspect();
    check(`${label}: pounce leaves a collectable ambush catch`,
      /收取|Collect/.test(tracks.objective_hint), tracks.objective_hint);
    await walkTo(tracks.objective, 3.); await tap(3); tracks = await inspect();
    if (tracks.chapter === 16 && (tracks.game.campaign.steps & 8) !== 0) {
      await walkTo(tracks.objective); tracks = await inspect();
    }
    check(`${label}: collecting the ambush reaches the hunting-ground choice`,
      tracks.chapter === 17, { chapter: tracks.chapter, page: tracks.page,
        steps: tracks.game.campaign.steps, hint: tracks.objective_hint,
        prompt: tracks.field_prompt, pos: tracks.game.player.pos,
        prey: tracks.game.animals.filter(a => [96, 97].includes(a.id)).map(a =>
          ({ id: a.id, pos: a.pos, food: a.food, corpse: a.corpse, health: a.health })) });
  }
  check("no browser errors", errors.length === 0, errors);
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} finally {
  await writeFile(resolve(output, "checks.json"), JSON.stringify({ checks, errors }, null, 2));
  await browser.close(); server.close();
}
