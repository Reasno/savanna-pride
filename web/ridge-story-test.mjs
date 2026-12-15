import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/ridge-story");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = [];
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Ridge story controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.includes(i), touched: false, value: +testPad.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12, null, { timeout: 60000 });
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
function check(name, pass, detail) { assert.ok(pass, `${name}: ${JSON.stringify(detail)}`); checks.push(name); }
async function tap(button) {
  const start = (await inspect()).frame;
  await page.evaluate(button => testPad = [button], button);
  await page.waitForFunction(n => savannaState.frame >= n, start + 4);
  await page.evaluate(() => testPad = []);
  await page.waitForFunction(n => savannaState.frame >= n, start + 8);
}
async function load(game, zh) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: Math.PI, pitch: .62 } })), { game, zh });
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap(1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
async function shot(name) { await page.locator("canvas").screenshot({ path: resolve(output, `${name}.png`) }); }
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  for (const zh of [true, false]) {
    for (const instinct of ["Restraint", "Threat"]) {
      const label = `${zh ? "zh" : "en"}-${instinct}`;
      let game = structuredClone(seed);
      game.chapter = 12; game.story.chapter = 12;
      Object.assign(game.campaign, { active: true, screenplay: 2, steps: 0, scenes_seen: 65535,
        instinct, nara_joined: true, sisters_joined: false, food_missions_done: 7, food_mission: null });
      Object.assign(game.player, { pos: { x: -22, z: -60 }, health: 100, hunger: 100 });
      game.pride.recruited = true; game.pride.stores = 20; game.pride.cub = instinct === "Restraint";
      game.animals = []; game.wild.next_event = 600; game.wild.raid_checked = true;
      await load(game, zh); await tap(3);
      check(`${label}: inspection preserves threat chapter`, (await inspect()).chapter === 12);
      let prompt = (await inspect()).field_prompt;
      check(`${label}: scent prompt clears for the roar`, !prompt.startsWith("X"), prompt);
      await tap(2);
      let s = await inspect();
      check(`${label}: response opens threat illustration`, s.chapter === 13 && s.page === 7, s.story);
      for (let i = 0; i < 3; i++) await tap(1);
      s = await inspect();
      check(`${label}: conclusion gives withdrawal and water motive`,
        zh ? s.story_text.words.includes("退回") && s.story_text.words.includes("先找出")
          : s.story_text.words.includes("withdrew") && s.story_text.words.includes("First find"),
        s.story_text);
      await shot(`ridge-withdrawal-${label}`);
      await tap(1);
      s = await inspect();
      check(`${label}: tracks brief links blocked route and water`,
        s.page === 1 && (zh ? s.chapter_context.includes("北路") && s.chapter_context.includes("干涸")
          : s.chapter_context.includes("northern route") && s.chapter_context.includes("dry")), s.chapter_context);
      await tap(3); s = await inspect();
      check(`${label}: clue names sisters without recruiting`,
        s.game.campaign.flagged && !s.game.campaign.sisters_joined
          && (zh ? s.chapter_context.includes("伊玛妮") && s.chapter_context.includes("观察处")
            : s.chapter_context.includes("Imani") && s.chapter_context.includes("lookout")), s.chapter_context);
      check(`${label}: clue explains the sisters followed the same herd`,
        zh ? s.chapter_context.includes("同一群兽") : s.chapter_context.includes("same herd"),
        s.chapter_context);
      check(`${label}: track prompt clears for following Nara`,
        !s.field_prompt.startsWith("X"), s.field_prompt);
      await shot(`ridge-sisters-clue-${label}`);
      await load(s.game, zh); s = await inspect();
      check(`${label}: reload retains clue and new briefing`, s.chapter === 13 && s.game.campaign.flagged
        && (zh ? s.chapter_context.includes("伊玛妮") : s.chapter_context.includes("Imani")));
      game = structuredClone(s.game);
      game.campaign.site = 1; game.campaign.guide = { x: -31, z: -72 };
      game.pride.companions[0].pos = { x: -31, z: -72 };
      game.player.pos = { x: -30, z: -71 };
      await load(game, zh); s = await inspect();
      check(`${label}: reaching lookout starts sister reunion`, s.chapter === 14 && !s.game.campaign.sisters_joined, s.chapter);
      check(`${label}: reunion motive explains the encounter on the hoofprint trail`,
        zh ? s.chapter_context.includes("蹄印") && s.chapter_context.includes("侧翼")
          : s.chapter_context.includes("hoofprints") && s.chapter_context.includes("flanks"), s.chapter_context);
      await shot(`ridge-reunion-motive-${label}`);
      game = structuredClone(s.game);
      const sisters = game.animals.filter(a => [154, 155].includes(a.id));
      check(`${label}: both sisters are waiting along the trail`, sisters.length === 2);
      const [imani, kora] = sisters;
      game.player.pos = { x: imani.pos.x, z: imani.pos.z + 4.5 };
      game.player.yaw = Math.PI;
      game.pride.pos = { x: imani.pos.x - 3, z: imani.pos.z };
      game.pride.companions[0].pos = { x: kora.pos.x + 3, z: kora.pos.z };
      await load(game, zh);
      await tap(3); s = await inspect();
      check(`${label}: interaction alone does not recruit the sisters`, s.chapter === 14 && !s.game.campaign.sisters_joined);
      await shot(`ridge-painted-stones-fight-${label}`);
      const hunts = s.game.stats.hunts;
      await page.evaluate(() => testPad = [2]);
      await page.waitForFunction(() => savannaInspection.game.campaign.mainline_hold > 0, null, { timeout: 15000 });
      await page.evaluate(() => testPad = []);
      s = await inspect();
      check(`${label}: recognition plays on the field before the illustration`,
        s.chapter === 14 && s.mainline_scene_caption &&
          !s.game.animals.some(a => [154, 155].includes(a.id)), s.mainline_scene_caption);
      await page.waitForFunction(() => savannaState.chapter === 15);
      s = await inspect();
      check(`${label}: the fight ends in reunion without a kill`,
        s.chapter === 15 && s.game.stats.hunts === hunts
          && !s.game.animals.some(a => [154, 155].includes(a.id)), s.chapter);
      await shot(`ridge-painted-stones-reunion-${label}`);
      await load(s.game, zh);
      check(`${label}: recruited save retains joining`, (await inspect()).game.campaign.sisters_joined);
    }
  }
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "ridge-story-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ checks: checks.length, output }));
} catch (e) {
  await writeFile(resolve(output, "failure.json"), JSON.stringify({
    message: e.message, checks, errors, url: page.url(), state: await inspect().catch(() => null),
  }, null, 2));
  throw e;
} finally {
  await browser.close(); await new Promise(resolve => server.close(resolve));
}
