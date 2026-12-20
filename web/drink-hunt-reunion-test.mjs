import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/drink-hunt-reunion";
await mkdir(output, { recursive: true });
const server = await serve();
const browser = await chromium.launch({ headless: true, args: ["--enable-unsafe-swiftshader"] });
const page = await browser.newPage({ viewport: { width: 640, height: 480 } });
const checks = [], errors = [];
page.on("pageerror", e => errors.push(e.message));
const url = `http://127.0.0.1:${server.address().port}`;
const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
async function frames(n = 4) {
  const start = (await inspect()).frame;
  await page.waitForFunction(n => savannaState.frame >= n, start + n);
}
async function tap(action) {
  const key = await page.evaluate(action => gizletInput.keysFor(action)[0], action);
  assert.ok(key, action);
  await page.keyboard.down(key); await frames(2);
  await page.keyboard.up(key); await frames(2);
}
async function load(game, zh = true) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(({ game, zh }) => gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({ schema: 2, game, settings: { zh }, view: { yaw: 0, pitch: 0.4 } })), { game, zh });
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click();
  await page.keyboard.press("Enter"); await frames();
  await page.evaluate(() => {
    document.documentElement.classList.add("hosted");
    window.dispatchEvent(new Event("resize"));
  });
  assert.equal((await inspect()).page, 1);
}
function check(name, pass) { assert.ok(pass, name); checks.push(name); }
try {
  await page.goto(`${url}/?playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  function fixture(chapter) {
    const g = structuredClone(seed);
    g.chapter = g.story.chapter = chapter;
    Object.assign(g.campaign, { active: true, screenplay: 2, scenes_seen: 65535,
      intro_seen: 0xffffffff, food_mission: null, steps: 0, raid_done: true,
      nara_joined: chapter >= 9, sisters_joined: false });
    Object.assign(g.player, { health: 100, hunger: 100, stamina: 100, invulnerable: 600, roar: 0 });
    Object.assign(g.wild, { next_event: 600, raid_checked: true, encounter: null, safe_for: [600,600,600] });
    g.pride.recruited = true; g.pride.stores = 5;
    g.animals = []; g.notices = [];
    return g;
  }
  for (const zh of [true, false]) {
    const g = fixture(10);
    g.player.pos = { x: -27, z: -5 };
    await load(g, zh);
    let s = await inspect();
    const words = [s.chapter_context, s.briefing, s.objective_hint].join(" ");
    check(`water trip hides identity (${zh})`, !/Imani|Kora|sisters|recogniz|伊玛妮|科拉|姐妹|相认/i.test(words));
    await writeFile(resolve(output, `trip-state-${zh}.json`), JSON.stringify(s, null, 2));
    check(`water trip gives drinking goal (${zh}): ${s.chapter}/${s.objective_hint}`, /饮水|water/.test(s.objective_hint));
    await page.locator("canvas").screenshot({ path: resolve(output, `water-trip-${zh}.png`) });
    const near = structuredClone(s.game);
    near.player.pos = { x: 39, z: -8 };
    for (const [i, a] of near.animals.filter(a => [154,155].includes(a.id)).entries()) {
      a.pos = { x: 39 + (i ? 3 : -3), z: -4 }; a.arrival = null; a.alert = 5;
    }
    await load(near, zh); s = await inspect();
    check(`arrival still precedes recognition (${zh})`, !s.game.campaign.sisters_joined);
    check(`arrival offers response (${zh})`, s.objective_hint.includes("Y"));
    await tap("y");
    s = await inspect();
    check(`response recognizes sisters (${zh})`, s.game.campaign.sisters_joined);
    const narration = await page.waitForFunction(word => {
      const caption = savannaInspection.mainline_scene_caption;
      return caption?.[1]?.includes(word) ? caption : null;
    }, zh ? "伊玛妮" : "Imani");
    check(`recognition uses unlabelled narration (${zh})`, (await narration.jsonValue())[0] === null);
    await page.locator("canvas").screenshot({ path: resolve(output, `sisters-recognized-${zh}.png`) });
    check(`recognition preserves five members (${zh})`, (await inspect()).game.pride.home_duties.slice(1,3).every(d => d === "Hunt"));
  }
  for (const chapter of [14,15]) {
    const g = fixture(chapter);
    g.campaign.nara_joined = g.campaign.sisters_joined = true;
    g.pride.command = "Idle"; g.pride.home_duties = ["Guard","Forage","Idle"];
    const site = chapter === 14 ? {x:-34,z:-43} : {x:-50.5,z:-34};
    g.player.pos = site;
    g.pride.pos = {x:site.x-3,z:site.z-2};
    g.pride.health = 120;
    for (const [i,c] of g.pride.companions.entries()) {
      c.pos = {x:site.x+i*2-2,z:site.z-3}; c.health = 120;
    }
    const enemy = structuredClone(seed.animals.find(a => a.species === "Hyena"));
    Object.assign(enemy, {id:chapter === 14 ? 160 : 140,
      species:chapter === 14 ? "Nomad" : "Hyena", pos:{x:site.x,z:site.z-1},
      home:site, health:10000,max_health:10000,alert:600, arrival:null,departure:null});
    g.animals = [enemy];
    await load(g);
    const before = (await inspect()).game;
    await frames(150);
    let s = await inspect();
    check(`battle ${chapter+1}: Sena attacks`, s.game.pride.health < before.pride.health);
    check(`battle ${chapter+1}: all companions attack`,
      s.game.pride.companions.every(c => c.cooldown > 0));
    check(`battle ${chapter+1}: enemy takes allied damage`, s.game.animals.find(a => a.id === enemy.id).health < before.animals.find(a => a.id === enemy.id).health);
    check(`battle ${chapter+1}: assignments preserved`, JSON.stringify(s.game.pride.home_duties) === JSON.stringify(g.pride.home_duties));
    await page.locator("canvas").screenshot({path:resolve(output,`party-battle-${chapter+1}.png`)});
    await load(s.game); await frames(60); s = await inspect();
    check(`battle ${chapter+1}: saved fight continues`, s.game.pride.companions.every(c => c.cooldown > 0));
  }
  for (const chapter of [6,9]) {
    const g = fixture(chapter);
    g.player.pos = { x: -8, z: -27 };
    const scout = structuredClone(seed.animals.find(a => a.species === "Hyena"));
    assert.ok(scout);
    Object.assign(scout, { id: 152, pos: {x:0,z:-27}, home: {x:0,z:-27},
      departure: {x:0,z:-27}, arrival: null });
    g.animals = [scout];
    await load(g);
    const before = (await inspect()).game.animals.find(a => a.id === 152).pos;
    await frames(120);
    const s = await inspect(), a = s.game.animals.find(a => a.id === 152);
    check(`saved scout walks after chapter ${chapter + 1}`, a && Math.hypot(a.pos.x-before.x,a.pos.z-before.z) > 2);
    await page.locator("canvas").screenshot({ path: resolve(output, `scout-leaving-${chapter}.png`) });
  }
  for (const steps of [9,11,13]) {
    const g = fixture(4); g.campaign.steps = steps; g.player.pos = {x:0,z:8};
    await load(g);
    const s = await inspect();
    check(`collected old hunt ${steps} advances without another zebra`, s.chapter === 5 && !s.game.animals.some(a => a.id === 103));
  }
  const carcass = fixture(4);
  carcass.player.pos = {x:0,z:8};
  const zebra = structuredClone(seed.animals.find(a => a.species === "Zebra"));
  assert.ok(zebra);
  Object.assign(zebra, { id:103, pos:{x:0,z:9.5}, home:{x:0,z:9.5},
    health:0, food:2, corpse:1, arrival:null, departure:null });
  carcass.animals = [zebra]; carcass.pride.stores = 0;
  await load(carcass); await tap("x");
  let s = await inspect();
  check("collecting early catch finishes hunt without stalking or roar", s.chapter === 5 && s.game.pride.stores === 2);
  await page.locator("canvas").screenshot({ path: resolve(output, "early-catch-complete.png") });
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "checks.json"), JSON.stringify({ checks, errors }, null, 2));
  console.log(JSON.stringify({ count: checks.length, checks, output }));
} finally { await browser.close(); server.close(); }
