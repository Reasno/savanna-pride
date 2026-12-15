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
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Spring standoff controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.includes(i), touched: false, value: +testPad.includes(i),
    })),
  }] });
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
async function load(game, yaw) {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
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
  Object.assign(game.pride, { recruited: true, cub: true, stores: 10, pos: { x: -53, z: -32 } });
  game.campaign.instinct = "Restraint";
  game.pride.companions.forEach((c, i) => c.pos = { x: -49 + i * 2, z: -32 });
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
  await load(s.game, -2.81);
  s = await inspect();
  check("reload resumes the king's approach", actor(s, 40).arrival &&
    gap(actor(s, 40).pos, savedPosition) < 2, actor(s, 40));
  await wait(() => {
    const king = savannaInspection.game.animals.find(a => a.id === 40);
    return king?.arrival && Math.hypot(king.pos.x + 50.5, king.pos.z + 34) < 24;
  });
  await shot("spring-approach");
  await wait(() => {
    const king = savannaInspection.game.animals.find(a => a.id === 40);
    return king && !king.arrival && savannaInspection.game.campaign.spring_standoff_clock > .25;
  });
  s = await inspect();
  check("king holds the opposite bank with no combat cue",
    !s.combat_prompt && !actor(s, 40).windup && s.game.player.health === 100, s.combat_prompt);
  await shot("spring-standoff");
  await wait(() => savannaInspection.objective.label.includes("Y"));
  for (let i = 0; i < 2; i++) await tap(1);
  s = await inspect();
  check("waiting and attacking do not start the raid", s.page === 1 && !s.game.campaign.raid_started);
  await tap(2);
  await wait(() => savannaState.page === 7);
  s = await inspect();
  check("Y answers the king and opens the four-page illustration before the raid",
    s.story[0] === 16 && s.story[1] === 0 && !s.game.campaign.raid_started &&
    s.story_text.next === "返回营地", s.story);
  await shot("spring-standoff-illustration");
  await load(s.game, -2.81);
  s = await inspect();
  check("reload before reading returns to the illustration", s.page === 7 && s.story[0] === 16, s.story);
  for (let i = 0; i < 2; i++) await tap(1);
  await shot("spring-return-motive");
  await tap(1);
  s = await inspect();
  check("surviving cub monologue explains the return",
    s.story_text.words === "不是今天。狩猎时间已过，营地的幼狮会有危险。", s.story_text);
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
  await writeFile(resolve(output, "near-camp-loaded.json"), JSON.stringify(await inspect(), null, 2));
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
  check("lost cub branch uses the camp guard monologue",
    s.story_text.words === "不是今天。狩猎时间已过，先要守卫营地。", s.story_text);
  await shot("spring-return-no-cub");
  const gl = await page.locator("canvas").evaluate(c => (c.getContext("webgl2") ?? c.getContext("webgl")).getError());
  check("no browser or WebGL errors", gl === 0 && errors.length === 0, { gl, errors });
  await writeFile(resolve(output, "spring-standoff-checks.json"), JSON.stringify({ checks }, null, 2) + "\n");
  console.log(`${checks.length} checks passed`);
} catch (error) {
  await writeFile(resolve(output, "failure.json"), JSON.stringify({ error: String(error), state: await inspect(), checks }, null, 2));
  throw error;
} finally {
  await browser.close();
  server.close();
}
