import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/flanking");
await mkdir(output, { recursive: true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const checks = [], errors = [];
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Flanking controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: testPad.buttons.includes(i),
      value: testPad.buttons.includes(i) ? 1 : 0,
    })),
  }] });
});
const page = await context.newPage();
page.on("pageerror", e => errors.push(e.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const check = (name, pass, detail) => {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass, detail });
};
try {
  await page.goto(`${url}/?playtest=1&scene=pride`);
  await ready();
  const { game } = await inspect();
  Object.assign(game, { chapter: 24, territories: [true, true, true], boss_dead: true });
  game.story.chapter = 24;
  Object.assign(game.campaign, { scenes_seen: 65535, food_missions_done: 7,
    nara_joined: true, sisters_joined: true });
  Object.assign(game.wild, { next_event: 600, raid_checked: true });
  game.wild.secured = [true,true,true];
  game.wild.safe_for = [600,600,600];
  Object.assign(game.player, { pos: { x: 0, z: -40 }, yaw: 0, hunger: 90, stalking: true });
  Object.assign(game.pride, { recruited: true, stores: 24, command: "Hunt",
    home_duties: ["Hunt", "Forage", "Guard"], pos: { x: -2, z: -38 }, health: 120 });
  game.pride.companions.forEach((c, i) => Object.assign(c, {
    pos: i === 0 ? { x: 2, z: -38 } : { x: 0, z: 4 }, health: 120, cooldown: 0,
  }));
  const prey = structuredClone(game.animals.find(a => a.species === "Buffalo"));
  assert.ok(prey);
  Object.assign(prey, { id: 0, pos: { x: 0, z: -28 }, home: { x: 0, z: -28 },
    health: 180, max_health: 0, alert: 0, stun: 0, cooldown: 0, windup: 0,
    charge: 0, corpse: 0, departure: null, arrival: null,
    story_fleeing: false, story_returning: false,
    drinking: { ...prey.drinking, phase: "Grazing", cooldown: 600 } });
  game.animals = [prey];
  await page.evaluate(game => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({
      schema: 2, settings: { zh: true }, game,
    }));
  }, game);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  await page.locator("canvas").click();
  await page.evaluate(() => { testPad.buttons = [1,6]; });
  const start = (await inspect()).frame;
  await page.waitForFunction(frame => savannaState.frame > frame + 3, start);
  await page.evaluate(() => { testPad.buttons = [6]; });
  await page.waitForFunction(() => {
    const g = savannaInspection.game, a = g.animals[0];
    return g.player.stalking && g.pride.pos.x - a.pos.x > 5
      && g.pride.companions[0].pos.x - a.pos.x < -5
      && g.pride.pos.z > a.pos.z + 1
      && g.pride.companions[0].pos.z > a.pos.z + 1;
  }, null, { timeout: 45000 });
  const staged = await inspect();
  check("two hunters reach opposite sides", true, {
    prey: staged.game.animals[0].pos, sena: staged.game.pride.pos,
    nara: staged.game.pride.companions[0].pos,
  });
  check("quiet staging does not damage prey", staged.game.animals[0].health === 180);
  check("forage and guard duties remain assigned",
    staged.game.pride.home_duties.slice(1).join() === "Forage,Guard");
  await page.locator("canvas").screenshot({ path: resolve(output, "flanking-staged.png") });
  await page.evaluate(() => { testPad.buttons = [6, 2]; });
  await page.waitForFunction(() => savannaInspection.game.player.roar > 0);
  await page.evaluate(() => { testPad.buttons = [6]; });
  await page.waitForFunction(() => {
    const g = savannaInspection.game;
    return g.pride.cooldown > 0 && g.pride.companions[0].cooldown > 0;
  }, null, { timeout: 30000 });
  const attack = await inspect();
  check("roar triggers both hunters to attack", attack.game.animals[0].health < 180,
    { health: attack.game.animals[0].health });
  check("hunters converge within striking range", Math.hypot(
    attack.game.pride.pos.x - attack.game.animals[0].pos.x,
    attack.game.pride.pos.z - attack.game.animals[0].pos.z) < 4.2);
  await page.locator("canvas").screenshot({ path: resolve(output, "flanking-attack.png") });
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "flanking-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} catch (error) {
  await writeFile(resolve(output, "flanking-failure.json"), JSON.stringify({
    error: error.message, checks, errors, state: await inspect().catch(() => null),
  }, null, 2));
  throw error;
} finally {
  await browser.close();
  server.close();
}
