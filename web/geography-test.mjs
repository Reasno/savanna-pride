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
await page.addInitScript(() => {
  window.thornPad = [];
  window.thornAxes = [0, 0, 0, 0];
  Object.defineProperty(navigator, "getGamepads", {value: () => [{
    id: "Thorn route controller", index: 0, mapping: "standard", connected: true,
    axes: thornAxes, timestamp: performance.now(),
    buttons: Array.from({length: 17}, (_, i) => ({
      pressed: thornPad.includes(i), touched: false, value: Number(thornPad.includes(i)),
    })),
  }]});
});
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
  await tap(1);
  await page.waitForFunction(() => savannaState.page === 1);
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  await page.waitForFunction(() => document.querySelector("canvas").width === 640);
  return inspect();
}
async function tap(button) {
  for (const buttons of [[button], []]) {
    await page.evaluate(buttons => { window.thornPad = buttons; }, buttons);
    const frame = (await inspect()).frame;
    await page.waitForFunction(target => savannaState.frame >= target, frame + 4);
  }
}
const distance = (a, b) => Math.hypot(a.x-b.x, a.z-b.z);
async function walkBorder(target) {
  for (let i = 0; i < 100; i++) {
    const s = await inspect(), pos = s.game.player.pos;
    const d = distance(pos, target);
    if (d < 4.7) break;
    const p = s.camera.position, t = s.camera.target;
    const length = Math.hypot(t[0]-p[0], t[2]-p[2]);
    const fx = (t[0]-p[0])/length, fz = (t[2]-p[2])/length;
    const dx = (target.x-pos.x)/d, dz = (target.z-pos.z)/d;
    await page.evaluate(axes => { thornAxes = axes; }, [-fz*dx+fx*dz, -fx*dx-fz*dz, 0, 0]);
    await page.waitForFunction(frame => savannaState.frame >= frame, s.frame+8);
  }
  await page.evaluate(() => { thornAxes = [0, 0, 0, 0]; });
  return inspect();
}
try {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  function stage(chapter) {
    const game = structuredClone(seed);
    game.chapter = chapter; game.story.chapter = chapter;
    Object.assign(game.campaign, { screenplay: 2, geography: 3, scenes_seen: 65535,
      steps: 0, food_missions_done: 7, food_mission: null });
    Object.assign(game.wild, { next_event: 600, raid_checked: true, encounter: null, safe_for: [600,600,600] });
    game.player.hunger = 100; game.player.health = 100; game.pride.stores = 10;
    game.animals = []; game.discoveries = [false,false,false,false,false,false];
    return game;
  }
  for (const [index, pos, name] of [
    [0, {x:-68,z:44}, "Thorn"],
    [1, {x:60,z:70}, "Reed"],
    [2, {x:-36,z:68}, "Ash"],
  ]) {
    const game = stage(24);
    game.campaign.pact = "Undecided";
    game.player.pos = pos;
    game.wild.dens_seen = [false,false,false];
    game.wild.safe_for = [0,0,0];
    let s = await load(game);
    const base = 200 + index * 10;
    const guards = s.game.animals.filter(a => a.id >= base && a.id < base + 10 && a.health > 0);
    check(`${name}: all guards belong to the southern den`,
      guards.length === (index === 0 ? 2 : 3) && guards.every(a => Math.hypot(a.home.x-pos.x,a.home.z-pos.z) < 8),
      guards.map(a => a.home));
    check(`${name}: guarded den cannot be claimed`, !s.game.wild.secured[index]);
    await page.locator("canvas").screenshot({path:resolve(output, `southern-${name.toLowerCase()}.png`)});
    const cleared = structuredClone(s.game);
    cleared.animals = cleared.animals.filter(a => a.id < base || a.id >= base + 10);
    cleared.player.pos = pos;
    const territories = JSON.stringify(cleared.territories);
    await load(cleared);
    await tap(2);
    s = await inspect();
    check(`${name}: controller claims the southern den independently`,
      s.game.wild.secured[index] && JSON.stringify(s.game.territories) === territories,
      s.game.wild.secured);
    const restored = await load(s.game);
    check(`${name}: claim survives reload`, restored.game.wild.secured[index]);
  }
  const emptyStone = stage(9);
  emptyStone.player.pos = {x:-18,z:28};
  const emptySite = await load(emptyStone);
  check("removed camp-side stone leaves no body collider",
    Math.hypot(emptySite.game.player.pos.x+18,emptySite.game.player.pos.z-28)<0.2,
    emptySite.game.player.pos);
  check("chapter ten still points to the western boundary stone",
    Math.hypot(emptySite.objective.x+28,emptySite.objective.z-6)<0.2,
    emptySite.objective);
  await page.locator("canvas").screenshot({path:resolve(output,"camp-cleared-stone.png")});
  const ford = stage(14);
  ford.territories[1] = false;
  ford.player.pos = {x:-34,z:-43};
  ford.wild.dens_seen = [false,false,false];
  ford.wild.safe_for = [0,0,0];
  let crossing = await load(ford);
  check("ford story guards stay at the crossing",
    crossing.game.animals.filter(a => a.id >= 160 && a.id <= 162).length === 3
      && crossing.game.animals.filter(a => a.id >= 160 && a.id <= 162)
        .every(a => Math.hypot(a.home.x+34,a.home.z+43) < 8),
    crossing.game.animals.filter(a => a.id >= 160 && a.id <= 162).map(a => a.home));
  check("Reed guards do not occupy the ford",
    crossing.game.animals.filter(a => a.id >= 210 && a.id < 220)
      .every(a => a.home.z > 60));
  await page.waitForFunction(() => [160,161,162].every(id =>
    savannaInspection.game.animals.some(a => a.id === id && a.arrival == null)),
    null, {timeout:120000});
  crossing = await inspect();
  check("crossing objective stays at the painted stones",
    Math.hypot(crossing.objective.x+34,crossing.objective.z+43) < 8, crossing.objective);
  const clearedFord = structuredClone(crossing.game);
  clearedFord.animals.forEach(a => {
    if (a.id >= 160 && a.id <= 162) {a.health = 0; a.corpse = 0;}
  });
  await load(clearedFord);
  await tap(2);
  crossing = await inspect();
  check("cleared crossing advances while southern Reed guards remain",
    crossing.chapter === 15 && !crossing.game.wild.secured[1]
      && crossing.game.animals.filter(a => a.id >= 210 && a.id < 220 && a.health > 0).length === 3);
  const atlas = stage(24);
  atlas.wild.dens_seen = [false,false,false];
  atlas.wild.safe_for = [0,0,0];
  atlas.player.pos = {x:0,z:8};
  await load(atlas);
  await tap(8);
  await tap(1);
  await page.locator("canvas").screenshot({path:resolve(output, "southern-dens-atlas.png")});
  check("controller opens the map with southern den markers", (await inspect()).tab === 0);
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
      game.player.pos = pact === "Shared" ? {x:-57,z:-36} : {x:-64,z:-15};
      game.pride.companions[0].pos = game.player.pos;
      game.campaign.guide = game.player.pos;
      const s = await load(game, zh);
      const guard = s.game.animals.find(a => a.id === 120);
      check(`${pact}/${zh}: guard presence follows choice`, Boolean(guard) === (pact === "Separate"));
      if (guard) {
        check("Thorn guard is south of Splitrock at the Thorn den",
          guard.home.z > -15 && guard.home.x < -50, guard.home);
        check("objective follows the Thorn guard", s.objective.z > -20 && s.objective.x < -50, s.objective);
        check("localized brief names the Thorn hunting ground",
          s.chapter_context.includes(zh ? "荆棘" : "Thorn"), s.chapter_context);
        check("Thorn hunting ground is a distinct discovery", s.game.discoveries[2]);
      } else {
        check("shared border remains at Splitrock", Math.abs(s.objective.z + 36) < 8, s.objective);
      }
      await page.locator("canvas").screenshot({path:resolve(output, `geography-${pact}-${zh ? "zh" : "en"}.png`)});
    }
  }
  for (const pact of ["Shared", "Separate"]) {
    const game = stage(17);
    game.campaign.pact = pact;
    if (pact === "Separate") game.campaign.steps = 256;
    const target = pact === "Shared" ? {x: -60, z: -36} : {x: -64, z: -8};
    game.player.pos = pact === "Shared" ? {x:-50.5,z:-34} : {x:-64,z:-19};
    game.campaign.nara_joined = true;
    game.campaign.sisters_joined = true;
    const camp = {x:0,z:8};
    game.pride.pos = camp;
    for (const member of game.pride.companions) member.pos = camp;
    game.campaign.guide = camp;
    const start = await load(game);
    check(`${pact}: fixed marker points to the border with no escort`,
      distance(start.objective, target) < .1 &&
      !start.field_actors.some(a => ["Sena","Nara","Imani","Kora"].includes(a.role)) &&
      !/纳拉|Nara/.test(`${start.chapter_context} ${start.objective_hint}`), start.objective);
    let s = await walkBorder(target);
    check(`${pact}: protagonist reaches the claim ring alone`,
      distance(s.game.player.pos,target) < 5 &&
      distance(s.game.pride.companions[0].pos,target) > 40 && /^Y.*划界/.test(s.interaction),
      {pos:s.game.player.pos,interaction:s.interaction});
    await page.locator("canvas").screenshot({path:resolve(output,`solo-border-${pact.toLowerCase()}.png`)});
    await tap(2);
    s = await inspect();
    check(`${pact}: controller confirms its own border`, s.game.territories[2], s.interaction);
    check(`${pact}: Thorn outpost status follows the choice`,
      s.game.wild.secured[0] === (pact === "Separate") && !s.game.wild.secured[2], s.game.wild.secured);
    const restored = await load(s.game);
    check(`${pact}: border survives reload`, restored.game.territories[2]
      && restored.game.campaign.pact === pact, restored.chapter);
  }
  const old = stage(17); old.campaign.pact = "Separate"; delete old.campaign.geography;
  old.discoveries[2] = true; old.player.pos = {x:-24,z:6};
  const migrated = await load(old);
  check("old shallow discovery becomes Pearl, not Thorn", migrated.game.discoveries[1] && !migrated.game.discoveries[2]);
  check("old independent-route guard belongs to Thorn",
    migrated.game.animals.some(a => a.id === 120 && a.home.z > -20 && a.home.x < -50),
    migrated.objective);
  for (const zh of [true, false]) {
    const known = stage(13);
    known.discoveries[4] = true;
    known.player.pos = {x: -24, z: -62};
    known.campaign.instinct = "Restraint";
    const s = await load(known, zh);
    check(`known spring context survives reload (${zh})`,
      zh ? s.chapter_context.includes("位置已经知道")
        : /Splitrock.*known/.test(s.chapter_context), s.chapter_context);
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
