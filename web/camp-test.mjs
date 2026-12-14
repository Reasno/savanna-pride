import assert from "node:assert/strict";
import { resolve } from "node:path";
import { writeFile } from "node:fs/promises";

export async function testCampAvoidance(browser, url, output) {
  const context = await browser.newContext({viewport: {width: 640, height: 480}});
  await context.addInitScript(() => {
    window.campPad = [];
    Object.defineProperty(navigator, "getGamepads", {value: () => [{
      id: "Camp controller", index: 0, mapping: "standard", connected: true,
      timestamp: performance.now(), axes: [0, 0, 0, 0],
      buttons: Array.from({length: 17}, (_, i) => ({
        pressed: campPad.includes(i), touched: false, value: Number(campPad.includes(i)),
      })),
    }]});
  });
  const page = await context.newPage(), checks = [], errors = [], traces = [];
  page.on("pageerror", e => errors.push(e.message));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection
    && savannaState.frame > 12, null, {timeout: 60000});
  const inspect = () => page.evaluate(() => ({...savannaState, ...savannaInspection}));
  const frames = async n => {
    const start = (await inspect()).frame;
    await page.waitForFunction(n => savannaState.frame >= n, start + n, {timeout: 30000});
  };
  try {
    await page.goto(`${url}/?playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    for (const [species, health, radius] of [
      ["Gazelle", 34, 19.52], ["Zebra", 64, 19.52], ["Warthog", 86, 19.52],
      ["Buffalo", 180, 19.8], ["Giraffe", 520, 20.62], ["Elephant", 780, 20.95],
    ]) {
      const game = structuredClone(seed);
      game.chapter = 24; game.story.chapter = 24;
      game.campaign.scenes_seen = 32767; game.campaign.food_mission = null;
      game.campaign.food_missions_done = 7;
      game.wild.next_event = 600; game.wild.raid_checked = true;
      game.pride.recruited = false; game.player.pos = {x: 0, z: 8};
      game.player.hunger = 100; game.pride.stores = 30;
      const animal = structuredClone(seed.animals[0]);
      Object.assign(animal, {id: 82, species, health, pos: {x: -12, z: 0},
        home: {x: -12, z: 0}, alert: 0, stun: 1, knock: {x: 10, z: 8},
        arrival: null, departure: null, windup: 0, strike_path: null, charge: 0,
        story_fleeing: false, story_returning: false,
        drinking: {phase: "Drinking", bank: {x: -12, z: 0},
          facing: 0, elapsed: 1, cooldown: 0}});
      game.animals = [animal];
      await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
      await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({schema: 2, game, settings: {zh: true},
          view: {yaw: -2.15, pitch: 0.3}})), game);
      await page.goto(`${url}/?playtest=1`); await ready();
      // Observe every published frame, including the first update after Continue.
      await page.evaluate(({radius, original}) => {
        let sample = savannaInspection;
        window.campTrace = {frames: 0, violations: [], maximumStep: 0,
          before: original, floor: Math.hypot(original.x, original.z - 8), radius};
        Object.defineProperty(globalThis, "savannaInspection", {
          configurable: true, get: () => sample, set(next) {
            sample = next;
            if (savannaState.page !== 1) return;
            const a = next.game.animals.find(a => a.id === 82);
            if (!a) return;
            const trace = campTrace, gap = Math.hypot(a.pos.x, a.pos.z - 8);
            const step = Math.hypot(a.pos.x - trace.before.x, a.pos.z - trace.before.z);
            trace.maximumStep = Math.max(trace.maximumStep, step);
            if (gap < trace.floor - 0.002 || step > 1)
              trace.violations.push({gap, step, floor: trace.floor});
            trace.floor = Math.min(gap, radius);
            trace.before = {...a.pos}; trace.frames++;
          },
        });
      }, {radius, original: animal.pos});
      await page.locator("canvas").click();
      await page.evaluate(() => campPad = [1]); await frames(3);
      await page.evaluate(() => campPad = []); await frames(3);
      assert.equal((await inspect()).page, 1);
      await page.waitForFunction(radius => {
        const a = savannaInspection.game.animals.find(a => a.id === 82);
        return a && Math.hypot(a.pos.x, a.pos.z - 8) >= radius;
      }, radius, {timeout: 25000});
      await frames(100);
      const state = await inspect(), a = state.game.animals.find(a => a.id === 82);
      const trace = await page.evaluate(() => campTrace);
      assert.deepEqual(trace.violations, [], species);
      assert.ok(trace.frames > 100);
      assert.equal(a.health, health);
      assert.equal(a.drinking.phase, "Grazing");
      assert.ok(Math.hypot(a.home.x, a.home.z - 8) > radius);
      traces.push({species, ...trace, pos: a.pos, home: a.home});
      checks.push(`${species}: saved prey walks out, cancels camp drinking, ignores inward impulse and stays outside`);
      if (species === "Gazelle") {
        await page.evaluate(() => {
          document.documentElement.classList.add("hosted");
          window.dispatchEvent(new Event("resize"));
        });
        await page.waitForFunction(() => document.querySelector("canvas").width === 640
          && document.querySelector("canvas").height === 480);
        await page.locator("canvas").screenshot({path: resolve(output, "camp-avoidance.png")});
      }
    }
    assert.deepEqual(errors, []);
    await writeFile(resolve(output, "camp-avoidance-checks.json"),
      JSON.stringify({checks, traces, errors}, null, 2));
    return {mode: "prey camp avoidance", checks, errors};
  } finally { await context.close(); }
}
