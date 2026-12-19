import assert from "node:assert/strict";
import { resolve } from "node:path";
import { writeFile } from "node:fs/promises";

export async function testFoodMissions(browser, url, output) {
  const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
  await context.addInitScript(() => {
    window.testPad = { buttons: [] };
    Object.defineProperty(navigator, "getGamepads", { value: () => [{
      id: "Food task controller", index: 0, mapping: "standard", connected: true,
      timestamp: performance.now(), axes: [0, 0, 0, 0],
      buttons: Array.from({ length: 17 }, (_, i) => ({
        pressed: testPad.buttons.includes(i), touched: testPad.buttons.includes(i),
        value: testPad.buttons.includes(i) ? 1 : 0,
      })),
    }] });
  });
  const page = await context.newPage(), checks = [], errors = [], consoleErrors = [], requests = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", message => {
    if (message.type() === "error") consoleErrors.push(message.text());
  });
  page.on("requestfailed", request => requests.push({
    url: request.url(), error: request.failure()?.errorText,
  }));
  const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12,
    null, { timeout: 60000 });
  async function frames(n = 3) {
    const start = (await inspect()).frame;
    await page.waitForFunction(n => savannaState.frame >= n, start + n);
  }
  async function tap(button) {
    await page.evaluate(b => testPad.buttons = [b], button); await frames();
    await page.evaluate(() => testPad.buttons = []); await frames();
  }
  async function load(game, zh, readReunionStory = false) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: 0, pitch: 0.35 } })), { game, zh });
    await page.goto(`${url}/?playtest=1`);
    try {
      await ready();
    } catch (error) {
      const state = await page.evaluate(() => ({
        status: document.querySelector("#status")?.textContent,
        frame: globalThis.savannaState?.frame, page: globalThis.savannaState?.page,
      })).catch(() => null);
      await writeFile(resolve(output, "food-mission-loading-failure.json"), JSON.stringify({
        error: error.message, fixture: { chapter: game.chapter, stock: game.pride.stores,
          mission: game.campaign.food_mission, steps: game.campaign.steps, zh },
        state, errors, consoleErrors, requests,
      }, null, 2));
      throw error;
    }
    await page.locator("canvas").click(); await tap(1);
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
    if (readReunionStory) {
      await page.waitForFunction(() => savannaState.page === 7);
      const story = await inspect();
      assert.deepEqual(story.story, [7, 0], "the reunion illustration opens before the reserve goal");
      assert.equal(story.game.campaign.food_mission, 2);
      assert.equal(story.story_text.next, story.objective_hint);
      assert.match(story.story_text.next, zh ? /收集食物/ : /Collect food/);
      for (let i = 0; i < 4; i++) await tap(1);
      assert.ok((await inspect()).game.campaign.scenes_seen & (1 << 7));
      checks.push(`reunion illustration hands off to the reserve goal (${zh ? "zh" : "en"})`);
    } else if ((await inspect()).page === 7) await tap(0);
    assert.equal((await inspect()).page, 1);
  }
  try {
    await page.goto(`${url}/?playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    for (const zh of [true, false]) {
      for (const [id, chapter, target] of [[0, 5, 5], [1, 9, 10], [2, 10, 20]]) {
        for (const stock of [target - 1, target, target + 2]) {
          const game = structuredClone(seed);
          game.chapter = id === 2 ? chapter : chapter - 1;
          game.story.chapter = chapter - 1;
          Object.assign(game.campaign, {
            screenplay: 2, outline: 1, scenes_seen: 32767, steps: 15,
            group_drink_clock: id === 2 ? 3 : 0,
            nara_joined: id > 0, sisters_joined: id > 1, food_mission: null,
            food_missions_done: 0, instinct: "Restraint", pact: "Undecided",
          });
          game.pride.recruited = true;
          game.pride.command = "Hunt";
          game.pride.cub = id > 0;
          game.pride.stores = stock;
          game.pride.pos = { x: 8, z: -38 };
          game.player.pos = { x: 4, z: id === 2 ? -26 : -38 };
          game.player.hunger = 90;
          game.wild.raid_checked = true;
          game.wild.next_event = 600;
          game.wild.safe_for = [600, 600, 600];
          const catchAnimal = structuredClone(seed.animals[0]);
          Object.assign(catchAnimal, { id: 2, health: 0, food: 1, corpse: 600,
            respawn: 600, pos: { x: 4, z: id === 2 ? -24 : -36 }, home: { x: 4, z: id === 2 ? -24 : -36 } });
          game.animals = [catchAnimal];
          const readReunionStory = id === 2 && stock < target;
          if (readReunionStory) game.campaign.scenes_seen &= ~(1 << 7);
          await load(game, zh, readReunionStory);
          let s = await inspect();
          assert.equal(s.chapter, chapter, "completed chapter activates the food task");
          assert.equal(s.game.pride.stores, stock, "activation does not spend food");
          if (stock >= target) {
            assert.equal(s.game.campaign.food_mission, null);
            assert.ok(s.game.campaign.food_missions_done & (1 << id));
            checks.push(`${target} portions (${zh ? "zh" : "en"}): ${stock} existing completes without spending`);
            continue;
          }
          assert.equal(s.game.campaign.food_mission, id);
          assert.deepEqual(s.mission_progress, [stock, target]);
          assert.equal(s.briefing, s.chapter_context);
          assert.ok(s.chapter_context.includes(String(target)));
          assert.equal(/[\u3400-\u9fff]/u.test(s.chapter_context), zh);
          assert.equal(s.subtitle, null, "future chapter dialogue stays dormant");
          assert.match(s.objective.label, /X/);
          await page.locator("canvas").screenshot({
            path: resolve(output, `food-${target}-${zh ? "zh" : "en"}.png`),
          });
          await tap(8);
          assert.equal((await inspect()).page, 3);
          assert.equal((await inspect()).tab, 1);
          await tap(1);
          assert.equal((await inspect()).tab, 0);
          await page.locator("canvas").screenshot({
            path: resolve(output, `food-map-${target}-${zh ? "zh" : "en"}.png`),
          });
          await tap(0);
          assert.equal((await inspect()).tab, 1);
          await page.locator("canvas").screenshot({
            path: resolve(output, `food-journal-${target}-${zh ? "zh" : "en"}.png`),
          });
          await tap(8);
          // Save and resume the unfinished mission before collecting the marked food.
          await load((await inspect()).game, zh);
          s = await inspect();
          assert.equal(s.game.campaign.food_mission, id);
          const hunted = s.food_today.hunted;
          await tap(3);
          s = await inspect();
          assert.equal(s.game.campaign.food_mission, null, "controller X completes the food task");
          assert.ok(s.game.campaign.food_missions_done & (1 << id));
          assert.equal(s.game.pride.stores, target);
          assert.equal(s.food_today.hunted, hunted + 1);
          assert.equal(s.chapter, chapter, "completion starts the waiting chapter");
          const completed = structuredClone(s.game);
          completed.pride.stores = target - 2;
          await load(completed, zh);
          assert.equal((await inspect()).game.campaign.food_mission, null,
            "spending and reloading cannot reopen a completed task");
          checks.push(`${target} portions (${zh ? "zh" : "en"}): trigger, HUD, map, journal, reload, controller collection and completion`);
        }
      }
    }
    assert.deepEqual(errors, []);
    return { mode: "pride food missions", checks };
  } finally { await context.close(); }
}
