import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/south-slope");
await mkdir(output, { recursive: true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const context = await browser.newContext({ viewport: { width: 640, height: 480 } });
await context.addInitScript(() => {
  window.testPad = { buttons: [] };
  Object.defineProperty(navigator, "getGamepads", { value: () => [{
    id: "South slope controller", index: 0, mapping: "standard", connected: true,
    timestamp: performance.now(), axes: [0, 0, 0, 0],
    buttons: Array.from({ length: 17 }, (_, i) => ({
      pressed: testPad.buttons.includes(i), touched: false,
      value: +testPad.buttons.includes(i),
    })),
  }] });
});
const page = await context.newPage(), checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const frames = async (n = 3) => {
  const start = (await inspect()).frame;
  await page.waitForFunction(goal => savannaState.frame >= goal, start + n);
};
const tap = async b => {
  await page.evaluate(b => { testPad.buttons = [b]; }, b); await frames();
  await page.evaluate(() => { testPad.buttons = []; }); await frames();
};
const check = (name, pass, detail) => {
  assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true, detail });
};
const shot = name => page.locator("canvas").screenshot({ path: resolve(output, `${name}.png`) });
async function resume() {
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await tap(1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = (await inspect()).game;
  for (const instinct of ["Restraint", "Threat"]) {
    for (const zh of [true, false]) {
      const label = `${instinct}/${zh ? "zh" : "en"}`;
      const game = structuredClone(seed);
      game.chapter = 9; game.story.chapter = 9;
      Object.assign(game.campaign, { screenplay: 2, steps: 0,
        scenes_seen: 65535 & ~(1 << 5), instinct, nara_joined: true,
        food_missions_done: 7, food_mission: null });
      Object.assign(game.player, { pos: { x: -22, z: -48 }, health: 100, hunger: 100 });
      game.pride.recruited = true; game.pride.stores = 10;
      game.animals = [];
      Object.assign(game.wild, { next_event: 600, raid_checked: true,
        safe_for: [600, 600, 600], encounter: null });
      game.narrative = { learned: 0 };
      await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
      await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: 0, pitch: .38 } })), { game, zh });
      await resume();
      let s = await inspect();
      check(`${label}: marking is required first`, s.chapter === 9 && s.objective_hint.startsWith("Y"), s.objective_hint);
      check(`${label}: chapter guidance has no departure step`, !/退开|退离|withdraw|Step back/u.test(s.chapter_context));
      await tap(3);
      s = await inspect();
      check(`${label}: X cannot bypass marking`, s.chapter === 9 && !(s.game.campaign.steps & 1));
      await tap(2);
      s = await inspect();
      check(`${label}: Y alone leaves inspection pending`, s.chapter === 9 && s.page === 1
        && s.game.campaign.steps === 1 && s.objective_hint.startsWith("X"), s.game.campaign.steps);
      check(`${label}: marker stays at the stone`, s.objective.x === -26 && s.objective.z === -48, s.objective);
      if (instinct === "Restraint" && zh) await shot("south-slope-inspection");
      await tap(9); await resume();
      s = await inspect();
      check(`${label}: reload retains marking and X prompt`, s.chapter === 9
        && s.game.campaign.steps === 1 && s.objective_hint.startsWith("X"));
      const position = { x: s.x, z: s.z };
      await tap(3);
      s = await inspect();
      check(`${label}: X immediately opens the south slope story`, s.chapter === 10
        && s.page === 7 && s.story[0] === 5 && s.story[1] === 0, { chapter: s.chapter, page: s.page, story: s.story });
      check(`${label}: no departure or repositioning`, Math.hypot(s.x - position.x, s.z - position.z) < .1,
        { before: position, after: { x: s.x, z: s.z } });
      const frozen = s.game;
      for (let line = 0; line < 3; line++) await tap(1);
      s = await inspect();
      check(`${label}: resting is told in the frozen cutscene`, s.story[1] === 3
        && (zh ? s.story_text.words.includes("伏在阴影里") : s.story_text.words.includes("crouched in shade")));
      assert.deepEqual(s.game, frozen);
      if (instinct === "Restraint" && zh) await shot("south-slope-rest");
      await tap(1); await tap(9); await resume();
      s = await inspect();
      check(`${label}: story completion survives reload`, s.chapter === 10
        && s.page === 1 && (s.game.campaign.scenes_seen & (1 << 5)) !== 0);
    }
  }
  check("no browser errors", errors.length === 0, errors);
  await writeFile(resolve(output, "south-slope-checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ status: "passed", checks: checks.length, output }));
} catch (error) {
  await writeFile(resolve(output, "south-slope-failure.json"), JSON.stringify({
    error: error.message, checks, errors, state: await inspect().catch(() => null),
  }, null, 2));
  throw error;
} finally {
  await browser.close(); server.close();
}
