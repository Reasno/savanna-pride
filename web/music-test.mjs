import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";

export async function testMusic(browser, url) {
  const context = await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(() => {
    const proto = (window.AudioContext || window.webkitAudioContext)?.prototype;
    if (!proto) return;
    const create = proto.createScriptProcessor;
    proto.createScriptProcessor = function(...args) {
      const node = create.apply(this,args);
      let owner = Object.getPrototypeOf(node), descriptor;
      while (owner && !(descriptor = Object.getOwnPropertyDescriptor(owner,"onaudioprocess"))) {
        owner = Object.getPrototypeOf(owner);
      }
      Object.defineProperty(node,"onaudioprocess",{
        configurable:true,
        set(callback) {
          descriptor.set.call(node,event => {
            callback.call(node,event);
            const samples = event.outputBuffer.getChannelData(0);
            let energy = 0;
            for (const sample of samples) energy += sample * sample;
            const rms = Math.sqrt(energy / samples.length);
            globalThis.musicPCM = {rms};
            globalThis.musicPCMFrames = (globalThis.musicPCMFrames || 0) + 1;
            globalThis.musicPCMPeak = Math.max(globalThis.musicPCMPeak || 0, rms);
          });
        },
      });
      return node;
    };
  });
  const page = await context.newPage();
  const errors = [], checks = [];
  page.on("pageerror", error => errors.push(error.message));
  const inspect = () => page.evaluate(() => ({...savannaState,...savannaInspection}));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection?.music?.ready
    && globalThis.savannaState?.frame > 12, null, {timeout:60000});
  async function frames(n=4) {
    const before = (await inspect()).frame;
    await page.waitForFunction(target => savannaState.frame >= target, before+n);
  }
  async function tap(key) {
    await page.keyboard.down(key); await frames();
    await page.keyboard.up(key); await frames();
  }
  function check(name, value) { assert.ok(value, name); checks.push(name); }
  async function settled(scene) {
    await page.waitForFunction(scene => {
      const music = savannaInspection.music;
      const track = music.tracks.find(t => t.scene === scene);
      return music.scene === scene && track?.playing && track.volume > 0.28
        && music.tracks.filter(t => t.playing).length === 1;
    }, scene, {timeout:20000}).catch(async error => {
      console.error(JSON.stringify({expected:scene,state:await inspect()}));
      throw error;
    });
  }
  async function load(game, music=true, expectedPage=1, audio={}) {
    // Capture pages do not checkpoint on departure, so they can stage a save.
    await page.goto(`${url}/?scene=pride&playtest=1`);
    await ready();
    await page.evaluate(({game,settings}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings})), {game,settings:{music,sound:false,...audio}});
    await page.goto(`${url}/?playtest=1`);
    await ready(); await page.locator("canvas").click();
    if (music) {
      await settled("Menu");
      check("main menu plays its cue even with a saved chapter", (await inspect()).music.scene === "Menu");
    }
    await tap("Enter");
    const restored = await inspect();
    check("saved scene enters the expected page", restored.page === expectedPage);
    check(`saved music fixture is restored (${JSON.stringify({
      expected:{chapter:game.chapter,stores:game.pride.stores,pos:game.player.pos},
      actual:{chapter:restored.chapter,stores:restored.game.pride.stores,pos:{x:restored.x,z:restored.z}},
    })})`, restored.chapter === game.chapter
      && restored.game.pride.stores === game.pride.stores
      && Math.hypot(restored.x-game.player.pos.x, restored.z-game.player.pos.z) < 0.5);
  }
  try {
    await page.goto(`${url}/?scene=pride&playtest=1`);
    await ready(); await page.locator("canvas").click();
    check("all four Ogg streams load without a story track", (await inspect()).music.tracks.length === 4
      && !(await inspect()).music.tracks.some(t => t.scene === "Story"));
    const seed = structuredClone((await inspect()).game);
    seed.chapter = 0; seed.story.chapter = 0; seed.campaign.scenes_seen = 32767;
    seed.campaign.steps = 0; seed.campaign.meals = 0;
    seed.player.health = 100; seed.player.hunger = 100;
    seed.player.pos = {x:0,z:8}; seed.animals = [];
    seed.wild.encounter = null; seed.wild.raid_checked = true;
    seed.pride.cub = true; seed.pride.cub_fed = 18; seed.pride.stores = 0;
    seed.narrative = {learned:0,crisis_started:false,crisis_resolved:false};
    await load(seed);
    await settled("Wild");
    check("camp gameplay plays the exploration cue", (await inspect()).music.scene === "Wild");
    await page.waitForFunction(() => (globalThis.musicPCMFrames || 0) >= 12
      && (globalThis.musicPCMPeak || 0) > 0.002, null, {timeout:10000});
    check("music produces nonzero PCM at the Web Audio output",
      await page.evaluate(() => musicPCMFrames >= 12 && musicPCMPeak > 0.002));
    await tap("KeyP");
    await page.waitForFunction(() => savannaInspection.music.tracks.find(t => t.playing)?.volume < 0.16);
    check("pause lowers music and preserves its scene", (await inspect()).music.scene === "Wild");
    await tap("KeyP"); await settled("Wild");
    await tap("KeyI");
    check("camp conversation opens", (await inspect()).page === 9);
    await frames(80);
    await settled("Wild");
    check("ordinary dialogue keeps music audible", (await inspect()).music.scene === "Wild"
      && (await inspect()).music.tracks.find(t => t.scene === "Wild").volume > 0.28);
    await tap("KeyJ"); await settled("Wild");
    seed.player.pos = {x:-28,z:8};
    await load(seed); await settled("Wild");
    check("leaving camp plays the exploration cue", (await inspect()).music.scene === "Wild");
    await page.evaluate(() => {
      globalThis.musicOriginalActive = gizletInput.active;
      gizletInput.active = () => false;
    });
    await page.waitForFunction(() => savannaInspection.music.tracks.every(t => !t.playing && t.volume === 0));
    check("loss of focus stops every music stream", (await inspect()).music.tracks.every(t => !t.playing));
    await page.evaluate(() => { gizletInput.active = musicOriginalActive; });
    const story = structuredClone(seed);
    story.chapter = 2; story.story.chapter = 2; story.campaign.screenplay = 2;
    await load(story); await settled("Wild");
    await tap("KeyO"); await tap("KeyI"); await tap("Enter");
    check("journal opens an ordinary story", (await inspect()).page === 7);
    await frames(80); await settled("Wild");
    check("ordinary story keeps the exploration cue audible",
      (await inspect()).music.tracks.find(t => t.scene === "Wild").volume > 0.28);
    await tap("KeyJ"); await tap("KeyO"); await settled("Wild");
    const hungry = structuredClone(seed);
    hungry.player.hunger = 1.5;
    await load(hungry); await settled("Wild");
    await page.waitForFunction(() => savannaState.page === 8, null, {timeout:20000});
    for (let i = 0; i < 6; i++) {
      const during = await inspect();
      check(`retreat keeps music playing at sample ${i + 1}`, during.page === 8
        && during.music.scene === "Wild"
        && during.music.tracks.find(t => t.scene === "Wild")?.volume > 0.28);
      await frames(8);
    }
    await page.waitForFunction(() => savannaState.page === 1);
    await settled("Wild");
    check("returning to camp keeps the exploration cue", (await inspect()).music.scene === "Wild");
    const finale = structuredClone(seed);
    finale.chapter = 22;
    finale.story.chapter = 22;
    finale.boss_dead = true;
    finale.territories = [true, true, true];
    Object.assign(finale.campaign, {
      screenplay: 2,
      scenes_seen: 65535 & ~(1 << 14),
      site: 3,
      flagged: true,
      instinct: "Restraint",
      pact: "Shared",
      nara_joined: true,
      sisters_joined: true,
      guide: {x: 0, z: 8},
      food_missions_done: 7,
      instinct_camp_seen: 7,
      return_talks: 0,
    });
    Object.assign(finale.player, {pos: {x: 0, z: 8}, health: 100, hunger: 100});
    Object.assign(finale.pride, {recruited: true, stores: 0});
    finale.pride.pos = {x: -4, z: 8};
    finale.pride.companions.forEach((companion, i) => { companion.pos = {x: 4 + 3 * i, z: 8}; });
    await load(finale);
    await settled("Victory");
    check("first finale chapter plays the exclusive victory cue",
      (await inspect()).chapter === 22
      && (await inspect()).music.tracks.find(t => t.scene === "Victory").volume > 0.28);
    await page.goto(`${url}/?scene=camp-summit&playtest=1`);
    await ready(); await page.locator("canvas").click();
    await settled("Victory");
    check("summit finale scene keeps the victory cue",
      (await inspect()).chapter === 23 && (await inspect()).page === 1);
    const ending = structuredClone(finale);
    ending.chapter = 24; ending.story.chapter = 24;
    ending.campaign.scenes_seen = 131071 & ~(1 << 14);
    await load(ending, true, 7); await settled("Victory");
    check("resuming the unread ending plays victory music",
      (await inspect()).story[0] === 12 && (await inspect()).music.scene === "Victory");
    await tap("KeyJ"); await settled("Wild");
    check("completed-story exploration returns to wild music", (await inspect()).page === 1);
    await tap("KeyO"); await tap("KeyI");
    await tap("ArrowUp"); await tap("Enter"); await settled("Victory");
    check("journal replay selects victory music for the ending",
      (await inspect()).page === 7 && (await inspect()).story[0] === 12);
    const openingStory = structuredClone(seed);
    openingStory.chapter = 1; openingStory.story.chapter = 1;
    openingStory.campaign.screenplay = 2;
    openingStory.campaign.scenes_seen = 131071 & ~1;
    await load(openingStory, true, 7); await settled("Wild");
    check("ordinary unread story resumed from the menu plays gameplay music",
      (await inspect()).music.scene === "Wild");
    // The showcase is the same boss encounter used by the combat regression.
    await page.goto(`${url}/?scene=combat-charge&playtest=1`);
    await ready(); await page.locator("canvas").click();
    await settled("Battle");
    const battle = (await inspect()).music.tracks.find(t => t.scene === "Battle");
    check("threat plays combat music below exploration volume", battle.volume <= 0.301);
    seed.player.pos = {x:0,z:8};
    await load(seed,false); await frames(40);
    check("disabled music stops every stream", (await inspect()).music.tracks.every(t => !t.playing && t.volume === 0));
    await page.waitForFunction(() => globalThis.musicPCM?.rms < 0.0001, null, {timeout:10000});
    check("disabled music produces silent PCM", await page.evaluate(() => musicPCM.rms < 0.0001));
    for (const zh of [true,false]) {
      const language = zh ? "Mandarin" : "English";
      await load(openingStory, false, 7, {sound:true,zh});
      for (let line = 0; line < 2; line++) {
        assert.deepEqual((await inspect()).story, [0,line]);
        await frames(36);
        await page.waitForFunction(() => globalThis.musicPCM?.rms > 0.003, null, {timeout:10000});
        check(`${language} story page ${line + 1} produces narration PCM`,
          (await inspect()).music.tracks.every(t => !t.playing && t.volume === 0));
        if (line === 0) await tap("Enter");
      }
      await tap("KeyJ");
      await frames(36);
      await page.waitForFunction(() => globalThis.musicPCM?.rms < 0.0001, null, {timeout:10000});
      check(`${language} narration stops when leaving the story`, (await inspect()).page !== 7);
    }
    check("no browser runtime errors", errors.length === 0);
    return {mode:"music",checks};
  } finally { await context.close(); }
}

if (process.argv[1]?.endsWith("/music-test.mjs")) {
  const server = await serve();
  const browser = await chromium.launch({headless:true,
    executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE,
    args:["--enable-unsafe-swiftshader","--autoplay-policy=no-user-gesture-required"]});
  try {
    console.log(JSON.stringify(await testMusic(browser,`http://127.0.0.1:${server.address().port}`),null,2));
  } finally { await browser.close(); server.close(); }
}
