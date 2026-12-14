import assert from "node:assert/strict";
import { resolve } from "node:path";
import { writeFile } from "node:fs/promises";

export async function testDrinking(browser, url, output, {species: selectedSpecies = ["Gazelle", "Zebra", "Warthog", "Buffalo"]} = {}) {
  const context = await browser.newContext({viewport: {width: 640, height: 480}});
  await context.addInitScript(() => {
    window.testPad = {buttons: [], axes: [0, 0, 0, 0]};
    Object.defineProperty(navigator, "getGamepads", {value: () => [{
      id: "Waterbank controller", index: 0, mapping: "standard", connected: true,
      timestamp: performance.now(), axes: testPad.axes,
      buttons: Array.from({length: 17}, (_, i) => ({
        pressed: testPad.buttons.includes(i), touched: testPad.buttons.includes(i),
        value: testPad.buttons.includes(i) ? 1 : 0,
      })),
    }]});
  });
  const page = await context.newPage(), checks = [], errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  const inspect = () => page.evaluate(() => ({...savannaState, ...savannaInspection}));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12,
    null, {timeout: 60000});
  const frames = async n => {
    const start = (await inspect()).frame;
    await page.waitForFunction(n => savannaState.frame >= n, start + n, {timeout: 30000});
  };
  const pad = (buttons = [], axes = [0, 0, 0, 0]) => page.evaluate(
    ({buttons, axes}) => Object.assign(testPad, {buttons, axes}), {buttons, axes});
  function steer(s, target, speed = 1) {
    const dx = target.x - s.game.player.pos.x, dz = target.z - s.game.player.pos.z;
    const distance = Math.max(0.01, Math.hypot(dx, dz));
    const p = s.camera.position, t = s.camera.target;
    const length = Math.hypot(t[0] - p[0], t[2] - p[2]);
    const fx = (t[0] - p[0]) / length, fz = (t[2] - p[2]) / length;
    return [(-dx * fz + dz * fx) / distance * speed,
      -(dx * fx + dz * fz) / distance * speed, 0, 0];
  }
  async function tap(button, held = []) {
    await pad([...held, button]); await frames(3);
    await pad(held); await frames(3);
  }
  async function load(game, yaw = 0, held = []) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game, yaw}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema: 2, game, settings: {zh: true}, view: {yaw, pitch: 0.4}})), {game, yaw});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click();
    await tap(1, held);
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
    assert.equal((await inspect()).page, 1);
  }
  try {
    await page.goto(`${url}/?playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    for (const species of selectedSpecies) {
      const game = structuredClone(seed);
      game.chapter = 24;
      game.story.chapter = 24;
      game.campaign.scenes_seen = 32767;
      game.campaign.food_mission = null;
      game.campaign.food_missions_done = 7;
      game.wild.next_event = 600;
      game.wild.raid_checked = true;
      game.wild.safe_for = [600, 600, 600];
      game.pride.recruited = false;
      game.pride.stores = 4;
      game.player.pos = {x: 69, z: -20};
      game.player.hunger = 100;
      const prey = structuredClone(seed.animals.find(a => a.species === species) || seed.animals[0]);
      Object.assign(prey, {id: 82, species, pos: {x: 61, z: -3}, home: {x: 61, z: -3},
        health: {Gazelle: 42, Zebra: 65, Warthog: 80, Buffalo: 180}[species],
        alert: 0, stun: 0, departure: null, arrival: null, story_fleeing: false, story_returning: false,
        drinking: {phase: "Grazing", bank: {x: 0, z: 0}, facing: 0, elapsed: 0, cooldown: 0}});
      // Use the species' full health from an existing animal when available.
      const same = seed.animals.find(a => a.species === species);
      if (same) prey.health = same.health;
      game.animals = [prey];
      const yaw = Math.atan2(prey.pos.x - game.player.pos.x, prey.pos.z - game.player.pos.z);
      await load(game, yaw);
      assert.equal((await inspect()).game.animals[0].drinking.phase, "Going");
      await page.waitForFunction(() => savannaInspection.game.animals[0].drinking.phase === "Drinking"
        && savannaInspection.game.animals[0].drinking.elapsed > 1.2, null, {timeout: 45000});
      const drinking = (await inspect()).game;
      assert.equal(drinking.animals[0].speed, 0);
      await page.locator("canvas").screenshot({path: resolve(output, `drinking-${species.toLowerCase()}.png`)});
      await page.waitForFunction(() => savannaInspection.game.animals[0].drinking.phase === "Returning",
        null, {timeout: 15000});
      await page.waitForFunction(() => savannaInspection.game.animals[0].drinking.phase === "Grazing",
        null, {timeout: 45000});
      const returned = (await inspect()).game.animals[0];
      assert.ok(Math.hypot(returned.pos.x - returned.home.x, returned.pos.z - returned.home.z) < 0.4);
      assert.equal(returned.health, prey.health);
      checks.push(`${species}: walk, lower head, drink, raise head, return`);

      // Resume mid-drink with the lion just outside its stealth detection gap.
      const stalk = structuredClone(drinking);
      const bank = stalk.animals[0].drinking.bank;
      stalk.player.pos = {x: bank.x + 4.3, z: bank.z};
      stalk.player.stalking = true;
      stalk.player.yaw = -Math.PI / 2;
      await load(stalk, -Math.PI / 2, [6]);
      assert.equal((await inspect()).game.animals[0].drinking.phase, "Drinking");
      await frames(8);
      assert.equal((await inspect()).game.animals[0].alert, 0, "stealth approach stays quiet");
      await pad([6], [0, -0.5, 0, 0]);
      await page.waitForFunction(() => savannaInspection.game.animals[0].alert > 0,
        null, {timeout: 15000});
      await pad();
      assert.equal((await inspect()).game.animals[0].drinking.phase, "Grazing");
      checks.push(`${species}: saved drink resumes; controller stealth approach triggers escape inside detection range`);

      const hunt = structuredClone(drinking);
      const animal = hunt.animals[0];
      hunt.player.pos = {x: animal.pos.x, z: animal.pos.z - 4.3};
      hunt.player.yaw = 0;
      hunt.player.stamina = 100;
      hunt.pride.stores = 0;
      animal.health = 1;
      hunt.player.stalking = true;
      await load(hunt, 0, [6]);
      for (let step = 0; step < 180; step++) {
        const state = await inspect(), prey = state.game.animals[0];
        if (prey.health === 0) break;
        const gap = Math.hypot(prey.pos.x - state.x, prey.pos.z - state.z);
        const quiet = prey.alert === 0;
        await pad(gap < 4.1 ? [1, ...(quiet ? [6] : [])] : quiet ? [6] : [7],
          steer(state, prey.pos));
        await frames(4);
      }
      await pad();
      assert.equal((await inspect()).game.animals[0].health, 0, "waterbank prey remains huntable");
      for (let step = 0; step < 12; step++) {
        const state = await inspect();
        const dx = state.game.animals[0].pos.x - state.game.player.pos.x;
        const dz = state.game.animals[0].pos.z - state.game.player.pos.z;
        const gap = Math.hypot(dx, dz);
        if (gap < 2.8) break;
        await pad([], steer(state, state.game.animals[0].pos, 0.5));
        await frames(5);
      }
      await pad();
      await tap(3);
      const collected = await inspect();
      await writeFile(resolve(output, `drinking-${species.toLowerCase()}-collection.json`),
        JSON.stringify(collected, null, 2));
      assert.ok(collected.game.pride.stores > 0, `${species} waterbank catch can be collected: ${collected.interaction}`);
      checks.push(`${species}: controller bite and food collection at bank`);
      await writeFile(resolve(output, "drinking-progress.json"), JSON.stringify({checks, errors}, null, 2));
    }
    assert.deepEqual(errors, []);
    return {mode: "common prey drinking", checks, errors};
  } finally { await context.close(); }
}
