import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testNarrative(browser, url, output) {
  const checks = [];
  const context = await browser.newContext({ viewport: {width:640, height:480} });
  const page = await context.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  const ready = () => page.waitForFunction(() => globalThis.savannaState?.frame > 12
    && globalThis.savannaInspection, null, {timeout:60000});
  const inspect = () => page.evaluate(() => ({...savannaState,...savannaInspection}));
  async function frames(n=3) {
    const start = (await inspect()).frame;
    await page.waitForFunction(target => savannaState.frame >= target, start+n);
  }
  async function tap(key) {
    await page.keyboard.down(key); await frames();
    await page.keyboard.up(key); await frames();
  }
  function check(name, value) { assert.ok(value, name); checks.push(name); }
  async function load(game, zh=true) {
    await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2, game, settings:{zh}})), {game,zh});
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
    check("loaded campaign enters play", (await inspect()).page === 1);
  }
  try {
    await page.goto(`${url}/?scene=pride&playtest=1`);
    await ready();
    const seed = structuredClone((await inspect()).game);
    seed.chapter = 18; seed.story.chapter = 18;
    seed.campaign.scenes_seen = 255;
    seed.territories = [true,true,true];
    seed.pride.cub = true; seed.pride.cub_fed = 18;
    seed.pride.stores = 10;
    seed.player.hunger = 100; seed.player.health = 100 + seed.player.skills[2]*22;
    seed.player.pos = {x:0,z:8};
    seed.animals = [];
    seed.wild.encounter = null; seed.wild.raid_checked = true;
    seed.narrative = {learned:0,crisis_started:false,crisis_resolved:false};
    for (const zh of [true,false]) {
      await page.goto(`${url}/?scene=pride&playtest=1`);
      await ready();
      await load(seed,zh);
      let s = await inspect();
      check("grown rescued Tavi offers camp conversation", s.interaction.startsWith("X")
        && (s.interaction.includes("交谈") || s.interaction.includes("Talk")));
      check("field subtitle names the rescued cub", s.subtitle?.speaker === (zh ? "塔维" : "Tavi"));
      await page.locator("canvas").screenshot({path:resolve(output,`narrative-subtitle-${zh?"zh":"en"}.png`)});
      await tap("KeyI");
      s = await inspect();
      check("X opens a multi-line conversation", s.page === 9 && s.dialogue[0] === 8);
      const before = s;
      await frames(15);
      s = await inspect();
      check("reading freezes hunger, food and world time", s.time === before.time
        && s.game.player.hunger === before.game.player.hunger
        && s.game.pride.stores === before.game.pride.stores);
      await page.locator("canvas").screenshot({path:resolve(output,`narrative-dialogue-${zh?"zh":"en"}.png`)});
      await tap("Enter");
      check("confirm advances the speaker line", (await inspect()).dialogue[1] === 1);
      await tap("KeyJ");
      s = await inspect();
      check("closing returns to play with the same view", s.page === 1
        && Math.abs(s.camera.yaw - before.camera.yaw) < 0.001);
      await tap("KeyO"); await tap("KeyE"); await tap("KeyI");
      s = await inspect();
      check("journey X opens saved field memories", s.page === 3 && s.tab === 1 && s.memories_open);
      await page.locator("canvas").screenshot({path:resolve(output,`narrative-journal-${zh?"zh":"en"}.png`)});
      await tap("Enter");
      check("journal replays an unlocked conversation", (await inspect()).page === 9);
      await tap("KeyJ");
      check("conversation replay returns to the journal", (await inspect()).page === 3);
      await tap("KeyJ"); await tap("KeyP"); // Pause checkpoints the memories.
      await page.goto(`${url}/?playtest=1`);
      await ready(); await page.locator("canvas").click(); await tap("Enter");
      s = await inspect();
      check("Tavi's memory survives reload", (s.game.narrative.learned & (1<<8)) !== 0);
    }
    check("no browser runtime errors", errors.length === 0);
    return {mode:"narrative",checks};
  } finally { await context.close(); }
}
