import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = process.env.SAVANNA_TEST_OUTPUT;
assert.ok(output);
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const url = `http://127.0.0.1:${server.address().port}`;
const errors = [], checks = [];
page.on("pageerror", e => errors.push(e.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
try {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
  const seed = await page.evaluate(() => savannaInspection.game);
  for (const [scene, chapter, name] of [[1, 2, "sena-drinking"], [5, 9, "west-boundary"],
    [10, 17, "thorn-boundary"], [11, 18, "spring-ambush"], [14, 23, "camp-summit"]]) {
    for (const zh of [true, false]) {
      const game = structuredClone(seed);
      game.chapter = chapter;
      game.story.chapter = chapter;
      game.campaign.pact = "Shared";
      game.campaign.instinct = "Restraint";
      game.campaign.nara_joined = true;
      game.campaign.sisters_joined = chapter === 17;
      game.pride.stores = 20;
      await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({ schema: 2, game, settings: { zh } })), {game,zh});
      await page.goto(`${url}/?scene=story-${scene}&playtest=1${zh ? "&zh=1" : ""}`);
      await ready();
      await page.evaluate(() => {
        document.documentElement.classList.add("hosted");
        window.dispatchEvent(new Event("resize"));
      });
      await page.waitForFunction(() => document.querySelector("canvas").width === 640);
      const state = await page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
      assert.equal(state.page, 7);
      assert.equal(state.chapter, chapter);
      assert.equal(state.story[0], scene);
      assert.equal(Boolean(state.zh), zh);
      await page.locator("canvas").screenshot({ path: resolve(output, `${name}-${zh ? "zh" : "en"}.png`) });
      checks.push({ chapter: chapter + 1, scene, zh, title: state.story_text.title, pass: true });
    }
  }
  assert.deepEqual(errors, []);
  console.log(JSON.stringify({ checks: checks.length, errors, output }));
} finally {
  await writeFile(resolve(output, "boundary-art-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
