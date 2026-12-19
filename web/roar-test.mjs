import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/roar");
await mkdir(output, { recursive: true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const checks = [], errors = [];
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Roar controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: testPad.buttons.includes(i),
      value: testPad.buttons.includes(i) ? 1 : 0,
    })),
  }] });
});
const page = await context.newPage();
page.on("pageerror", e => errors.push(e.message));
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
async function sizeCanvas() {
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => {
    const canvas = document.querySelector("canvas");
    return canvas.width === 640 && canvas.height === 480;
  });
}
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
  Object.assign(game.player, { pos: { x: 0, z: -40 }, yaw: 0, hunger: 90,
    stamina: 100, roar: 0, attack: 0 });
  Object.assign(game.pride, { recruited: true, stores: 24, command: "Hunt",
    home_duties: ["Hunt", "Forage", "Guard"], pos: { x: 8, z: -32 },
    health: 120, cooldown: 0 });
  game.pride.companions.forEach((c, i) => Object.assign(c, {
    pos: { x: i === 0 ? -8 : 45 + i * 2, z: i === 0 ? -32 : 30 },
    health: 120, cooldown: 0,
  }));
  const prey = structuredClone(game.animals.find(a => a.species === "Buffalo"));
  Object.assign(prey, { id: 0, pos: { x: 0, z: -34 }, home: { x: 0, z: -34 },
    health: 180, max_health: 0, alert: 0, fright: 0, fright_spent: false, stun: 0, cooldown: 0,
    windup: 0, charge: 0, corpse: 0, departure: null, arrival: null,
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
  await sizeCanvas();
  await page.locator("canvas").click();
  await page.evaluate(() => { testPad.buttons = [1]; });
  const start = (await inspect()).frame;
  await page.waitForFunction(frame => savannaState.frame > frame + 3, start);
  await page.evaluate(() => { testPad.buttons = [6]; });
  await page.waitForFunction(() => savannaInspection.game.player.stalking);
  const quiet = await inspect();
  check("close stalking does not attack before Y", quiet.game.animals[0].health === 180);
  await page.evaluate(() => { testPad.buttons = [6, 2]; });
  await page.waitForFunction(() => savannaInspection.game.player.roar > 0);
  await page.evaluate(() => { testPad.buttons = [6]; });
  const roaring = await inspect();
  check("Y does not frighten healthy prey", roaring.game.animals[0].fright === 0
    && roaring.game.animals[0].health === 180);
  check("roar displays group ambush feedback", roaring.notices.some(
    n => n.includes("从两侧合围")), roaring.notices);
  await page.waitForFunction(() => {
    const g = savannaInspection.game;
    return g.pride.cooldown > 0 && g.pride.companions[0].cooldown > 0;
  }, null, { timeout: 15000 });
  const attack = await inspect();
  check("both hunters converge and deal damage",
    attack.game.animals[0].health < 180,
    { health: attack.game.animals[0].health, sena: attack.game.pride.pos,
      nara: attack.game.pride.companions[0].pos });
  check("forage and guard members do not attack",
    attack.game.pride.companions.slice(1).every(c => c.cooldown === 0)
    && attack.game.pride.home_duties.slice(1).join() === "Forage,Guard");
  await page.locator("canvas").screenshot({ path: resolve(output, "roar-surround.png") });
  const wounded = structuredClone(game);
  Object.assign(wounded.animals[0], { health: 45, cooldown: 20, yaw: 0 });
  Object.assign(wounded.pride, { command: "Idle", home_duties: ["Idle", "Forage", "Guard"] });
  await page.goto(`${url}/?playtest=1&scene=pride`);
  await ready();
  await page.evaluate(game => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({
      schema: 2, settings: { zh: false }, game,
    }));
  }, wounded);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await sizeCanvas();
  await page.locator("canvas").click();
  await page.evaluate(() => { testPad.buttons = [1]; });
  const startWounded = (await inspect()).frame;
  await page.waitForFunction(frame => savannaState.frame > frame + 3, startWounded);
  await page.evaluate(() => { testPad.buttons = [2]; });
  await page.waitForFunction(() => savannaInspection.game.animals[0].fright > 0);
  await page.evaluate(() => { testPad.buttons = []; });
  const fleeing = (await inspect()).game;
  check("Y frightens but does not injure or remove a wounded buffalo",
    fleeing.animals[0].health === 45 && !fleeing.animals[0].departure
    && fleeing.animals[0].fright_spent && fleeing.animals[0].windup === 0);
  await page.waitForFunction(x => Math.abs(savannaInspection.game.animals[0].pos.x - x) > 1,
    fleeing.animals[0].pos.x);
  await page.locator("canvas").screenshot({ path: resolve(output, "roar-flight.png") });
  await page.evaluate(game => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({
      schema: 2, settings: { zh: false }, game,
    }));
  }, fleeing);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  const restored = (await inspect()).game.animals[0];
  check("save reload retains fright and keeps the prey huntable",
    restored.fright > 0 && restored.fright <= fleeing.animals[0].fright
    && restored.fright_spent && restored.health === 45);
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "roar-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} catch (error) {
  await writeFile(resolve(output, "roar-failure.json"), JSON.stringify({
    error: error.message, checks, errors, state: await inspect().catch(() => null),
  }, null, 2));
  throw error;
} finally {
  await browser.close();
  server.close();
}
