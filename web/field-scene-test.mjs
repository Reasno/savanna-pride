import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testFieldScenes(browser, url, output) {
  const context = await browser.newContext({viewport:{width:640,height:480}});
  const page = await context.newPage();
  const checks = [], errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("console", m => {
    if (m.type() === "error" || /SHADER:.*fail|Failed to compile/.test(m.text())) errors.push(m.text());
  });
  const inspect = () => page.evaluate(() => ({...savannaState,...savannaInspection}));
  const check = (name, value) => { assert.ok(value, name); checks.push(name); };
  const ready = () => page.waitForFunction(() => globalThis.savannaState?.frame > 12
    && globalThis.savannaInspection, null, {timeout:60000});
  async function frames(n=4) {
    const start = (await inspect()).frame;
    await page.waitForFunction(target => savannaState.frame >= target, start+n);
  }
  async function tap(key) {
    await page.keyboard.down(key); await frames();
    await page.keyboard.up(key); await frames();
  }
  async function load(game, view={yaw:Math.PI,pitch:0.55}, zh=true) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game,view,zh}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,view,settings:{zh}})), {game,view,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await tap("Enter");
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640);
    check("field scene starts in play", (await inspect()).page === 1);
  }
  try {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    seed.chapter = 18; seed.story.chapter = 18;
    seed.campaign.scenes_seen = 255; seed.campaign.pact = "Shared";
    seed.player.pos = {x:-8.5,z:-36.5};
    seed.pride.pos = {x:-10.3,z:-38.7};
    seed.player.hunger = 100; seed.player.health = 100;
    seed.pride.cub = true; seed.pride.cub_fed = 6; seed.pride.stores = 14;
    seed.territories = [true,true,true]; seed.animals = [];
    seed.wild.next_event = 600; seed.wild.raid_checked = true;
    seed.narrative = {learned:2**20,water_scene:0,crisis_started:true,crisis_resolved:true};
    await load(seed);
    let s = await inspect();
    check("spring recovery starts at the low waterline", s.landscape[1] === 0.5);
    check("Sena scrapes the outlet beside the keeper",
      s.field_actors.some(a => a.role === "Sena" && a.scrape)
      && s.field_actors.some(a => a.role === "Keeper"));
    check("HUD points to the on-site water performance", s.objective.label.includes("疏通"));
    await page.locator("canvas").screenshot({path:resolve(output,"field-spring-clearing.png")});
    await page.waitForFunction(() => savannaInspection.water_scene >= 8, null, {timeout:45000});
    s = await inspect();
    check("water rises after clearing and actors finish scraping",
      s.landscape[1] > 0.5 && s.landscape[1] < 1 && s.field_actors.every(a => !a.scrape));
    await tap("KeyP"); // Pause checkpoints an in-progress performance.
    const paused = await inspect();
    await frames(15);
    check("pause freezes the water performance", (await inspect()).water_scene === paused.water_scene);
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await tap("Enter");
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640);
    s = await inspect();
    check("reload resumes the saved recovery instead of restarting", s.water_scene >= paused.water_scene);
    await page.waitForFunction(() => savannaInspection.water_scene == null, null, {timeout:45000});
    s = await inspect();
    check("completed recovery reaches full water and releases the task HUD",
      s.landscape.every(v => v === 1) && !s.objective.label.includes("疏通"));
    await page.locator("canvas").screenshot({path:resolve(output,"field-spring-flowing.png")});
    for (const [pact,role] of [["Shared","Ash"],["Separate","Tavi"]]) {
      const game = structuredClone(seed);
      game.chapter = 19; game.story.chapter = 19; game.story.visited = 0;
      game.campaign.pact = pact; game.narrative.water_scene = null;
      game.player.pos = {x:-24,z:-59};
      await load(game,{yaw:Math.PI,pitch:0.45},pact === "Shared");
      s = await inspect();
      const actor = s.field_actors.find(a => a.role === role);
      check(`${pact} provides the correct physical guide`, !!actor);
      await frames(40);
      s = await inspect();
      const moved = s.field_actors.find(a => a.role === role);
      check(`${pact} guide walks ahead on the hoofprint route`,
        Math.hypot(moved.pos.x-actor.pos.x,moved.pos.z-actor.pos.z) > 0.3);
      check(`${pact} action has its own saved dialogue`, !!(s.game.narrative.learned & 2**(role === "Ash" ? 21 : 22)));
      check(`${pact} guide is protected from combat`, !s.game.animals.some(a => a.species === "Nomad" && a.pos.x === moved.pos.x));
      await page.locator("canvas").screenshot({path:resolve(output,`field-guide-${pact.toLowerCase()}.png`)});
      game.player.pos = {x:0,z:8};
      await load(game);
      const waiting = (await inspect()).field_actors[0].pos;
      await frames(30);
      const after = (await inspect()).field_actors[0].pos;
      check(`${pact} guide waits when the player falls behind`,
        Math.hypot(waiting.x-after.x,waiting.z-after.z) < 0.001);
    }
    check("field scenes render without browser or shader errors", errors.length === 0);
    return {mode:"field-scenes",checks};
  } finally { await context.close(); }
}
