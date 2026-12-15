import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = resolve(process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/geography");
await mkdir(output, { recursive: true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const checks = [], errors = [];
page.on("pageerror", error => errors.push(error.message));
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
const check = (name, value, detail) => {
  assert.ok(value, `${name}: ${JSON.stringify(detail)}`);
  checks.push({ name, pass: true });
};
async function load(game, zh = true) {
  await page.goto(`${url}/?scene=pride&playtest=1`);
  await ready();
  await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: {zh}, view: {yaw: 0, pitch: .4} })), {game,zh});
  await page.goto(`${url}/?playtest=1`);
  await ready();
  await page.locator("canvas").click();
  await page.keyboard.press("Enter");
  await page.waitForFunction(() => savannaState.page === 1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  return inspect();
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  function stage(chapter) {
    const game = structuredClone(seed);
    game.chapter = chapter; game.story.chapter = chapter;
    Object.assign(game.campaign, { screenplay: 2, geography: 1, scenes_seen: 65535,
      steps: 0, food_missions_done: 7, food_mission: null });
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null, safe_for: [600,600,600] });
    game.player.hunger = 100; game.player.health = 100; game.pride.stores = 10;
    game.animals = []; game.discoveries = [false,false,false,false,false,false];
    return game;
  }
  for (const pos of [{x:48,z:-12}, {x:42,z:20}]) {
    const game = stage(24); game.player.pos = pos;
    const s = await load(game);
    check("both ends discover the same Pearl Shallows landmark",
      s.game.discoveries[1] && !s.game.discoveries[2], s.game.discoveries);
  }
  for (const pact of ["Shared", "Separate"]) {
    for (const zh of [true, false]) {
      const game = stage(17);
      game.campaign.pact = pact;
      game.player.pos = pact === "Shared" ? {x:-57,z:-36} : {x:-18,z:-73};
      game.pride.companions[0].pos = game.player.pos;
      game.campaign.guide = game.player.pos;
      const s = await load(game, zh);
      const guard = s.game.animals.find(a => a.id === 120);
      check(`${pact}/${zh}: guard presence follows choice`, Boolean(guard) === (pact === "Separate"));
      if (guard) {
        check("Ash guard is north of Splitrock and away from camp",
          guard.home.z < -65 && guard.home.x > -35, guard.home);
        check("objective follows the Ash guard", s.objective.z < -65, s.objective);
        check("localized brief names the Ash hunting ground",
          s.chapter_context.includes(zh ? "灰烬" : "Ash"), s.chapter_context);
        check("Ash hunting ground is a distinct discovery", s.game.discoveries[2]);
      } else {
        check("shared border remains at Splitrock", Math.abs(s.objective.z + 36) < 8, s.objective);
      }
      await page.locator("canvas").screenshot({path:resolve(output, `geography-${pact}-${zh ? "zh" : "en"}.png`)});
    }
  }
  const old = stage(17); old.campaign.pact = "Separate"; delete old.campaign.geography;
  old.discoveries[2] = true; old.player.pos = {x:-24,z:6};
  const migrated = await load(old);
  check("old shallow discovery becomes Pearl, not Ash", migrated.game.discoveries[1] && !migrated.game.discoveries[2]);
  check("old independent-route save points north", migrated.objective.z < -65, migrated.objective);
  for (const zh of [true, false]) {
    const known = stage(13);
    known.discoveries[4] = true;
    known.player.pos = {x: -24, z: -62};
    known.campaign.instinct = "Restraint";
    const s = await load(known, zh);
    check(`known spring context survives reload (${zh})`,
      s.chapter_context.includes(zh ? "位置已经知道" : "Splitrock is known"), s.chapter_context);
    await page.locator("canvas").screenshot({path:resolve(output, `known-spring-${zh ? "zh" : "en"}.png`)});
  }
  const reserve = stage(16);
  reserve.campaign.food_mission = 2;
  reserve.campaign.food_missions_done = 3;
  reserve.pride.stores = 3;
  reserve.player.pos = {x:-37,z:-19};
  const resumed = await load(reserve);
  check("old pending reserve resumes spring survey with food intact",
    resumed.game.campaign.food_mission === null && resumed.game.pride.stores === 3
      && resumed.chapter === 16, resumed.chapter_context);
  await page.locator("canvas").screenshot({path:resolve(output, "spring-survey.png")});
  const home = stage(23);
  home.campaign.instinct = "Restraint";
  home.player.pos = {x:0,z:-26};
  await load(home);
  await page.locator("canvas").screenshot({path:resolve(output, "rain-clouds.png")});
  check("browser has no uncaught errors", errors.length === 0, errors);
  await writeFile(resolve(output, "geography-checks.json"), JSON.stringify({checks,errors}, null, 2));
  console.log(JSON.stringify({status:"passed",checks:checks.length,output}));
} finally {
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
