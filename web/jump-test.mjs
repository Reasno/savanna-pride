import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/jump");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true,
  executablePath: process.env.SAVANNA_BROWSER_EXECUTABLE, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { buttons: [], axes: [0, 0, 0, 0] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Jump controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: testPad.axes,
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: false,
      value: +testPad.buttons.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const frames = async n => {
  const start = (await inspect()).frame;
  await page.waitForFunction(frame => savannaState.frame >= frame, start + n);
};
const check = (name, pass, detail) => {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
};
try {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
  const { game } = await inspect();
  Object.assign(game, { chapter: 24, territories: [true, true, true], boss_dead: true });
  game.story.chapter = 24;
  game.campaign.scenes_seen = 65535;
  Object.assign(game.wild, { next_event: 600, raid_checked: true, safe_for: [600, 600, 600] });
  Object.assign(game.player, { pos: { x: 0, z: -40 }, yaw: 0, jump: 0, jump_v: 0,
    jump_elapsed: 0, ledge_jump: false, landing: 0, evade: 0, attack: 0, stamina: 100 });
  game.animals = [];
  game.pride.recruited = false;
  await page.evaluate(game => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({
      schema: 2, settings: { zh: true }, game, view: { yaw: 0, pitch: 0.4 },
    }));
  }, game);
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.locator("canvas").click();
  await page.evaluate(() => { testPad.buttons = [1]; });
  await frames(3);
  await page.evaluate(() => {
    testPad.buttons = [];
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  const start = await inspect();
  await page.locator("canvas").screenshot({ path: resolve(output, "jump-ground.png") });
  await page.evaluate(() => {
    window.jumpSamples = [];
    window.jumpAirImage = null;
    window.jumpLandingImage = null;
    window.sampleJump = true;
    const sample = s => {
      if (s && sampleJump) {
        if (s.game.player.jump_prepare > 0 || s.game.player.jump > 0) {
          testPad.buttons = [];
          testPad.axes = [0,0,0,0];
        }
        jumpSamples.push({ time: savannaState.time, height: s.game.player.jump,
          pos: s.game.player.pos, landing: s.jump_landing,
          prepare: s.game.player.jump_prepare, evade: s.game.player.evade,
          attack: s.game.player.attack, elapsed: s.game.player.jump_elapsed });
        if (s.game.player.jump > 0.8 && !jumpAirImage) {
          jumpAirImage = document.querySelector("canvas").toDataURL("image/png");
        }
        if (s.jump_landing > 0 && !jumpLandingImage) {
          jumpLandingImage = document.querySelector("canvas").toDataURL("image/png");
        }
      }
    };
    let inspection = globalThis.savannaInspection;
    Object.defineProperty(globalThis, "savannaInspection", {
      configurable: true,
      get: () => inspection,
      set: value => { inspection = value; sample(value); },
    });
    testPad.axes = [0.95,-0.31,0,0];
    testPad.buttons = [0];
  });
  await page.waitForFunction(() => jumpSamples.some(s => s.height > 0.75));
  const apex = await page.evaluate(() => jumpSamples.reduce(
    (highest, sample) => sample.height > highest.height ? sample : highest));
  check("shallow forward diagonal + B has clearly visible height", apex.height > 0.75,
    { height: apex.height, elapsed: apex.elapsed });
  await page.waitForFunction(() => jumpAirImage && jumpLandingImage
    && savannaInspection.game.player.jump === 0);
  const landing = await inspect();
  const images = await page.evaluate(() => ({ air: jumpAirImage, land: jumpLandingImage }));
  await writeFile(resolve(output, "jump-airborne.png"), Buffer.from(images.air.split(",")[1], "base64"));
  await writeFile(resolve(output, "jump-landing.png"), Buffer.from(images.land.split(",")[1], "base64"));
  const distance = Math.hypot(landing.x - start.x, landing.z - start.z);
  const heading = start.camera.yaw;
  const dx = landing.x - start.x, dz = landing.z - start.z;
  const forwardTravel = dx * Math.sin(heading) + dz * Math.cos(heading);
  const lateralTravel = -dx * Math.cos(heading) + dz * Math.sin(heading);
  check("diagonal jump follows the input even when lateral travel dominates",
    lateralTravel > forwardTravel && forwardTravel > 0, { lateralTravel, forwardTravel });
  check("jump keeps controlled 2.4m travel", Math.abs(distance - 2.4) < 0.02, { distance });
  check("landing returns to the ground", landing.game.player.jump === 0
    && landing.game.player.jump_v === 0 && !landing.game.player.ledge_jump);
  check("one diagonal + B press produces one jump", landing.game.stats.jumps - start.game.stats.jumps === 1);
  check("jump does not count as a dodge", landing.game.stats.dodges === start.game.stats.dodges);
  await page.waitForFunction(() => savannaInspection.jump_landing === 0);
  await page.evaluate(() => { sampleJump = false; });
  const samples = await page.evaluate(() => jumpSamples);
  check("landing animation is recorded", samples.some(s => s.landing > 0));
  const peak = Math.max(...samples.map(s => s.height));
  check("sampled peak stays near 0.87m", peak > 0.8 && peak < 0.88, { peak });
  const firstAir = samples.find(s => s.height > 0);
  const firstLanding = samples.find(s => s.landing > 0);
  const flight = firstLanding.time - firstAir.time + firstAir.elapsed;
  check("jump has a readable flight arc", flight >= 0.63 && flight < 0.70, { flight });
  check("jump has grounded preparation", samples.some(s=>s.prepare>0 && s.height===0));
  check("jump has no dodge protection", samples.every(s=>s.evade===0));
  check("landing clears without a second launch", (await inspect()).game.player.jump === 0);
  await page.evaluate(() => { testPad.axes = [0,-1,0,0]; testPad.buttons = [7]; });
  await frames(20);
  const running = await inspect();
  check("sprint builds takeoff momentum", running.game.player.speed > 7.5, running.game.player.speed);
  await page.evaluate(() => {
    jumpSamples = [];
    jumpAirImage = null;
    jumpLandingImage = null;
    sampleJump = true;
    testPad.buttons = [0,7];
  });
  await page.waitForFunction(() => jumpAirImage && jumpLandingImage
    && savannaInspection.game.player.jump === 0);
  const sprintLanding = await inspect();
  const sprintSamples = await page.evaluate(() => jumpSamples);
  const takeoff = sprintSamples.find(s=>s.prepare>0);
  assert.ok(takeoff, "sprint jump preparation must be sampled");
  const sprintDistance = Math.hypot(sprintLanding.x-takeoff.pos.x, sprintLanding.z-takeoff.pos.z);
  check("sprint jump carries momentum after releasing the controls",
    Math.abs(sprintDistance-running.game.player.speed*0.64) < 0.06
      && sprintDistance > distance*2, {distance:sprintDistance, slowDistance:distance});
  check("sprint jump keeps the same height",
    Math.max(...sprintSamples.map(s=>s.height)) > 0.8
      && Math.max(...sprintSamples.map(s=>s.height)) < 0.88);
  await page.locator("canvas").screenshot({path:resolve(output,"sprint-jump-landed.png")});
  await page.evaluate(() => { sampleJump = false; });
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "jump-checks.json"), JSON.stringify({ checks, samples, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} catch (error) {
  await writeFile(resolve(output, "jump-failure.json"), JSON.stringify({
    error: error.message, checks, errors, state: await inspect().catch(() => null),
  }, null, 2));
  throw error;
} finally {
  await browser.close();
  server.close();
}
