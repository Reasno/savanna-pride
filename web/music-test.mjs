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
            globalThis.musicPCM = {rms:Math.sqrt(energy / samples.length)};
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
  async function load(game, music=true) {
    // Capture pages do not checkpoint on departure, so they can stage a save.
    await page.goto(`${url}/?scene=pride&playtest=1`);
    await ready();
    await page.evaluate(({game,music}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{music,sound:false}})), {game,music});
    await page.goto(`${url}/?playtest=1`);
    await ready(); await page.locator("canvas").click(); await tap("Enter");
    const restored = await inspect();
    check("saved scene enters play", restored.page === 1);
    check("saved music fixture is restored", restored.chapter === game.chapter
      && restored.game.pride.stores === game.pride.stores
      && Math.hypot(restored.x-game.player.pos.x, restored.z-game.player.pos.z) < 0.5);
  }
  try {
    await page.goto(`${url}/?scene=pride&playtest=1`);
    await ready(); await page.locator("canvas").click();
    check("all four Ogg streams load in the browser", (await inspect()).music.tracks.length === 4);
    const seed = structuredClone((await inspect()).game);
    seed.chapter = 0; seed.story.chapter = 0; seed.campaign.scenes_seen = 32767;
    seed.campaign.steps = 0; seed.campaign.meals = 0;
    seed.player.health = 100; seed.player.hunger = 100;
    seed.player.pos = {x:0,z:8}; seed.animals = [];
    seed.wild.encounter = null; seed.wild.raid_checked = true;
    seed.pride.cub = true; seed.pride.cub_fed = 18; seed.pride.stores = 0;
    seed.narrative = {learned:0,crisis_started:false,crisis_resolved:false};
    await load(seed);
    await settled("Camp");
    check("camp plays the warm home cue", (await inspect()).music.scene === "Camp");
    await page.waitForFunction(() => globalThis.musicPCM?.rms > 0.002, null, {timeout:10000});
    check("music produces nonzero PCM at the Web Audio output", await page.evaluate(() => musicPCM.rms > 0.002));
    await tap("KeyP");
    await page.waitForFunction(() => savannaInspection.music.tracks.find(t => t.playing)?.volume < 0.16);
    check("pause lowers music and preserves its scene", (await inspect()).music.scene === "Camp");
    await tap("KeyP"); await settled("Camp");
    await tap("KeyI");
    check("camp conversation opens", (await inspect()).page === 9);
    await settled("Story");
    check("dialogue crossfades to the sparse story cue", (await inspect()).music.scene === "Story");
    await tap("KeyJ"); await settled("Camp");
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
