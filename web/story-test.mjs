import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testStories(browser, url, output) {
  const chapters = [0,2,3,6,7,9,12,10,15,17,18,21,23,11,19];
  const savedScenes = [0,1,2,3,4,5,6,7,8,10,11,12,14,15,16];
  const context = await browser.newContext({ viewport: { width:640, height:480 } });
  await context.addInitScript(() => {
    window.artViewButtons = [];
    Object.defineProperty(navigator, "getGamepads", { value: () => artViewButtons.length ? [{
      id: "Story artwork controller", index: 0, mapping: "standard", connected: true,
      timestamp: performance.now(), axes: [0, 0, 0, 0],
      buttons: Array.from({ length: 17 }, (_, i) => ({
        pressed: artViewButtons.includes(i), touched: false, value: +artViewButtons.includes(i),
      })),
    }] : [] });
  });
  const page = await context.newPage();
  const errors = [], checks = [];
  page.on("pageerror", e => errors.push(e.message));
  const inspect = () => page.evaluate(() => ({...savannaState,...savannaInspection}));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  async function tap(key) {
    const start = (await inspect()).frame;
    await page.keyboard.down(key);
    await page.waitForFunction(n => savannaState.frame >= n, start + 3);
    await page.keyboard.up(key);
    await page.waitForFunction(n => savannaState.frame >= n, start + 6);
  }
  try {
    await page.goto(`${url}/?playtest=1`);
    await ready();
    const seed = (await inspect()).game;
    for (const zh of [true,false]) {
      for (const [scene, chapter] of chapters.entries()) {
        const savedScene = savedScenes[scene];
        await page.goto(`${url}/?scene=story-${scene}&playtest=1`);
        await ready();
        const game = structuredClone(seed);
        // All other scenes are read; this scene is eligible for replay.
        game.chapter = chapter + Number(![11,17,21].includes(chapter));
        if (chapter === 10) {
          game.chapter = 10;
          game.campaign.sisters_joined = true;
          game.campaign.mainline_hold = 0;
        }
        if (chapter === 19) {
          game.chapter = 19;
          game.campaign.steps = 32;
          game.campaign.spring_standoff_clock = 1.2;
        }
        game.story.chapter = game.chapter;
        game.campaign.screenplay = 2;
        game.campaign.scenes_seen = 131071 & ~(1 << savedScene);
        game.campaign.hunt_target = chapter === 21 && !zh ? "Giraffe" : "Elephant";
        game.campaign.instinct = "Restraint";
        game.campaign.pact = "Shared";
        game.player.hunger = 65;
        game.pride.stores = 10;
        await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
          JSON.stringify({schema:2,game,settings:{zh}})), {game,zh});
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
        const initial = await inspect();
        assert.equal(initial.page, 7);
        assert.deepEqual(initial.story, [scene,0]);
        if (scene === 0) {
          await page.evaluate(() => { artViewButtons = [6, 1]; });
          await page.waitForFunction(n => savannaState.frame > n + 8, initial.frame);
          const viewing = await inspect();
          assert.deepEqual(viewing.story, initial.story, "artwork view does not advance a page");
          assert.deepEqual(viewing.game, initial.game, "artwork view freezes game state");
          await page.locator("canvas").screenshot({
            path: resolve(output, `artwork-only-${zh ? "zh" : "en"}.png`),
          });
          await page.evaluate(() => { artViewButtons = []; });
          await page.waitForFunction(n => savannaState.frame > n + 8, viewing.frame);
          assert.deepEqual((await inspect()).story, initial.story, "release returns to the same page");
          checks.push(`artwork view: hold, freeze and release (${zh ? "zh" : "en"})`);
        }
        for (let line = 0; line < 4; line++) {
          const current = await inspect();
          assert.deepEqual(current.story, [scene,line]);
          assert.deepEqual(current.game, initial.game);
          assert.ok(current.story_text.title.length > 0 && current.story_text.words.length > 0);
          assert.equal(current.story_text.next,
            chapter === 19 ? (zh ? "返回营地" : "Return to camp") : current.objective_hint,
            "live story continues with the actual current action");
          assert.equal(/[\u3400-\u9fff]/u.test(current.story_text.title), zh);
          assert.equal(/[\u3400-\u9fff]/u.test(current.story_text.words), zh);
          if (chapter === 21 && line === 0) {
            assert.doesNotMatch(current.story_text.words, /荆棘|Thorn/);
          }
          if (chapter === 21 && line === 2) {
            assert.match(current.story_text.words, zh
              ? /西坡那头长颈鹿，是他越界/
              : /crossed your boundary and killed that elephant on the west slope/);
            await page.locator("canvas").screenshot({
              path: resolve(output, `screenplay-${scene}-${zh ? "zh" : "en"}-west-slope.png`),
            });
          }
          if (line === 0 || line === 3) {
            await page.locator("canvas").screenshot({
              path: resolve(output, `screenplay-${scene}-${zh ? "zh" : "en"}${line ? "-conclusion" : ""}.png`),
            });
          }
          await tap("Enter");
        }
        const finished = await inspect();
        assert.equal(finished.page,1);
        assert.equal(finished.game.chapter,game.chapter);
        assert.ok(finished.game.campaign.scenes_seen & (1 << savedScene));
        checks.push(`scene ${scene + 1}: four pages, freeze and save (${zh ? "zh" : "en"})`);
      }
    }
    for (const unread of [0,65535]) {
      await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
      const game = structuredClone(seed);
      game.chapter = 6;
      game.story.chapter = 6;
      game.campaign.screenplay = 2;
      game.campaign.steps = 1;
      game.campaign.scenes_seen = unread;
      game.campaign.instinct = "Undecided";
      game.pride.recruited = true;
      game.pride.cub = true;
      game.pride.stores = 10;
      game.player.hunger = 80;
      await page.evaluate(game => gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({schema:2,game,settings:{zh:true}})), game);
      await page.goto(`${url}/?playtest=1`); await ready();
      await page.locator("canvas").click(); await tap("Enter");
      const entered = await inspect();
      assert.equal(entered.game.chapter, 6, JSON.stringify({
        page:entered.page,chapter:entered.game.chapter,campaign:entered.game.campaign,
      }));
      {
        for (let line = 0; line < 4; line++) {
          assert.deepEqual((await inspect()).story,[3,line]);
          await tap("Enter");
        }
      }
      const current = await inspect();
      assert.equal(current.page,1);
      assert.equal(current.game.chapter,7);
      assert.equal(current.game.campaign.scenes_seen & ~15,0);
      for (let i=0;i<6;i++) {
        await tap("Enter");
        assert.equal((await inspect()).page,1);
      }
      await tap("KeyP"); await tap("KeyP");
      assert.equal((await inspect()).page,1);
      await page.locator("canvas").screenshot({
        path:resolve(output,`cub-story-${unread === 0 ? "unread" : "repaired"}.png`),
      });
      checks.push(unread === 0
        ? "unread cub node plays only its own four pages and returns to gameplay"
        : "premature future read flags are cleared on load without replaying future art");
    }
    assert.deepEqual(errors,[]);
    return {mode:"15 screenplay scenes",checks};
  } finally { await context.close(); }
}
