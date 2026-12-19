import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testLandscape(browser, url, output) {
  const context = await browser.newContext({ viewport:{width:640,height:480} });
  const page = await context.newPage();
  const checks = [], errors = [];
  const check = (name, value) => { assert.ok(value, name); checks.push(name); };
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => {
    if (m.type() === "error" || /Failed to compile|SHADER:.*fail/.test(m.text())) errors.push(m.text());
  });
  const inspect = () => page.evaluate(() => ({...savannaState,...savannaInspection}));
  const ready = () => page.waitForFunction(() => globalThis.savannaState?.frame > 12
    && globalThis.savannaInspection, null, {timeout:60000});
  async function tap(key) {
    const frame = (await inspect()).frame;
    await page.keyboard.down(key);
    await page.waitForFunction(n => savannaState.frame >= n, frame+3);
    await page.keyboard.up(key);
    await page.waitForFunction(n => savannaState.frame >= n, frame+6);
  }
  async function load(game, view, zh=true) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game,view,zh}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,view,settings:{zh}})), {game,view,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await tap("Enter");
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
  }
  try {
    await page.goto(`${url}/?playtest=1`); await ready();
    const initialGame = structuredClone((await inspect()).game);
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    seed.pride.recruited = false; seed.pride.cub = false;
    seed.pride.stores = 10;
    seed.player.hunger = 100; seed.player.health = 100;
    seed.campaign.scenes_seen = 32767;
    seed.wild.next_event = 600; seed.wild.raid_checked = true;
    seed.wild.dens_seen = [true,true,true]; seed.wild.safe_for = [600,600,600];
    seed.animals = []; seed.time = 90;
    for (const [name,position,view] of [
      ["jade",{x:37,z:-19},{yaw:0.8,pitch:0.52}],
      ["spring",{x:-52,z:-32},{yaw:Math.PI,pitch:0.58}],
    ]) {
      let dryView;
      for (const [stage,chapter,landscape] of [
        ["dry",0,[0,0]], ["drought",19,[0,1]], ["restored",24,[1,1]],
      ]) {
        const game = structuredClone(seed);
        game.chapter = chapter; game.story.chapter = chapter;
        game.player.pos = position;
        game.territories = chapter >= 19 ? [true,true,true] : [false,false,false];
        await load(game,view);
        const s = await inspect();
        check(`${name} ${stage}: landscape follows saved chapter (${s.chapter}, ${JSON.stringify(s.landscape)})`,
          JSON.stringify(s.landscape) === JSON.stringify(landscape));
        check(`${name} ${stage}: all regions remain traversable`, s.access_ridges.every(r => r == null));
        const king = s.game.animals.find(a => a.id === 40);
        check(`${name} ${stage}: only chapter-appropriate actors are staged`,
          !s.game.animals.some(a => [4,5].includes(a.id)) &&
          (chapter === 19
            ? king && !king.windup && !king.charge && !s.game.campaign.raid_started
            : king == null));
        if (stage === "dry") dryView = s.camera;
        else check(`${name}: recovery preserves the same camera`,
          Math.abs(s.camera.yaw-dryView.yaw) < 0.001
          && Math.abs(s.camera.pitch-dryView.pitch) < 0.001);
        const canvas = page.locator("canvas");
        check(`${name} ${stage}: scene renders without WebGL errors`,
          await canvas.evaluate(c => (c.getContext("webgl2") ?? c.getContext("webgl")).getError()) === 0);
        await canvas.screenshot({path:resolve(output,`landscape-${name}-${stage}.png`)});
      }
    }
    const retreat = structuredClone(seed);
    retreat.chapter = retreat.story.chapter = 16;
    retreat.player.pos = {x:-39,z:-40};
    Object.assign(retreat.campaign, {steps:3, food_missions_done:7, scenes_seen:131071});
    retreat.narrative.spring_herd_released = false;
    await load(retreat, {yaw:Math.PI,pitch:0.5});
    await page.waitForFunction(() => savannaInspection.game.narrative.spring_herd_released);
    const advanced = await inspect();
    check("spring retreat releases the herd and keeps the ambush chapter active",
      advanced.chapter === 16 && advanced.game.narrative.spring_herd_released &&
      !(advanced.game.campaign.steps & 8) &&
      advanced.game.campaign.pact === "Undecided");
    check("both spring visitors are living gazelles entering or approaching the bank",
      [96,97].every(id => advanced.game.animals.some(a => a.id === id &&
        a.species === "Gazelle" && a.health > 0 &&
        (a.arrival != null || ["Going","Drinking"].includes(a.drinking.phase)))));
    const drinking = structuredClone(advanced.game);
    drinking.chapter = drinking.story.chapter = 18;
    drinking.player.pos = {x:-52,z:-28.5};
    drinking.campaign.pact = "Shared";
    drinking.campaign.scenes_seen = 131071;
    await load(drinking, {yaw:Math.PI,pitch:0.53});
    if ((await inspect()).page === 7) await tap("KeyJ");
    await page.evaluate(() => { globalThis.landscapeDrank = []; });
    await page.waitForFunction(() => {
      if (savannaState.page !== 1) return false;
      for (const id of [96,97]) {
        const animal = savannaInspection.game.animals.find(a => a.id === id);
        if (animal?.species === "Gazelle" && animal.health > 0 && animal.arrival == null
          && animal.drinking.phase === "Drinking" && animal.drinking.elapsed > 1
          && !landscapeDrank.includes(id)) landscapeDrank.push(id);
      }
      return [96,97].every(id => landscapeDrank.includes(id));
    }, null, {timeout:120000});
    const resumed = await inspect();
    check("both gazelles reach the bank after reloading without changing the chapter",
      resumed.chapter === 18 && resumed.game.narrative.spring_herd_released);
    await page.locator("canvas").screenshot({path:resolve(output,"splitrock-gazelles.png")});
    for (const [site,position,chapter] of [
      ["spring",{x:-52,z:-41},6], ["jade",{x:47,z:-12},6],
    ]) {
      const game = structuredClone(seed);
      game.chapter = 6; game.story.chapter = 6;
      game.player.pos = position; game.player.stamina = 70;
      await load(game,{yaw:0.8,pitch:0.52});
      const before = await inspect();
      check(`early ${site}: the shore offers drinking`, before.interaction.includes("饮水"));
      await tap("KeyI");
      const after = await inspect();
      check(`early ${site}: drinking restores stamina and records its source`,
        after.game.stats.drinks === before.game.stats.drinks + 1
        && after.game.player.stamina >= 99 && after.chapter === chapter);
    }
    const formerSpring = structuredClone(seed);
    formerSpring.chapter = formerSpring.story.chapter = 6;
    formerSpring.player.pos = {x:-10,z:-46};
    formerSpring.player.stamina = 70;
    await load(formerSpring,{yaw:0,pitch:0.58});
    const before = await inspect();
    await tap("KeyI");
    check("the former basin offers neither a drinking prompt nor a drink",
      !before.interaction.includes("饮水")
      && (await inspect()).game.stats.drinks === before.game.stats.drinks);
    for (const zh of [true,false]) {
      const game = structuredClone(initialGame);
      game.chapter = 0; game.story.chapter = 0;
      game.campaign.scenes_seen = 32767;
      game.player.pos = {x:0,z:3};
      await load(game,{yaw:0.8,pitch:0.52},zh);
      await tap("KeyO");
      await tap("Enter");
      const atlas = await inspect();
      check(`${zh?"Chinese":"English"} atlas shows the whole map at the start`,
        atlas.page === 3 && atlas.tab === 0 && atlas.access_ridges.every(r => r == null));
      await page.locator("canvas").screenshot({path:resolve(output,`landscape-open-map-${zh?"zh":"en"}.png`)});
    }
    check("landscape scenes have no browser or shader errors", errors.length === 0);
    return {mode:"landscape",checks};
  } finally { await context.close(); }
}
