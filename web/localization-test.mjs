import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";
import { testStories } from "./story-test.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/localization";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({
  headless: true, args: ["--enable-unsafe-swiftshader"],
});
const url = `http://127.0.0.1:${server.address().port}`;
const results = [], errors = [];
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
const page = await context.newPage();
page.on("pageerror", error => errors.push(error.message));
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const chinese = text => /[\u3400-\u9fff]/u.test(text);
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
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
try {
  await page.goto(`${url}/?playtest=1`);
  await ready();
  const seed = structuredClone((await inspect()).game);
  for (const zh of [false, true]) {
    for (const chapter of [0, 3, 8, 11, 16, 23]) {
      const game = structuredClone(seed);
      game.chapter = chapter;
      game.story.chapter = chapter;
      game.campaign.screenplay = 2;
      game.campaign.scenes_seen = 65535;
      game.campaign.hunt_target = "Elephant";
      game.campaign.instinct = "Restraint";
      game.campaign.pact = "Shared";
      game.pride.recruited = chapter >= 4;
      game.pride.cub = chapter >= 7;
      game.campaign.nara_joined = chapter >= 8;
      game.campaign.sisters_joined = chapter >= 15;
      game.player.hunger = 65;
      game.pride.stores = 10;
      game.wild.next_event = 600;
      game.wild.raid_checked = true;
      await load(game, zh);
      const state = await inspect();
      assert.equal(state.page, 1);
      assert.equal(state.chapter, chapter);
      assert.equal(Boolean(state.zh), zh);
      assert.equal(state.localized_chapters.length, 24);
      for (const text of state.localized_chapters) {
        assert.equal(chinese(text.title), zh, text.title);
        assert.equal(chinese(text.hint), zh, text.hint);
      }
      await page.locator("canvas").screenshot({
        path: resolve(output, `chapter-${chapter + 1}-${zh ? "zh" : "en"}.png`),
      });
      results.push(`Chapter ${chapter + 1}: ${zh ? "Chinese" : "English"} HUD and task tables`);
    }
  }
  await page.goto("about:blank");
  const stories = await testStories(browser, url, output);
  results.push(...stories.checks);
  // Replay both conditional reunion pages in the threat branch.
  for (const zh of [false, true]) {
    const game = structuredClone(seed);
    game.chapter = 8;
    game.story.chapter = 8;
    game.campaign.screenplay = 2;
    game.campaign.scenes_seen = 65535 & ~(1 << 4);
    game.campaign.instinct = "Threat";
    game.pride.stores = 10;
    await load(game, zh);
    for (let line = 0; line < 2; line++) {
      const state = await inspect();
      assert.equal(state.page, 7);
      assert.deepEqual(state.story, [4, line]);
      assert.equal(chinese(state.story_text.words), zh);
      assert.ok(state.story_text.words.length > (zh ? 30 : 90));
      assert.ok(state.story_text.words.includes(
        zh ? (line === 0 ? "腹下空着" : "塞娜") : (line === 0 ? "no cub beneath her" : "Sena")));
      await page.locator("canvas").screenshot({
        path: resolve(output, `reunion-threat-${line}-${zh ? "zh" : "en"}.png`),
      });
      await tap("Enter");
    }
    results.push(`Threat reunion: two full pages in ${zh ? "Chinese" : "English"}`);
  }
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "report.json"),
    JSON.stringify({ status: "passed", checks: results }, null, 2) + "\n");
  console.log(`Passed ${results.length} localization checks.`);
} finally {
  await context.close();
  await browser.close();
  server.close();
}
