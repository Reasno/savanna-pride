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
    health: 180, max_health: 0, alert: 0, roar_exposure: 0, stun: 0, cooldown: 0,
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
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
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
  check("Y starts six-second damage exposure", roaring.game.animals[0].roar_exposure > 5,
    { exposure: roaring.game.animals[0].roar_exposure });
  check("roar displays group ambush feedback", roaring.notices.some(
    n => n.includes("狮群合围")), roaring.notices);
  await page.locator("canvas").screenshot({ path: resolve(output, "roar-exposure.png") });
  await page.waitForFunction(() => {
    const g = savannaInspection.game;
    return g.pride.cooldown > 0 && g.pride.companions[0].cooldown > 0;
  }, null, { timeout: 15000 });
  const attack = await inspect();
  check("both hunters converge and deal doubled bites",
    attack.game.animals[0].health <= 136,
    { health: attack.game.animals[0].health, sena: attack.game.pride.pos,
      nara: attack.game.pride.companions[0].pos });
  check("forage and guard members do not attack",
    attack.game.pride.companions.slice(1).every(c => c.cooldown === 0)
    && attack.game.pride.home_duties.slice(1).join() === "Forage,Guard",
    attack.game.pride.companions.slice(1));
  await page.locator("canvas").screenshot({ path: resolve(output, "roar-surround.png") });
  await page.waitForFunction(() => savannaInspection.game.animals[0].roar_exposure === 0,
    null, { timeout: 15000 });
  check("damage window ends", (await inspect()).game.animals[0].roar_exposure === 0);
  await page.goto(`${url}/?playtest=1&scene=pride`);
  await ready();
  await page.evaluate(game => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({
      schema: 2, settings: { zh: false }, game,
    }));
  }, roaring.game);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  const restored = await inspect();
  check("save reload retains remaining exposure",
    restored.game.animals[0].roar_exposure > 4
    && restored.game.animals[0].roar_exposure <= roaring.game.animals[0].roar_exposure);
  const english = structuredClone(roaring.game);
  english.player.roar = 0;
  english.animals[0].roar_exposure = 0;
  await page.evaluate(game => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({
      schema: 2, settings: { zh: false }, game,
    }));
  }, english);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.locator("canvas").click();
  await page.evaluate(() => { testPad.buttons = [1]; });
  const englishStart = (await inspect()).frame;
  await page.waitForFunction(frame => savannaState.frame > frame + 3, englishStart);
  await page.evaluate(() => { testPad.buttons = [6, 2]; });
  await page.waitForFunction(() => savannaInspection.game.player.roar > 0);
  await page.evaluate(() => { testPad.buttons = [6]; });
  const englishRoar = await inspect();
  check("English controller roar shows localized ambush feedback",
    englishRoar.notices.some(n => n.includes("Surround the prey")),
    englishRoar.notices);
  for (const species of ["Hyena", "Nomad", "Rival"]) {
    const scenario = structuredClone(game);
    Object.assign(scenario.player, { roar: 0, stamina: 100, invulnerable: 600 });
    scenario.pride.pos = { x: 50, z: 30 };
    scenario.pride.companions.forEach(c => { c.pos = { x: 50, z: 30 }; });
    const enemy = structuredClone(prey);
    Object.assign(enemy, { id: 80, species, health: 50, max_health: 0,
      food: 0, pos: { x: 0, z: -35 }, home: { x: 0, z: -35 },
      cooldown: 600, windup: 0, charge: 0, departure: null, arrival: null });
    scenario.animals = [enemy];
    await page.goto(`${url}/?playtest=1&scene=pride`);
    await ready();
    await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({ schema: 2, settings: { zh: true }, game })), scenario);
    await page.goto(`${url}/?playtest=1`);
    await ready();
    check(`${species}: scenario loaded`, (await inspect()).game.animals[0].species === species);
    await page.locator("canvas").click();
    await page.evaluate(() => { testPad.buttons = [1]; });
    const before = (await inspect()).frame;
    await page.waitForFunction(frame => savannaState.frame > frame + 3, before);
    await page.evaluate(() => { testPad.buttons = [2]; });
    await page.waitForFunction(() => savannaInspection.game.player.roar > 0);
    await page.evaluate(() => { testPad.buttons = []; });
    const result = await inspect();
    const retreats = species !== "Rival";
    check(`${species}: Y retreats low-health predators except the king`,
      Boolean(result.game.animals[0].departure) === retreats, result.game.animals[0]);
    check(`${species}: predators never receive doubled damage`,
      result.game.animals[0].roar_exposure === 0);
    if (retreats) {
      check(`${species}: retreat counts as a defeat`,
        result.game.stats.hunts === scenario.stats.hunts + 1);
      check(`${species}: retreat moves continuously`,
        Math.hypot(result.game.animals[0].pos.x, result.game.animals[0].pos.z + 35) < 3);
      await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({ schema: 2, settings: { zh: true }, game })), result.game);
      await page.goto(`${url}/?playtest=1`);
      await ready();
      const restored = await inspect();
      check(`${species}: reload preserves defeat and departure`,
        Boolean(restored.game.animals[0].departure)
        && restored.game.stats.hunts === result.game.stats.hunts);
    }
  }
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
