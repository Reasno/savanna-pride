import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/pride-rest");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { axes: [0, 0, 0, 0], buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Pride recovery controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testPad.axes,
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: false, value: +testPad.buttons.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
async function frames(n = 4) {
  const start = (await inspect()).frame;
  await page.waitForFunction(goal => savannaState.frame >= goal, start + n);
}
async function tap(button) {
  await page.evaluate(button => { testPad.buttons = [button]; }, button); await frames();
  await page.evaluate(() => { testPad.buttons = []; }); await frames();
}
function check(name, pass, detail) {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
}
const gap = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const game = (await inspect()).game;
  game.chapter = game.story.chapter = 24; game.animals = []; game.notices = [];
  Object.assign(game.campaign, { active: true, screenplay: 2, pact: "Shared", scenes_seen: 131071, mainline_hold: 0, food_mission: null });
  Object.assign(game.player, { pos: { x: -48, z: -45 }, hunger: 100, invulnerable: 600 });
  Object.assign(game.pride, { recruited: true, command: "Hunt", health: 2, stores: 8, pos: { x: -32, z: -25 } });
  game.campaign.nara_joined = true;
  game.pride.home_duties[0] = "Hunt";
  const cliff = { x: -11, z: 11 };
  Object.assign(game.pride.companions[0], { pos: cliff, yaw: Math.PI, health: 2 });
  Object.assign(game.solo_hunters[1], { recovering: true });
  Object.assign(game.wild, { next_event: 600, encounter: null, safe_for: [600,600,600] });
  game.narrative.thorn_ally = { role: "Keeper", pos: { x:-56, z:-45 }, yaw:0, speed:0, phase:0, scrape:false };
  await page.evaluate(game => gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema:2,game,settings:{zh:true}})), game);
  await page.goto(`${url}/?playtest=1`); await ready(); await page.locator("canvas").click(); await tap(1);
  let s = await inspect();
  check("completed shared-pact save keeps its ending", s.chapter === 24 && s.game.campaign.pact === "Shared", s.chapter);
  check("no spring keeper in the world or the current save", !s.field_actors.some(a => a.role === "Keeper") && !("thorn_ally" in s.game.narrative), s.field_actors.map(a=>a.role));
  await page.waitForFunction(() => savannaInspection.game.pride.health > 20, null, {timeout:60000});
  s = await inspect(); const rest = s.game.pride.pos;
  check("assigned follower rests without losing duty", s.game.solo_hunters[0].recovering && s.game.pride.command === "Hunt", s.game.pride.health);
  await page.waitForFunction(() => {
    const g = savannaInspection.game;
    return !g.solo_hunters[0].recovering && g.pride.health >= 120
      && !g.solo_hunters[1].recovering && g.pride.companions[0].health >= 120;
  }, null, {timeout:90000});
  s = await inspect();
  check("injured Nara escapes the camp cliff, heals and keeps her duty",
    gap(cliff, s.game.pride.companions[0].pos) > 1 && s.game.pride.home_duties[0] === "Hunt",
    s.game.pride.companions[0].pos);
  await page.waitForFunction(() => Math.hypot(savannaInspection.game.pride.pos.x-savannaState.x,savannaInspection.game.pride.pos.z-savannaState.z)<8,null,{timeout:60000});
  s = await inspect(); check("healed hunter walks back to the player",gap(rest,s.game.pride.pos)>8 && s.game.pride.command === "Hunt",s.game.pride.pos);
  check("no browser errors", errors.length === 0, errors);
  console.log(JSON.stringify({status:"passed",checks:checks.length}));
} finally {
  await writeFile(resolve(output,"pride-rest-checks.json"),JSON.stringify({checks,errors},null,2));
  await browser.close(); server.close();
}
