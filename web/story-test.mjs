import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testStories(browser, url, output) {
  const chapters = [0, 2, 6, 9, 12, 14, 21, 24];
  const bits = [1, 16, 2, 32, 64, 4, 128, 8];
  const results = [];
  const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => { if (m.type() === "error") errors.push(m.text()); });
  const ready = () => page.waitForFunction(() =>
    globalThis.savannaState?.frame > 12 && globalThis.savannaInspection, null, { timeout: 60000 });
  const inspect = () => page.evaluate(() => savannaInspection);
  async function frames(n = 3) {
    const start = await page.evaluate(() => savannaState.frame);
    await page.waitForFunction(target => savannaState.frame >= target, start + n);
  }
  async function tap(key) {
    await page.keyboard.down(key);
    await frames();
    await page.keyboard.up(key);
    await frames();
  }
  try {
    await page.goto(`${url}/?playtest=1`);
    await ready();
    await page.locator("canvas").click();
    await tap("Enter");
    const seed = await inspect();
    assert.equal(seed.story[0], 0);
    for (const zh of [true, false]) {
      for (const [scene, chapter] of chapters.entries()) {
        // Preview pages do not checkpoint on navigation, so they can stage a save.
        await page.goto(`${url}/?scene=story-${scene}&playtest=1`);
        await ready();
        await page.evaluate(({ seed, scene, chapter, bit, zh }) => {
          const game = structuredClone(seed.game);
          game.chapter = chapter;
          game.story.chapter = chapter;
          game.campaign.scenes_seen = 255 & ~bit;
          game.territories = [true, true, true];
          game.player.hunger = 65;
          game.pride.stores = 10;
          gizletInput.storage.setItem("savanna.journey",
            JSON.stringify({ schema: 2, game, settings: { zh } }));
        }, { seed, scene, chapter, bit: bits[scene], zh });
        await page.goto(`${url}/?playtest=1`);
        await ready();
        await page.locator("canvas").click();
        await tap("Enter");
        await page.waitForFunction(() => savannaState.page === 7, null, { timeout: 10000 })
          .catch(async error => {
            console.error({ scene, zh, state: await page.evaluate(() => savannaState),
              story: (await inspect()).story,
              campaign: (await inspect()).game.campaign });
            throw error;
          });
        const initial = await inspect();
        assert.deepEqual(initial.story, [scene, 0]);
        for (let line = 0; line < 4; line++) {
          const current = await inspect();
          assert.deepEqual(current.story, [scene, line]);
          assert.deepEqual(current.game, initial.game, "reading must pause simulation");
          // Match the hosted player's full-screen presentation.
          await page.evaluate(() => {
            document.documentElement.classList.add("hosted");
            window.dispatchEvent(new Event("resize"));
          });
          await page.waitForFunction(() => document.querySelector("canvas").height === 480);
          await page.locator("canvas").screenshot({
            path: resolve(output, `story-${scene}-${line}-${zh ? "zh" : "en"}.png`),
          });
          await tap("Enter");
        }
        const finished = await inspect();
        assert.equal(await page.evaluate(() => savannaState.page), 1);
        assert.equal(finished.game.chapter, chapter);
        assert.ok(finished.game.campaign.scenes_seen & bits[scene]);
        results.push({ scene, language: zh ? "zh" : "en", pages: 4, status: "passed" });
      }
    }
    assert.deepEqual(errors, []);
    return { mode: "illustrated story", checks: results };
  } finally {
    await context.close();
  }
}
