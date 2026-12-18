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
      for (const hunt of ["Elephant", "Giraffe"]) {
      const label = `${zh ? "zh" : "en"}-${instinct}-${hunt}`;
      let game = structuredClone(seed);
      game.chapter = 12; game.story.chapter = 12;
      Object.assign(game.campaign, { active: true, screenplay: 2, steps: 0, scenes_seen: 65535,
        instinct, hunt_target: hunt, nara_joined: true, sisters_joined: true, food_missions_done: 7, food_mission: null });
      Object.assign(game.player, { pos: { x: -37, z: -4 }, health: 100, hunger: 100 });
      game.pride.recruited = true; game.pride.stores = 20; game.pride.cub = instinct === "Restraint";
      game.animals = []; game.wild.next_event = 600; game.wild.raid_checked = true;
      await load(game, zh);
      let s = await inspect();
      const species = hunt === "Elephant" ? "Giraffe" : "Elephant";
      let body = s.game.animals.find(a => a.id === 163);
      check(`${label}: opposite species is a stationary evidence corpse`,
        body?.species === species && body.health === 0 && body.food === 0 && body.corpse > 0, body);
      check(`${label}: task points to the west slope`, s.objective.x === -37 && s.objective.z === -7, s.objective);
      await shot(`west-kill-field-${label}`);
      await tap(3);
      check(`${label}: inspection preserves threat chapter`, (await inspect()).chapter === 12);
      let prompt = (await inspect()).field_prompt;
      check(`${label}: scent prompt clears for the roar`, !prompt.startsWith("X"), prompt);
      s = await inspect();
      await load(s.game, zh);
      body = (await inspect()).game.animals.find(a => a.id === 163);
      check(`${label}: inspected corpse survives reload`, body?.species === species && body.health === 0 && body.food === 0, body);
      await tap(2);
      s = await inspect();
      check(`${label}: response opens threat illustration`, s.chapter === 13 && s.page === 7, s.story);
      check(`${label}: opening does not reveal the king`,
        !/赤岩之王|Ridge King/.test(s.story_text.words), s.story_text);
      await tap(1); s = await inspect();
      const corpseName = zh ? (species === "Elephant" ? "大象" : "长颈鹿") : species.toLowerCase();
      check(`${label}: second page identifies the matching corpse`, s.story_text.words.includes(corpseName), s.story_text);
      await shot(`west-kill-illustration-${label}`);
      for (let i = 0; i < 2; i++) await tap(1);
      s = await inspect();
      check(`${label}: conclusion records marking and water motive`,
        zh ? s.story_text.words.includes("留下") && s.story_text.words.includes("水")
          : s.story_text.words.includes("leave your scent") && /water/.test(s.story_text.words),
        s.story_text);
      await shot(`ridge-withdrawal-${label}`);
      await tap(1);
      s = await inspect();
      check(`${label}: tracks brief describes the scent and alternate hoofprints`,
        s.page === 1 && (zh ? s.chapter_context.includes("北路") && s.chapter_context.includes("蹄印")
          : instinct === "Threat"
            ? s.chapter_context.includes("northern trail") && s.chapter_context.includes("herd's tracks")
            : s.chapter_context.includes("northern trail") && s.chapter_context.includes("hoofprints")), s.chapter_context);
      game = structuredClone(s.game);
      game.player.pos = { x: -24, z: -60 };
      await load(game, zh);
      await tap(3); s = await inspect();
      check(`${label}: clue records Nara's inspection and keeps joined sisters`,
        s.game.campaign.flagged && s.game.campaign.sisters_joined
          && (zh ? s.chapter_context.includes("纳拉") && s.chapter_context.includes("蹄印")
            : s.chapter_context.includes("Nara") && s.chapter_context.includes("hoofprints")), s.chapter_context);
      check(`${label}: clue places the guide above the painted stones`,
        zh ? s.chapter_context.includes("彩绘岩") && s.chapter_context.includes("上方")
          : s.chapter_context.includes("painted stones") && /above/i.test(s.chapter_context),
        s.chapter_context);
      check(`${label}: track prompt clears for following Nara`,
        !s.field_prompt.startsWith("X"), s.field_prompt);
      await shot(`ridge-sisters-clue-${label}`);
      const clueBrief = s.chapter_context;
      await load(s.game, zh); s = await inspect();
      check(`${label}: reload retains clue and briefing`, s.chapter === 13 && s.game.campaign.flagged
        && s.game.campaign.sisters_joined
        && s.chapter_context === clueBrief);
      game = structuredClone(s.game);
      game.campaign.site = 1; game.campaign.guide = { x: -31, z: -72 };
      game.pride.companions[0].pos = { x: -31, z: -72 };
      game.player.pos = { x: -30, z: -71 };
      await load(game, zh); s = await inspect();
      check(`${label}: reaching lookout advances to the guarded crossing`, s.chapter === 14 && s.game.campaign.sisters_joined, s.chapter);
      check(`${label}: crossing motive identifies the Thorn guards`,
        zh ? s.chapter_context.includes("荆棘") && s.chapter_context.includes("三")
          : s.chapter_context.includes("Thorn") && /three/i.test(s.chapter_context), s.chapter_context);
      await shot(`ridge-reunion-motive-${label}`);
      if (hunt === "Elephant" || process.argv.includes("--west-threat")) continue;
      game = structuredClone(seed);
      game.chapter = game.story.chapter = 10;
      Object.assign(game.campaign, { screenplay: 2, outline: 1, geography: 3,
        scenes_seen: 131071, instinct, nara_joined: true, sisters_joined: false,
        food_missions_done: 7, food_mission: null, hunt_target: "Elephant" });
      game.pride.recruited = true; game.pride.stores = 20;
      game.player.pos = { x: 39, z: -8 }; game.player.hunger = 100;
      game.animals = []; game.wild.next_event = 600; game.wild.raid_checked = true;
      await load(game, zh);
      await page.waitForFunction(() => [154,155].every(id =>
        savannaInspection.game.animals.some(a => a.id === id && a.arrival == null)),
        null, { timeout: 120000 });
      game = structuredClone((await inspect()).game);
      const sisters = game.animals.filter(a => [154, 155].includes(a.id));
      check(`${label}: both sisters are waiting along the trail`, sisters.length === 2);
      const [imani, kora] = sisters;
      game.player.pos = { x: imani.pos.x, z: imani.pos.z + 4.5 };
      game.player.yaw = Math.PI;
      game.pride.pos = { x: imani.pos.x - 3, z: imani.pos.z };
      game.pride.companions[0].pos = { x: kora.pos.x + 3, z: kora.pos.z };
      await load(game, zh);
      await tap(3); s = await inspect();
      check(`${label}: interaction alone does not recruit the sisters`, s.chapter === 10 && !s.game.campaign.sisters_joined);
      await shot(`ridge-painted-stones-fight-${label}`);
      const hunts = s.game.stats.hunts;
      await page.evaluate(() => testPad = [2]);
      await page.waitForFunction(() => savannaInspection.game.campaign.mainline_hold > 0, null, { timeout: 15000 });
      await page.evaluate(() => testPad = []);
      s = await inspect();
      check(`${label}: recognition plays on the field before the illustration`,
        s.chapter === 10 && s.mainline_scene_caption &&
          !s.game.animals.some(a => [154, 155].includes(a.id)), s.mainline_scene_caption);
      await page.waitForFunction(() => savannaState.page === 7);
      s = await inspect();
      check(`${label}: recognition opens the reunion illustration`,
        s.chapter === 10 && s.story[0] === 7, s.story);
      for(let i=0;i<4;i++) await tap(1);
      s = await inspect();
      game = structuredClone(s.game);
      game.player.pos = {x:39,z:-8};
      await load(game, zh);
      await tap(3);
      await page.waitForFunction(() => savannaState.chapter === 11);
      s = await inspect();
      check(`${label}: the fight ends in reunion without a kill`,
        s.chapter === 11 && s.game.stats.hunts === hunts
          && !s.game.animals.some(a => [154, 155].includes(a.id)), s.chapter);
      await shot(`ridge-painted-stones-reunion-${label}`);
      await load(s.game, zh);
      check(`${label}: recruited save retains joining`, (await inspect()).game.campaign.sisters_joined);
      }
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
