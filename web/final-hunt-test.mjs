import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/final-hunt-browser");
await mkdir(output, { recursive: true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, executablePath: process.env.SAVANNA_BROWSER_EXECUTABLE,
  args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
await page.addInitScript(() => {
  window.pad = { axes: [0, 0, 0, 0], buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Final hunt controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: pad.axes,
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: pad.buttons.includes(i), touched: false, value: +pad.buttons.includes(i),
    })),
  }] });
  window.exodusTrace = { previous: null, steps: 0, jumps: [], removals: [] };
  const sample = () => {
    const s = globalThis.savannaInspection;
    if (s?.game.campaign.food_stolen && s.game.chapter < 24 && savannaState.page === 1) {
      const a = s.game.animals.find(a => a.id === 0);
      const last = exodusTrace.previous;
      if (last && savannaState.frame > last.frame) {
        if (a) {
          const distance = Math.hypot(a.pos.x - last.pos.x, a.pos.z - last.pos.z);
          const allowance = (savannaState.frame - last.frame) * .05 * 8 + .1;
          if (distance > allowance) exodusTrace.jumps.push({ distance, allowance });
          if (distance > .001) exodusTrace.steps++;
        } else {
          exodusTrace.removals.push(Math.hypot(
            last.pos.x - s.game.player.pos.x, last.pos.z - s.game.player.pos.z));
        }
      }
      exodusTrace.previous = a ? { pos: { ...a.pos }, frame: savannaState.frame } : null;
    }
    requestAnimationFrame(sample);
  };
  requestAnimationFrame(sample);
});
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const frames = async (n = 4) => {
  const s = await inspect();
  await page.waitForFunction(f => savannaState.frame >= f, s.frame + n);
};
const input = (axes = [0, 0, 0, 0], buttons = []) =>
  page.evaluate(({ axes, buttons }) => Object.assign(pad, { axes, buttons }), { axes, buttons });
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
    dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
async function load(game, zh) {
  if ((await inspect()).page === 1) await tap(9);
  await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: 0, pitch: .39 } })), { game, zh });
  await resume();
}
async function walk(destination, radius = 3) {
  let stalled = 0, previous;
  for (let step = 0; step < 260; step++) {
    const s = await inspect(), p = s.game.player.pos;
    if (s.game.chapter === 21 || Math.hypot(destination.x - p.x, destination.z - p.z) < radius) {
      await input(); return s;
    }
    const dx = destination.x - p.x, dz = destination.z - p.z, distance = Math.hypot(dx, dz);
    const sin = Math.sin(s.camera.yaw), cos = Math.cos(s.camera.yaw);
    if (previous && Math.hypot(p.x - previous.x, p.z - previous.z) < .12) stalled++;
    else stalled = 0;
    const angle = stalled > 4 ? (step % 20 < 10 ? .9 : -.9) : 0;
    const nx = dx / distance * Math.cos(angle) - dz / distance * Math.sin(angle);
    const nz = dx / distance * Math.sin(angle) + dz / distance * Math.cos(angle);
    await input([-nx * cos + nz * sin, -nx * sin - nz * cos, 0, 0]);
    previous = p;
    await frames(8);
  }
  throw Error(`Walk stalled at ${JSON.stringify((await inspect()).game.player.pos)} toward ${JSON.stringify(destination)}`);
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  for (const [alive, zh] of [[true, true], [false, false]]) {
    const game = structuredClone(seed), tag = alive ? "family" : "solo";
    const prey = structuredClone(seed.animals.find(a => a.species === "Gazelle"));
    Object.assign(prey, { id: 0, pos: { x: -40, z: 20 }, home: { x: -40, z: 20 },
      health: 34, max_health: 0, departure: null, arrival: null, food: 0, corpse: 0,
      story_fleeing: false, story_returning: false, story_origin: null });
    Object.assign(game, { chapter: 20, territories: [true, true, true], boss_dead: false, animals: [prey] });
    game.story.chapter = 20;
    Object.assign(game.campaign, { active: true, screenplay: 2, geography: 1,
      instinct: alive ? "Restraint" : "Threat", pact: "Shared", nara_joined: true,
      sisters_joined: true, scenes_seen: 131071, steps: 0, food_mission: null,
      food_missions_done: 7, food_stolen: false, stolen_food: 0, absent_prey: [],
      searches: 0, search_clock: 0, final_chase: 0, final_kill_clock: 0, instinct_camp_seen: 7 });
    Object.assign(game.player, { pos: { x: -38, z: 20 }, health: 100, hunger: 100,
      attack: 0, roar: 0, jump: 0, jump_v: 0, invulnerable: 0 });
    Object.assign(game.pride, { recruited: true, cub: alive, stores: 24,
      command: "Forage", home_duties: ["Forage", "Guard", "Idle"] });
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null });
    await load(game, zh);
    let s = await inspect();
    check(`${tag}: stores empty and saved for restoration`, s.game.pride.stores === 0 &&
      s.game.campaign.stolen_food === 24 && s.game.campaign.absent_prey.length === 1, s.game.campaign.stolen_food);
    check(`${tag}: first territory marker`, s.objective.x === -38 && s.objective.z === 20, s.objective);
    await shot(`${tag}-first-search`);
    await tap(8);
    for (let i = 0; i < 2; i++) await tap(5);
    await tap(1);
    s = await inspect();
    check(`${tag}: assignments remain stored but cannot be edited`, s.page === 3 && s.tab === 3 &&
      s.duty_menu === null && s.game.pride.command === "Forage" &&
      s.game.pride.home_duties.join() === "Forage,Guard,Idle", s.duty_menu);
    await shot(`${tag}-work-paused`);
    await tap(0);
    await page.waitForFunction(() => savannaInspection.game.campaign.searches === 1, null, { timeout: 60000 });
    s = await inspect();
    check(`${tag}: first search fails and points east`, s.objective.x === 57 && s.objective.z === 31, s.objective);
    await tap(9); await resume();
    check(`${tag}: reload retains first search and empty stores`, (await inspect()).game.campaign.searches === 1 &&
      (await inspect()).game.pride.stores === 0);
    if (alive) {
      for (const p of [{ x: -22, z: 28 }, { x: 12, z: 35 }, { x: 38, z: 35 }, { x: 57, z: 31 }])
        await walk(p);
      await page.waitForFunction(() => savannaInspection.game.campaign.searches === 2, null, { timeout: 30000 });
      s = await inspect();
      check("family: eastern search points to the last gazelle", s.game.animals.some(a => a.id === 950), s.objective);
      for (const p of [{ x: 38, z: 35 }, { x: 12, z: 35 }, { x: -22, z: 28 }, { x: -48, z: 15 }, { x: -64, z: -8 }])
        await walk(p);
      await page.waitForFunction(() => savannaInspection.game.campaign.searches === 3, null, { timeout: 30000 });
      s = await inspect();
      check("family: last gazelle leads to Ember Ridge", s.game.campaign.final_chase === 1 &&
        s.objective.label.includes("瞪羚"), s.objective);
      await shot("family-gazelle-chase");
      await tap(9);
      const saved = (await inspect()).game;
      await load(saved, zh);
      check("family: reload retains all three searches", (await inspect()).game.campaign.searches === 3);
      await page.waitForFunction(() => {
        const a = savannaInspection.game.animals.find(a => a.id === 950);
        return a && !a.arrival;
      }, null, { timeout: 30000 });
      // Approach the gazelle after it reaches the king's territory.
      const approach = (await inspect()).game;
      const gazelle = approach.animals.find(a => a.id === 950);
      approach.player.pos = { x: gazelle.pos.x + 9, z: gazelle.pos.z };
      await load(approach, zh);
      await page.waitForFunction(() => savannaInspection.game.campaign.final_chase === 2, null, { timeout: 30000 });
      check("family: the kill scene precedes battle", (await inspect()).game.chapter === 20);
      await shot("family-gazelle-kill");
      await page.waitForFunction(() => savannaInspection.game.chapter === 21, null, { timeout: 30000 });
      s = await inspect();
      check("family: the king kills the gazelle and switches to battle", s.game.campaign.final_chase === 3 &&
        s.game.animals.some(a => a.id === 950 && a.health === 0) &&
        (s.objective.label.includes("赤岩") || s.objective.label.includes("Ridge")), s.objective);
      await shot("family-king-seen");
    } else {
      await page.waitForFunction(() => savannaInspection.game.animals.every(a => a.id !== 0), null, { timeout: 60000 });
      await frames();
      const trace = await page.evaluate(() => exodusTrace);
      // The reload starts a new trace: compare every sampled movement and exit.
      check("solo: prey disappears only outside sight", trace.steps > 0 &&
        trace.jumps.length === 0 && trace.removals.length > 0 &&
        trace.removals.every(d => d > 65), trace);
      s = await inspect();
      const mothers = [s.game.pride.pos, ...s.game.pride.companions.map(c => c.pos)];
      check("solo: four lionesses stay at camp", mothers.every(p => Math.hypot(p.x, p.z - 8) < 14), mothers);
      await shot("solo-empty-ground");
    }
    const ending = (await inspect()).game;
    Object.assign(ending, { chapter: 23, boss_dead: true });
    ending.story.chapter = 23;
    Object.assign(ending.campaign, { flagged: true, steps: 0, scenes_seen: 131071 });
    Object.assign(ending.player, { pos: { x: 0, z: 18.5 }, hunger: 100,
      stamina: 100, health: 100, roar: 0, attack: 0, jump: 0, jump_v: 0 });
    await load(ending, zh);
    check(`${tag}: food remains absent before summit roar`, (await inspect()).game.pride.stores === 0);
    await tap(2);
    await page.waitForFunction(() => savannaInspection.game.chapter === 24, null, { timeout: 30000 });
    s = await inspect();
    check(`${tag}: completed roar restores stolen food`, s.game.pride.stores === 24 &&
      s.game.campaign.stolen_food === 0, s.game.pride.stores);
    for (let i = 0; i < 5 && (await inspect()).page !== 1; i++) await tap(1);
    await frames();
    s = await inspect();
    check(`${tag}: completed story restores prey and increases population`,
      s.game.animals.some(a => a.id === 0) &&
      s.game.animals.some(a => a.id >= 90 && a.id < 96), s.game.animals.map(a => a.id));
    await shot(`${tag}-restored`);
    await load(s.game, zh);
    check(`${tag}: reload does not duplicate restored food or prey`, (await inspect()).game.pride.stores === 24 &&
      (await inspect()).game.animals.filter(a => a.id === 0).length === 1);
    await tap(8);
    for (let i = 0; i < 2; i++) await tap(5);
    await tap(1);
    check(`${tag}: assignments can be edited after completion`, (await inspect()).page === 3 &&
      (await inspect()).duty_menu !== null);
    await shot(`${tag}-work-restored`);
    await tap(0); await tap(0);
  }
  check("no browser runtime errors", errors.length === 0, errors);
  await writeFile(resolve(output, "checks.json"), JSON.stringify({ status: "passed", checks }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} finally {
  await writeFile(resolve(output, "partial.json"), JSON.stringify({ checks, errors }, null, 2));
  await browser.close(); server.close();
}
