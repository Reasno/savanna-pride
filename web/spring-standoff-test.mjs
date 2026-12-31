import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { chromium } from "playwright";
import { serve } from "./server.mjs";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/spring-standoff");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
await page.addInitScript(() => {
  window.testPad = [];
  window.testAxes = [0, 0, 0, 0];
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Spring standoff controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testAxes,
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.includes(i), touched: false, value: +testPad.includes(i),
    })),
  }] });
  window.standoffTrace = { approach: false, drinking: false, beforeRoar: null, afterRoar: null };
  const sample = () => {
    const game = globalThis.savannaInspection?.game;
    if (game?.chapter === 19) {
      const king = game.animals.find(a => a.id === 40);
      const deer = [96, 97].map(id => game.animals.find(a => a.id === id));
      const clock = game.campaign.spring_standoff_clock;
      if (king?.arrival && Math.hypot(king.pos.x + 50.5, king.pos.z + 34) < 24)
        standoffTrace.approach = true;
      const snapshot = () => structuredClone({ ...savannaState, ...savannaInspection });
      if (clock === 0 && deer.every(Boolean))
        standoffTrace.beforeRoar = snapshot();
      if (clock === 0 && deer.some(a => a?.drinking.phase === "Drinking" && a.drinking.elapsed >= 1.5))
        standoffTrace.drinking = true;
      if (!standoffTrace.afterRoar && clock > .25 && !king?.arrival &&
          deer.every(a => a?.alert > 0 && a.arrival && a.speed > 3 &&
            a.drinking.phase !== "Drinking"))
        standoffTrace.afterRoar = snapshot();
    }
    requestAnimationFrame(sample);
  };
  requestAnimationFrame(sample);
});
const checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const wait = (fn, arg) => page.waitForFunction(fn, arg, { timeout: 60000 });
const actor = (s, id) => s.game.animals.find(a => a.id === id);
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const check = (name, ok, detail) => {
  assert.ok(ok, `${name}: ${JSON.stringify(detail)}`);
  checks.push(name);
};
async function tap(button) {
  const start = (await inspect()).frame;
  await page.evaluate(button => testPad = [button], button);
  await wait(n => savannaState.frame >= n, start + 4);
  await page.evaluate(() => testPad = []);
  await wait(n => savannaState.frame >= n, start + 8);
}
async function walkTo(destination, radius) {
  await page.evaluate(() => testPad = [6]);
  for (let step = 0; step < 45; step++) {
    const s = await inspect();
    const {pos} = s.game.player;
    const distance = gap(pos, destination);
    if (distance < radius) {
      await page.evaluate(() => { testAxes = [0, 0, 0, 0]; testPad = []; });
      return;
    }
    const dx = (destination.x - pos.x) / distance;
    const dz = (destination.z - pos.z) / distance;
    const sin = Math.sin(s.camera.yaw), cos = Math.cos(s.camera.yaw);
    await page.evaluate(stick => testAxes = stick,
      [-dx * cos + dz * sin, -dx * sin - dz * cos, 0, 0]);
    await wait(frame => savannaState.frame >= frame, s.frame + 6);
  }
  const s = await inspect();
  throw new Error(`Could not walk to ${JSON.stringify(destination)} from ${JSON.stringify(s.game.player.pos)} at yaw ${s.camera.yaw}`);
}
async function load(game, yaw) {
  // Freeze autosave before replacing the scenario's stored checkpoint.
  if ((await inspect()).page === 1) await tap(9);
  await page.evaluate(({ game, yaw }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh: true }, view: { yaw, pitch: .39 } })), { game, yaw });
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await wait(() => document.querySelector("canvas").width === 640);
  await page.locator("canvas").click();
  await tap(1);
}
const shot = stem => page.locator("canvas").screenshot({ path: resolve(output, `${stem}.png`) });

try {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
  const game = (await inspect()).game;
  const bank = { x: -50.5, z: -34 };
  const carcass = { x: -49, z: -33 };
  const zebra = game.animals.find(a => a.species === "Zebra");
  Object.assign(zebra, { id: 103, pos: carcass, home: carcass, health: 0, food: 3,
    corpse: 60, arrival: null, departure: null });
  Object.assign(game, { chapter: 18, animals: [zebra] });
  Object.assign(game.story, { chapter: 18 });
  Object.assign(game.campaign, { screenplay: 2, steps: 7, scenes_seen: 65535 & ~(1 << 11),
    food_missions_done: 7, food_mission: null, pact: "Shared", nara_joined: true,
    sisters_joined: true, raid_started: false });
  Object.assign(game.player, { pos: bank, health: 100, hunger: 100 });
  Object.assign(game.pride, { recruited: true, cub: true, stores: 10,
    command: "Guard", home_duties: ["Guard", "Guard", "Guard"], pos: { x: -8, z: 4 } });
  game.campaign.instinct = "Restraint";
  game.pride.companions.forEach((c, i) => c.pos = { x: -3 + i * 5, z: 4 });
  Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null });
  await load(game, -2.81);
  let s = await inspect();
  check("chapter 19 starts at the carcass", s.page === 1 && s.chapter === 18, s.chapter);
  const initial = actor(s, 40).pos;
  check("the king is staged beyond sight", gap(initial, bank) > 66, initial);
  await tap(3);
  await wait(() => savannaState.chapter === 19);
  s = await inspect();
  check("harvest opens the chapter illustration", s.page === 7, s.page);
  check("chapter handoff preserves both animals' positions",
    gap(actor(s, 40).pos, initial) < 3 && gap(actor(s, 103).pos, carcass) < .01);
  for (let i = 0; i < 4; i++) await tap(1);
  await wait(() => savannaState.page === 1);
  const start = await inspect();
  await wait(from => {
    const king = savannaInspection.game.animals.find(a => a.id === 40);
    return king?.arrival && Math.hypot(king.pos.x - from.x, king.pos.z - from.z) > 3;
  }, actor(start, 40).pos);
  s = await inspect();
  const savedPosition = actor(s, 40).pos;
  const watch = { x: bank.x, z: bank.z + 9 };
  check("the observation objective is away from the shore",
    s.objective.label === "在远处观察泉边" && gap(s.objective, watch) < .1, s.objective);
  await load(s.game, Math.PI);
  s = await inspect();
  check("reload resumes the king's approach", actor(s, 40).arrival &&
    gap(actor(s, 40).pos, savedPosition) < 2, actor(s, 40));
  await walkTo(watch, 1.5);
  await page.waitForFunction(() => standoffTrace.drinking, null, { timeout: 120000 });
  await shot("spring-gazelles-drinking");
  await page.waitForFunction(() =>
    standoffTrace.approach && standoffTrace.beforeRoar && standoffTrace.afterRoar,
    null, { timeout: 120000 });
  const trace = await page.evaluate(() => standoffTrace);
  const beforeRoar = trace.beforeRoar;
  check("gazelles visibly drink before the king's first roar", trace.drinking &&
    [96,97].some(id => actor(beforeRoar,id)?.drinking.phase === "Drinking"));
  s = trace.afterRoar;
  check("the king roars while the player is still outside reply range",
    gap(s.game.player.pos, bank) >= 6 && s.objective.label === "在远处观察泉边",
    { player: s.game.player.pos, objective: s.objective });
  check("king holds the opposite bank with no combat cue",
    !s.combat_prompt && !actor(s, 40).windup && s.game.player.health === 100, s.combat_prompt);
  check("the king's first roar sends the same two gazelles running",
    [96, 97].every(id => {
      const deer = actor(s, id);
      return deer.health === actor(beforeRoar, id).health && deer.alert > 0 &&
        deer.departure == null && deer.arrival && deer.speed > 3 &&
        deer.drinking.phase !== "Drinking" && gap(deer.pos, actor(beforeRoar, id).pos) > .2;
    }));
  await shot("spring-gazelles-after-roar");
  await shot("spring-standoff");
  await wait(() => savannaInspection.objective.label.includes("Y"));
  check("after the roar, the marker moves to the bank", gap((await inspect()).objective, bank) < .1);
  await walkTo(bank, 4.5);
  for (let i = 0; i < 2; i++) await tap(1);
  s = await inspect();
  check("waiting and attacking do not start the raid", s.page === 1 && !s.game.campaign.raid_started);
  await tap(2);
  await wait(() => savannaState.page === 7);
  s = await inspect();
  check("Y answers the king and opens the four-page illustration before the raid",
    s.story[0] === 14 && s.story[1] === 0 && !s.game.campaign.raid_started &&
    s.story_text.next === "返回营地", s.story);
  await shot("spring-standoff-illustration");
  await load(s.game, -2.81);
  s = await inspect();
  check("reload before reading returns to the illustration", s.page === 7 && s.story[0] === 14, s.story);
  for (let i = 0; i < 2; i++) await tap(1);
  await shot("spring-return-motive");
  await tap(1);
  s = await inspect();
  check("surviving cub branch shows the final page",
    s.story[0] === 14 && s.story[1] === 3 && s.story_text.words.length > 0, s.story);
  await shot("spring-return-cub");
  await tap(1);
  await wait(() => savannaState.page === 1);
  s = await inspect();
  check("the decision moves the objective to camp without revealing a raid",
    s.objective.x === 0 && s.objective.z === 8 && s.objective.label === "返回营地" &&
    !s.game.campaign.raid_started && !s.chapter_context.includes("鬣狗"), s.objective);
  check("hyenas do not spawn while still at the spring",
    [150, 151].every(id => !actor(s, id)));
  const beforeCamp = await inspect();
  beforeCamp.game.player.pos = { x: 0, z: -20 };
  await load(beforeCamp.game, 0);
  check("the camp checkpoint loads at its requested position",
    gap((await inspect()).game.player.pos, beforeCamp.game.player.pos) < 1);
  await wait(() => savannaInspection.game.campaign.raid_started);
  check("the raid is revealed only near camp",
    (await inspect()).chapter_context.includes("鬣狗"));
  await wait(() => savannaInspection.game.animals.filter(a => a.id === 150 || a.id === 151)
    .every(a => !a.arrival));
  s = await inspect();
  check("the raid remains in progress at camp after reload",
    s.game.campaign.raid_started && !s.game.campaign.raid_done && [150, 151].every(id => actor(s, id)?.health > 0));
  const lostCub = structuredClone(beforeCamp.game);
  lostCub.player.pos = bank;
  lostCub.campaign.instinct = "Threat";
  lostCub.pride.cub = false;
  lostCub.campaign.steps = 32;
  lostCub.campaign.scenes_seen &= ~(1 << 16);
  lostCub.campaign.spring_standoff_clock = 1.2;
  await load(lostCub, -2.81);
  await wait(() => savannaState.page === 7);
  for (let i = 0; i < 3; i++) await tap(1);
  s = await inspect();
  check("lost cub branch shows the final page",
    s.story[0] === 14 && s.story[1] === 3 && s.story_text.words.length > 0, s.story);
  await shot("spring-return-no-cub");
  const gl = await page.locator("canvas").evaluate(c => (c.getContext("webgl2") ?? c.getContext("webgl")).getError());
  check("no browser or WebGL errors", gl === 0 && errors.length === 0, { gl, errors });
  await writeFile(resolve(output, "spring-standoff-checks.json"), JSON.stringify({ checks }, null, 2) + "\n");
  console.log(`${checks.length} checks passed`);
} catch (error) {
  await writeFile(resolve(output, "spring-standoff-failure.json"),
    JSON.stringify({ checks, errors, trace: await page.evaluate(() => standoffTrace),
      state: await inspect() }, null, 2));
  await shot("spring-standoff-failure");
  throw error;
} finally {
  await browser.close();
  server.close();
}
