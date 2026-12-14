import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/nara-timing";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = [];
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "Nara sequence controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.includes(i), touched: false, value: +testPad.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const url = `http://127.0.0.1:${server.address().port}`;
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
async function press(buttons) {
  const start = (await inspect()).frame;
  await page.evaluate(buttons => testPad = buttons, buttons);
  await page.waitForFunction(n => savannaState.frame >= n, start + 4);
  await page.evaluate(() => testPad = []);
  await page.waitForFunction(n => savannaState.frame >= n, start + 8);
}
async function load(game, zh) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: 0, pitch: 0.4 } })), { game, zh });
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await press([1]);
  for (let i = 0; i < 4 && (await inspect()).page === 7; i++) {
    await press([1]);
  }
  assert.equal((await inspect()).page, 1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640
    && document.querySelector("canvas").height === 480);
}
function check(name, pass) { assert.ok(pass, name); checks.push(name); }
try {
  await page.goto(`${url}/?playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  for (const instinct of ["Restraint", "Threat"]) {
    for (const zh of [true, false]) {
      let game = structuredClone(seed);
      game.chapter = 7; game.story.chapter = 7;
      Object.assign(game.campaign, { active: true, screenplay: 2, scenes_seen: 65535,
        instinct, nara_joined: false, steps: 0, guide: { x: -34, z: -43 },
        food_mission: null, food_missions_done: 7 });
      game.player.pos = { x: -34, z: -43 }; game.player.hunger = 100;
      game.pride.recruited = true; game.pride.cub = instinct === "Restraint";
      game.pride.stores = 10; game.pride.pos = { x: -36, z: -41 };
      game.pride.companions[0].pos = { x: -34, z: -43 };
      game.animals = []; game.wild.next_event = 600; game.wild.raid_checked = true;
      await load(game, zh);
      await press([3]);
      let s = await inspect();
      check(`${instinct}/${zh}: safety advances to reassurance without membership`,
        s.game.chapter === 8 && !s.game.campaign.nara_joined);
      game = structuredClone(s.game);
      game.player.pos = { x: -34, z: -36 };
      await load(game, zh);
      s = await inspect();
      check(`${instinct}/${zh}: Nara staged before recruitment`,
        s.field_actors.some(a => a.role === "Nara") && !s.game.campaign.nara_joined);
      check(`${instinct}/${zh}: correct cub branch at reassurance`,
        s.field_actors.filter(a => a.role === "Cub").length === +(instinct === "Restraint"));
      check(`${instinct}/${zh}: goal asks her to stay`,
        zh ? s.chapter_context.includes("安全") || s.chapter_context.includes("追兵")
          : s.chapter_context.includes("safety") || s.chapter_context.includes("pursuers"));
      await press([3]);
      check(`${instinct}/${zh}: X cannot recruit before reassurance`,
        !(await inspect()).game.campaign.nara_joined);
      await press([6]);
      await press([2]);
      s = await inspect();
      check(`${instinct}/${zh}: crouch and roar do not recruit`, !s.game.campaign.nara_joined && (s.game.campaign.steps & 6) === 6);
      await page.locator("canvas").screenshot({ path: resolve(output, `nara-before-${instinct}-${zh}.png`) });
      await load(s.game, zh);
      check(`${instinct}/${zh}: mid-reassurance reload stays unjoined`, !(await inspect()).game.campaign.nara_joined);
      await press([3]);
      s = await inspect();
      check(`${instinct}/${zh}: final interaction joins and advances`,
        s.game.campaign.nara_joined && s.game.chapter === 9 && s.game.pride.home_duties[0] === "Forage");
      await page.locator("canvas").screenshot({ path: resolve(output, `nara-joined-${instinct}-${zh}.png`) });
      await load(s.game, zh);
      check(`${instinct}/${zh}: joined save retains duty`, (await inspect()).game.campaign.nara_joined);
    }
  }
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "nara-timing-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ count: checks.length, output }));
} finally {
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
