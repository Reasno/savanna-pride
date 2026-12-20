import { chromium } from "playwright";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";
import { testEncounters } from "./encounter-test.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/local-tasks";
await mkdir(output, {recursive:true});
const server = await serve();
const browser = await chromium.launch({headless:true, args:["--enable-unsafe-swiftshader", "--autoplay-policy=no-user-gesture-required"]});
const checks = [], errors = [];
try {
  const context = await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(() => {
    document.addEventListener("DOMContentLoaded", () => document.documentElement.classList.add("hosted"));
    window.testPad = {axes:[0,0,0,0],buttons:[]};
    Object.defineProperty(navigator, "getGamepads", {value:() => [{
      id:"Local task controller",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:testPad.axes,
      buttons:Array.from({length:17}, (_,i) => ({pressed:testPad.buttons.includes(i),
        touched:false,value:+testPad.buttons.includes(i)})),
    }]});
  });
  const page = await context.newPage();
  page.on("pageerror", e => errors.push(e.message));
  const origin = `http://127.0.0.1:${server.address().port}`;
  await page.goto(`${origin}/?playtest=1`);
  const frame = page.mainFrame();
  const ready = () => frame.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  await ready();
  const inspect = () => frame.evaluate(() => ({...savannaState,...savannaInspection}));
  const frames = async (n=4) => {
    const before = (await inspect()).frame;
    await frame.waitForFunction(target => savannaState.frame >= target, before+n, {timeout:120000});
  };
  const input = (axes=[0,0,0,0], buttons=[]) =>
    page.evaluate(pad => Object.assign(testPad,pad), {axes,buttons});
  const tap = async button => {
    await input([0,0,0,0],[button]); await frames(3);
    await input(); await frames(3);
  };
  const basis = s => {
    const p=s.camera.position,t=s.camera.target,l=Math.hypot(t[0]-p[0],t[2]-p[2]);
    const forward=[(t[0]-p[0])/l,(t[2]-p[2])/l];
    return {forward,right:[-forward[1],forward[0]]};
  };
  const check = (name, pass, detail) => {
    assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
    checks.push({name,pass});
    console.log(name);
  };
  const schema = 2;
  const args = {page,frame,output,schema,inspect,frames,input,tap,basis,check};
  if (!process.argv.includes("--outpost-only")) await testEncounters(args);

  async function loadGame(game) {
    await input();
    await frame.evaluate(({game,schema}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema,game,settings:{zh:true}})), {game,schema});
    await page.goto(`${origin}/?playtest=1`); await ready(); await tap(1);
    return inspect();
  }
  const distance = (s,p) => Math.hypot(s.x-p.x,s.z-p.z);
  async function walkTo(p, stop) {
    let s = await inspect();
    for (let i=0;i<240 && !stop(s);i++) {
      const {forward,right}=basis(s),x=p.x-s.x,z=p.z-s.z,l=Math.max(Math.hypot(x,z),0.01);
      await input([(x*right[0]+z*right[1])/l,-(x*forward[0]+z*forward[1])/l,0,0]);
      await frames(5); s=await inspect();
    }
    await input(); await frames();
    return inspect();
  }
  await page.goto(`${origin}/?playtest=1&scene=outpost`); await ready();
  let outpostGame = (await inspect()).game;
  const den = {x:-68,z:44};
  outpostGame.campaign.scenes_seen = 131071;
  outpostGame.wild.encounter = null;
  outpostGame.wild.active_den = null;
  outpostGame.wild.next_event = 600;
  outpostGame.wild.raid_timer = 720;
  outpostGame.wild.dens_seen = [true,true,true];
  outpostGame.wild.safe_for = [600,600,600];
  outpostGame.animals = [];
  outpostGame.player.pos = {x:den.x,z:den.z-28};
  let outpost = await loadGame(outpostGame);
  check("outpost has no distant purple task", outpost.game.wild.active_den === null && !outpost.purple_marker,
    {page:outpost.page,pos:outpost.game.player.pos,den:outpost.game.wild.active_den});
  outpost = await walkTo(den, s => s.game.wild.active_den === 0);
  check("walking near activates the outpost task", outpost.game.wild.active_den === 0 && !!outpost.purple_marker);
  const outpostBefore = {food:outpost.game.pride.stores,failed:outpost.game.wild.failed};
  await frame.locator("canvas").screenshot({path:resolve(output,"local-outpost-active.png")});
  outpost = await walkTo({x:den.x,z:den.z-45}, s => s.game.wild.active_den === null);
  check("walking away ends the outpost task without a penalty",
    !outpost.purple_marker && !outpost.game.wild.secured[0]
    && outpost.game.pride.stores === outpostBefore.food && outpost.game.wild.failed === outpostBefore.failed);
  outpost = await walkTo(den, s => s.interaction === "Y  宣示据点");
  check("returning resumes the outpost and offers declaration", outpost.game.wild.active_den === 0
    && outpost.interaction === "Y  宣示据点");
  await tap(2);
  outpost = await inspect();
  check("Y secures the outpost", outpost.game.wild.secured[0]);
  outpost = await loadGame(outpost.game);
  check("declared outpost stays secured after reload and has no purple task",
    outpost.game.wild.secured[0] && outpost.game.wild.active_den === null && !outpost.purple_marker);
  await page.goto(`${origin}/?playtest=1&scene=encounter-carcass`); await ready();
  let {game} = await inspect();
  const site = game.wild.encounter.pos;
  game.wild.encounter = null;
  game.wild.rescue_lioness = null;
  game.wild.active_den = null;
  game.wild.next_event = 0;
  game.wild.raid_timer = 720;
  game.wild.secured = [true,true,true];
  game.animals = [];
  game.player.pos = {x:0,z:8};
  game.campaign.scenes_seen = 131071;
  let s = await loadGame(game);
  check("no distant purple encounter", !s.game.wild.encounter && !s.purple_marker);
  s = await walkTo(site, s => !!s.game.wild.encounter);
  check("walking near a site activates its purple task",
    !!s.game.wild.encounter && distance(s,s.game.wild.encounter.pos) <= 26 && !!s.purple_marker, s);
  const activeSite = s.game.wild.encounter.pos;
  s.game.animals = [];
  s = await loadGame(s.game);
  const before = {failed:s.game.wild.failed,food:s.game.pride.stores};
  await frame.locator("canvas").screenshot({path:resolve(output,"local-task-active.png")});
  s = await walkTo({x:activeSite.x+45,z:activeSite.z}, s => !s.game.wild.encounter);
  check("walking far ends the task and removes the purple marker without loss",
    !s.game.wild.encounter && !s.purple_marker && s.game.wild.failed === before.failed
      && s.game.pride.stores === before.food);
  await frame.locator("canvas").screenshot({path:resolve(output,"local-task-ended.png")});

  await page.goto(`${origin}/?playtest=1&scene=encounter-rescue`); await ready();
  ({game} = await inspect());
  game.campaign.scenes_seen = 131071;
  game.wild.encounter.kind = "Raid";
  game.wild.encounter.seconds = 120;
  game.wild.encounter.pos = {x:0,z:-24};
  game.wild.rescue_lioness = null;
  game.player.pos = {x:-60,z:-8};
  game.wild.active_den = null;
  game.wild.secured = [true,true,true];
  game.animals = game.animals.filter(a => a.id >= 300 && a.id < 310);
  s = await loadGame(game);
  const seconds = s.game.wild.encounter.seconds;
  await frames(30);
  s = await inspect();
  check("camp raid stays active far away and continues counting down",
    s.game.wild.encounter?.kind === "Raid" && s.game.wild.encounter.seconds < seconds && !!s.purple_marker);
  check("no browser runtime errors", errors.length === 0, errors);
  await writeFile(resolve(output,"report.json"),JSON.stringify({checks,errors},null,2));
  console.log(`${checks.length} browser checks passed`);
} finally {
  await browser.close();
  server.close();
}
