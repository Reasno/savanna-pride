import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testClarity(browser, url, output) {
  const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
  const page = await context.newPage(), checks = [], errors = [];
  page.on("pageerror", e => errors.push(e.message));
  const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  async function tap(key) {
    const start = (await inspect()).frame;
    await page.keyboard.down(key);
    await page.waitForFunction(n => savannaState.frame >= n, start + 3);
    await page.keyboard.up(key);
    await page.waitForFunction(n => savannaState.frame >= n, start + 6);
  }
  async function load(game, zh) {
    await page.goto(`${url}/?scene=pride&playtest=1`);
    await ready();
    await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({ schema: 2, game, settings: { zh } })), { game, zh });
    await page.goto(`${url}/?playtest=1`);
    await ready();
    await page.locator("canvas").click();
    await tap("Enter");
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
  }
  try {
    await page.goto(`${url}/?playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    for (const zh of [true, false]) {
      for (const chapter of [0, 2, 8, 14, 15, 16, 18, 20, 22, 23]) {
        const game = structuredClone(seed);
        game.chapter = chapter;
        game.story.chapter = chapter;
        game.campaign.screenplay = 2;
        game.campaign.scenes_seen = 65535;
        game.campaign.hunt_target = "Elephant";
        game.campaign.instinct = "Restraint";
        game.campaign.pact = chapter >= 17 ? "Shared" : "Undecided";
        game.campaign.steps = 0;
        game.pride.recruited = chapter >= 4;
        game.pride.cub = chapter >= 7;
        game.campaign.nara_joined = chapter >= 8;
        game.campaign.sisters_joined = chapter >= 15;
        game.player.pos = chapter === 2 ? { x: 39, z: -12 } : { x: 0, z: 8 };
        game.player.hunger = 80;
        game.pride.stores = 10;
        game.wild.next_event = 600;
        game.wild.raid_checked = true;
        game.animals = [];
        // Resume a save without any presentation state.
        game.narrative = { learned: 0 };
        await load(game, zh);
        const initial = await inspect();
        assert.equal(initial.page, 1, `chapter ${chapter + 1}, actual chapter ${initial.chapter + 1}, scene ${initial.story}`);
        assert.equal(initial.chapter, chapter, `resuming chapter ${chapter + 1}`);
        assert.equal(initial.briefing, initial.chapter_context);
        assert.equal(initial.subtitle, null);
        for (const row of initial.localized_chapters) {
          assert.ok(row.goal.length && row.context.length);
          assert.notEqual(row.context, row.hint);
          assert.equal(/[\u3400-\u9fff]/u.test(row.context), zh);
        }
        await page.locator("canvas").screenshot({
          path: resolve(output, `clarity-${chapter + 1}-${zh ? "zh" : "en"}.png`),
        });
        await tap("KeyO");
        const paused = await inspect();
        assert.equal(paused.page, 3);
        assert.equal(paused.tab, 1);
        await tap("Enter");
        assert.equal((await inspect()).tab, 0);
        await page.locator("canvas").screenshot({
          path: resolve(output, `clarity-map-${chapter + 1}-${zh ? "zh" : "en"}.png`),
        });
        if (chapter === 2) {
          await tap("Enter");
          assert.equal((await inspect()).tab, 0, "map has no A action");
        }
        await tap("KeyJ");
        assert.equal((await inspect()).tab, 1);
        await page.locator("canvas").screenshot({
          path: resolve(output, `clarity-journal-${chapter + 1}-${zh ? "zh" : "en"}.png`),
        });
        const journal = await inspect();
        assert.equal(journal.replays_open, false);
        if ([0, 2, 23].includes(chapter)) {
          assert.equal(journal.journey_art_scene, { 0: 0, 2: 1, 23: 12 }[chapter],
            "journey illustration follows the current chapter");
        }
        assert.equal(journal.briefing_remaining, paused.briefing_remaining);
        assert.equal(journal.chapter_context, initial.chapter_context);
        if (chapter === 2) {
          await tap("KeyI");
          assert.equal((await inspect()).page, 3);
          assert.equal((await inspect()).replays_open, true);
          await page.locator("canvas").screenshot({
            path: resolve(output, `clarity-replays-${zh ? "zh" : "en"}.png`),
          });
          await tap("Enter");
          const replay = await inspect();
          assert.equal(replay.page, 7);
          assert.match(replay.story_text.next, zh ? /回看.*日志/u : /replay.*journal/u);
          await tap("KeyJ");
          assert.equal((await inspect()).page, 3);
          assert.equal((await inspect()).replays_open, true);
          await tap("KeyJ");
          assert.equal((await inspect()).replays_open, false);
          await tap("KeyU");
          assert.equal((await inspect()).memories_open, true);
          await tap("KeyJ");
          assert.equal((await inspect()).memories_open, false);
        }
        await tap("KeyO");
        const resumed = await inspect();
        assert.equal(resumed.page, 1);
        assert.equal(resumed.briefing, initial.briefing);
        assert.ok(resumed.briefing_remaining <= paused.briefing_remaining);
        checks.push(`chapter ${chapter + 1} (${zh ? "zh" : "en"}): resumed purpose, HUD, map, journal and reading time`);
      }
    }
    assert.deepEqual(errors, []);
    return { mode: "narrative clarity", checks };
  } finally { await context.close(); }
}
