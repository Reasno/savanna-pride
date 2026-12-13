import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { testExpedition } from "./expedition-test.mjs";
import { testEnding } from "./ending-test.mjs";
import { testEncounters } from "./encounter-test.mjs";
import { testGuidedChapters } from "./journey-test.mjs";
import { testCombatCues } from "./combat-test.mjs";
import { testFieldActions } from "./field-test.mjs";
import { testOutpost } from "./outpost-test.mjs";

// Feed the browser Gamepad API. Mapping, deadzones, the hosted input bridge,
// Rust controls, simulation and rendering all run normally.
export async function testControllers(browser, url, output, { probe = false } = {}) {
  const reports = [];
  for (const hosted of [false, true]) {
    // The campaign replay checks Chinese objective and interaction copy.
    const context = await browser.newContext({ viewport: { width: 640, height: 480 }, locale: "zh-CN" });
    await context.addInitScript(() => {
      window.testPad = { connected: true, axes: [0, 0, 0, 0], buttons: [] };
      Object.defineProperty(navigator, "getGamepads", {
        value: () => window.testPad.connected ? [{
          id: "Playtest standard controller", index: 0, mapping: "standard",
          connected: true, timestamp: performance.now(), axes: window.testPad.axes,
          buttons: Array.from({ length: 17 }, (_, i) => ({
            pressed: window.testPad.buttons.includes(i),
            touched: window.testPad.buttons.includes(i),
            value: window.testPad.buttons.includes(i) ? 1 : 0,
          })),
        }] : [],
      });
    });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", e => errors.push(e.message));
    page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
    await page.goto(url + (hosted ? "/host.html?playtest=1" : "/?playtest=1"));
    await page.bringToFront();
    let frame = page.mainFrame();
    if (hosted) {
      const canvas = await page.locator("iframe").contentFrame().locator("canvas").elementHandle();
      frame = await canvas.ownerFrame();
    } else {
      await page.locator("canvas").click();
    }
    await frame.waitForFunction(() => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection, null, { timeout: 60000 });
    const inspect = () => frame.evaluate(() => ({ ...savannaState, ...savannaInspection }));
    async function frames(n = 4) {
      const start = (await inspect()).frame;
      await frame.waitForFunction(target => savannaState.frame >= target, start + n);
    }
    async function input(axes = [0, 0, 0, 0], buttons = []) {
      await page.evaluate(({ axes, buttons }) => Object.assign(testPad, { axes, buttons }), { axes, buttons });
    }
    async function hold(axes, buttons = [], n = 8) {
      const before = await inspect();
      await input(axes, buttons);
      await frames(n);
      const during = await inspect();
      await input();
      await frames(3);
      return { before, during, after: await inspect() };
    }
    const tap = button => hold([0, 0, 0, 0], [button], 3);
    const checks = [];
    function check(name, pass, detail) {
      checks.push({ name, pass, ...(detail === undefined ? {} : { detail }) });
      if (!probe) assert.ok(pass, `${hosted ? "hosted" : "standalone"}: ${name}: ${JSON.stringify(detail)}`);
    }
    function basis(s) {
      const { position: p, target: t } = s.camera;
      const length = Math.hypot(t[0] - p[0], t[2] - p[2]);
      const forward = [(t[0] - p[0]) / length, (t[2] - p[2]) / length];
      return { forward, right: [-forward[1], forward[0]] };
    }
    async function motion(name, axes, direction, buttons = []) {
      const { before, during } = await hold(axes, buttons);
      const { right, forward } = basis(before);
      const expected = [right[0] * direction[0] + forward[0] * direction[1], right[1] * direction[0] + forward[1] * direction[1]];
      const displacement = [during.x - before.x, during.z - before.z];
      const projection = displacement[0] * expected[0] + displacement[1] * expected[1];
      check(name, projection > 0.15, { projection, displacement });
      return during;
    }
    await tap(1); // Standard east button maps to Gizlet A / confirm.
    let story = await inspect();
    check("new game opens the chapter CG", story.page === 7 && story.story[0] === 0);
    if (!hosted) await frame.locator("canvas").screenshot({ path: resolve(output, "chapter-cg-opening.png") });
    await tap(1);
    check("A advances the scene with gameplay paused", (await inspect()).story[1] === 1 && (await inspect()).time === story.time);
    await tap(0);
    check("controller starts a new journey", (await inspect()).page === 1);
    await frame.locator("canvas").screenshot({ path: resolve(output, `${hosted ? "hosted" : "standalone"}-controls-start.png`) });
    await motion("left stick right moves screen-right", [1, 0, 0, 0], [1, 0]);
    await frame.locator("canvas").screenshot({ path: resolve(output, `${hosted ? "hosted" : "standalone"}-stick-right.png`) });
    await motion("left stick left moves screen-left", [-1, 0, 0, 0], [-1, 0]);
    await motion("left stick up moves into the view", [0, -1, 0, 0], [0, 1]);
    await motion("left stick down moves out of the view", [0, 1, 0, 0], [0, -1]);
    let sample = await hold([0, 0, 1, 0], [], 10);
    check("right stick right turns view right", sample.during.camera.yaw < sample.before.camera.yaw - 0.1, sample.during.camera.yaw - sample.before.camera.yaw);
    for (const [name, axes, dir] of [
      ["right", [1, 0, 0, 0], [1, 0]], ["left", [-1, 0, 0, 0], [-1, 0]],
      ["up", [0, -1, 0, 0], [0, 1]], ["down", [0, 1, 0, 0], [0, -1]],
    ]) await motion(`rotated camera: left stick ${name}`, axes, dir);
    sample = await hold([0, 0, -1, 0], [], 10);
    check("right stick left turns view left", sample.during.camera.yaw > sample.before.camera.yaw + 0.1);
    sample = await hold([0, 0, 0, -1]);
    check("right stick up looks up", sample.during.camera.pitch < sample.before.camera.pitch);
    sample = await hold([0, 0, 0, 1]);
    check("right stick down looks down", sample.during.camera.pitch > sample.before.camera.pitch);
    sample = await hold([0, 0, 0, 0], [5]);
    check("R1 turns view right", sample.during.camera.yaw < sample.before.camera.yaw);
    sample = await hold([0, 0, 0, 0], [4]);
    check("L1 turns view left", sample.during.camera.yaw > sample.before.camera.yaw);
    for (const [button, name, direction] of [
      [15, "right", [1, 0]], [14, "left", [-1, 0]], [12, "up", [0, 1]], [13, "down", [0, -1]],
    ]) await motion(`D-pad ${name}`, [0, 0, 0, 0], direction, [button]);

    const full = (await hold([1, 0, 0, 0])).during.game.player.speed;
    const half = (await hold([0.6, 0, 0, 0])).during.game.player.speed;
    check("half deflection gives half speed after SDK deadzone", half / full > 0.4 && half / full < 0.6, { full, half });
    sample = await hold([0.1, 0.1, 0, 0]);
    check("stick deadzone keeps lion still", Math.hypot(sample.during.x - sample.before.x, sample.during.z - sample.before.z) < 0.01);
    const diagonal = (await hold([-1, -1, 0, 0])).during.game.player.speed;
    check("diagonal movement has no speed boost", diagonal <= 4.51, diagonal);
    const cameraBeforePause = (await inspect()).camera;
    await tap(9);
    const paused = await inspect();
    await frames(8);
    check("Start pauses simulation", paused.page === 2 && (await inspect()).time === paused.time);
    await tap(9);
    let cameraAfter = (await inspect()).camera;
    check("resume preserves view direction", Math.abs(cameraAfter.yaw - cameraBeforePause.yaw) < 0.001 && Math.abs(cameraAfter.pitch - cameraBeforePause.pitch) < 0.001, { before: cameraBeforePause.yaw, after: cameraAfter.yaw });
    const cameraBeforeJournal = cameraAfter;
    await tap(8);
    check("Back button opens journal", (await inspect()).page === 3);
    await tap(5);
    await tap(1);
    check("unlocked scene can be replayed from the journal", (await inspect()).page === 7);
    await tap(0);
    check("closing a replay returns to the journal", (await inspect()).page === 3);
    await tap(0);
    cameraAfter = (await inspect()).camera;
    check("closing journal preserves view direction", Math.abs(cameraAfter.yaw - cameraBeforeJournal.yaw) < 0.001);
    if (!probe) {
      await page.evaluate(() => { testPad.connected = false; });
      await frames();
      for (const [key, dir] of [["ArrowRight", 1], ["ArrowLeft", -1]]) {
        const before = await inspect(), right = basis(before).right;
        await page.keyboard.down(key);
        await frames(8);
        await page.keyboard.up(key);
        await frames(3);
        const after = await inspect();
        check(`${key} moves with the camera`, ((after.x - before.x) * right[0] + (after.z - before.z) * right[1]) * dir > 0.15);
      }
      await page.evaluate(() => { testPad.connected = true; });
      await frames();
      if (!hosted) {
        await testExpedition({ frame, output, inspect, frames, input, hold, tap, basis, check });
        const game = (await inspect()).game;
        await testEnding({ frame, output, inspect, frames, input, tap, basis, check });
        // Load a saved late campaign so the roster can be exercised without
        // skipping the real opening expedition above.
        game.chapter = 18;
        game.territories = [true, true, true];
        game.pride.recruited = true;
        game.pride.cub = true;
        game.pride.cub_fed = 6;
        game.pride.stores = 14;
        game.player.hunger = 75;
        game.campaign.scenes_seen = 255;
        await tap(9);
        await frame.evaluate(g => {
          const { schema } = JSON.parse(gizletInput.storage.getItem("savanna.journey"));
          gizletInput.storage.setItem("savanna.journey", JSON.stringify({
            schema, settings: { zh: true }, game: g,
          }));
        }, game);
        await page.reload();
        await frame.waitForFunction(() => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection);
        await tap(1);
        await tap(8);
        for (let i = 0; i < 3; i++) await tap(5);
        const roster = await inspect();
        const initialRisk = roster.raid_chance;
        const guardRisk = Math.ceil(initialRisk / 3);
        check("Pride shows the roster, daily food and an unguarded den",
          roster.tab === 3 && roster.food_plan[0] === 16 && initialRisk > 0);
        await frame.locator("canvas").screenshot({ path: resolve(output, "pride-management-zh-640.png") });
        await tap(13);
        await tap(1);
        check("A opens Nara's duty chooser", (await inspect()).duty_menu === 0 && (await inspect()).choice === 1);
        await tap(13);
        let preview = await inspect();
        check("the guard previews both tradeoffs without changing the active duty",
          preview.duty_forecast[0] === 8 && preview.food_plan[0] === 16
          && preview.duty_raid_forecast === guardRisk && preview.raid_chance === initialRisk);
        await frame.locator("canvas").screenshot({ path: resolve(output, "pride-assign-zh-640.png") });
        await tap(0);
        check("B cancels and keeps Nara on forage", (await inspect()).duty_menu === null && (await inspect()).game.pride.home_duties[0] === "Forage");
        await tap(1);
        await tap(13);
        await tap(1);
        const assigned = await inspect();
        check("confirm assigns the guard and updates both forecasts without moving food",
          assigned.game.pride.home_duties[0] === "Guard" && assigned.food_plan[0] === 8
          && assigned.raid_chance === guardRisk && assigned.game.pride.stores === preview.game.pride.stores,
          { duties: assigned.game.pride.home_duties, income: assigned.food_plan[0], risk: assigned.raid_chance, stores: assigned.game.pride.stores });
        const saved = await frame.evaluate(() => JSON.parse(gizletInput.storage.getItem("savanna.journey")));
        check("the appointed guard is in the saved journey", saved.game.pride.home_duties[0] === "Guard");
        await tap(3);
        const book = await inspect();
        const day = book.food_today;
        const closing = day.opening + day.hunted + day.gathered + day.gifts
          - day.player_meals - day.pride_meals - day.shared - day.lost;
        check("X opens a food ledger that reconciles with actual stock",
          book.food_book_open && book.tab === 3 && closing === book.game.pride.stores);
        await frames(8);
        check("reading the food ledger leaves the day paused", (await inspect()).time === book.time);
        await tap(0);
        const rosterAfterLedger = await inspect();
        check("B returns to the same roster and preserves the appointed guard",
          !rosterAfterLedger.food_book_open && rosterAfterLedger.tab === 3
          && rosterAfterLedger.choice === assigned.choice && rosterAfterLedger.raid_chance === guardRisk);

        // This coordinate is at the center of a formerly overhanging scenic hill.
        const edge = saved.game;
        edge.chapter = 24;
        edge.boss_dead = true;
        edge.player.pos = {x: 77.3, z: 67};
        edge.player.yaw = Math.PI / 2;
        edge.pride.pos = {x: 74, z: 64};
        await frame.evaluate(g => {
          gizletInput.storage.setItem("savanna.journey", JSON.stringify({
            schema: 1, settings: { zh: true }, game: g,
          }));
        }, edge);
        await page.reload();
        await frame.waitForFunction(() => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection);
        await tap(1);
        const advance = await hold([0,-1,0,0], [7], 110);
        check("a lion can traverse the former scenery overlap to the real edge",
          advance.during.x > advance.before.x + 4 && advance.during.body_clear
          && advance.during.x + advance.during.body_extents[1][0] <= advance.during.bounds[0] + 0.02,
          { start: advance.before.x, stop: advance.during.x, edge: advance.during.bounds[0] });
        for (let i = 0; i < 4; i++) {
          const orbit = await hold([0,0,1,0], [], 25);
          check("camera can turn beside the perimeter without leaving the map", orbit.during.camera_clear);
        }

        const famine = (await inspect()).game;
        const defeats = famine.stats.defeats;
        const emergency = structuredClone(famine);
        emergency.chapter = 17;
        emergency.pride.stores = 2;
        emergency.player.hunger = 0;
        emergency.wild.meal_cooldown = 3;
        emergency.campaign.supply_income = 0;
        emergency.campaign.supply_cost = 0;
        emergency.campaign.cub_food_clock = 0;
        await tap(9);
        await frame.evaluate(({game, schema}) => {
          gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema, settings: { zh: true }, game}));
        }, {game:emergency, schema:saved.schema});
        await page.reload();
        await frame.waitForFunction(() => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection);
        await tap(1);
        const fed = await inspect();
        check("an empty stomach uses exactly one meal before dual springs without an input",
          fed.page === 1 && fed.game.pride.stores === 1 && fed.game.player.hunger > 35
          && fed.game.campaign.meals === emergency.campaign.meals + 1 && fed.game.stats.defeats === defeats,
          {chapter: fed.chapter, food: fed.game.pride.stores, hunger: fed.game.player.hunger});

        famine.pride.stores = 0;
        famine.player.hunger = 0;
        await tap(9);
        await frame.evaluate(({game, schema}) => {
          gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema, settings: { zh: true }, game}));
        }, {game:famine, schema:saved.schema});
        await page.reload();
        await frame.waitForFunction(() => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection);
        await tap(1);
        await frame.waitForFunction(() => globalThis.savannaState?.page === 8);
        const fallen = await inspect();
        check("with no food or fullness, the lion falls in place exactly once",
          fallen.game.retreat?.cause === "Hunger" && fallen.game.stats.defeats === defeats + 1
          && Math.hypot(fallen.x-famine.player.pos.x, fallen.z-famine.player.pos.z) < 0.1);
        const still = (await hold([0,-1,1,0], [0,9], 4)).during;
        check("movement, camera and time are held during the retreat",
          still.page === 8 && still.x === fallen.x && still.z === fallen.z && still.time === fallen.time
          && still.camera.yaw === fallen.camera.yaw);
        await frame.waitForFunction(() => globalThis.savannaState?.page === 8
          && globalThis.savannaInspection?.retreat_darkness === 1 && !globalThis.savannaInspection?.game.retreat);
        const arrival = await inspect();
        check("the den and camera reset only under the blackout",
          Math.hypot(arrival.x, arrival.z-8) <= 4.1 && arrival.game.player.hunger === 35
          && Math.hypot(arrival.x-arrival.camera.target[0], arrival.z-arrival.camera.target[2]) < 0.01);
        await frame.waitForFunction(() => globalThis.savannaState?.page === 1);
        const resumed = await inspect();
        check("the journey resumes with stable health and no second loss",
          resumed.game.player.health > 0 && resumed.game.player.hunger > 34.8
          && resumed.game.stats.defeats === defeats + 1 && resumed.game.pride.stores === 0);
        await testEncounters({ page, frame, output, schema:saved.schema, inspect, frames, input, tap, basis, check });
        await testGuidedChapters({ page, frame, output, schema:saved.schema, inspect, frames, input, tap, basis, check });
        await testCombatCues({ page, frame, output, schema:saved.schema, inspect, frames, input, tap, basis, check });
        await testFieldActions({ page, frame, output, schema:saved.schema, inspect, frames, input, tap, basis, check });
        await testOutpost({ page, frame, output, schema:saved.schema, inspect, frames, input, tap, basis, check });
      }
    }
    check("no browser errors", errors.length === 0, errors);
    reports.push({ mode: hosted ? "sandboxed gamepad" : "standalone gamepad", checks });
    await context.close();
  }
  await writeFile(resolve(output, probe ? "controls-before.json" : "controls-report.json"), JSON.stringify(reports, null, 2) + "\n");
  return reports;
}
