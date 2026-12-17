import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/thorn-route";
await mkdir(output, { recursive:true });
const server = await serve(), url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({headless:true,args:["--enable-unsafe-swiftshader"]});
const page = await browser.newPage({viewport:{width:640,height:480}}), checks=[], errors=[];
page.on("pageerror",e=>errors.push(e.message));
const ready=()=>page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
const inspect=()=>page.evaluate(()=>({...savannaState,...savannaInspection}));
async function frames(n=4) {
  const start=(await inspect()).frame;
  await page.waitForFunction(n=>savannaState.frame>=n,start+n);
}
async function load(game,zh=true) {
  await page.goto(`${url}/?scene=pride&playtest=1`);await ready();
  await page.evaluate(({game,zh})=>gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({schema:2,game,settings:{zh},view:{yaw:0,pitch:0.65}})),{game,zh});
  await page.goto(`${url}/?playtest=1`);await ready();
  await page.locator("canvas").click();await page.keyboard.press("Enter");await frames();
  await page.evaluate(()=>{document.documentElement.classList.add("hosted");window.dispatchEvent(new Event("resize"));});
  assert.equal((await inspect()).page,1);
}
function check(name,pass) {assert.ok(pass,name);checks.push(name);}
try {
  await page.goto(`${url}/?playtest=1`);await ready();
  const seed=structuredClone((await inspect()).game);
  for(const zh of [true,false]) {
    const g=structuredClone(seed);
    g.chapter=g.story.chapter=17;
    Object.assign(g.campaign,{active:true,screenplay:2,scenes_seen:65535,intro_seen:0xffffffff,
      steps:0,pact:"Separate",nara_joined:true,sisters_joined:true,food_mission:null});
    g.player.pos={x:-64,z:-18};g.player.invulnerable=600;g.player.hunger=100;g.pride.stores=0;
    g.pride.recruited=true;g.pride.command="Idle";g.pride.home_duties=["Idle","Idle","Idle"];
    g.animals=[];g.wild.next_event=600;g.wild.raid_checked=true;
    await load(g,zh);let s=await inspect();
    let guards=s.game.animals.filter(a=>[120,121,122].includes(a.id));
    check(`separate route creates three lionesses (${zh})`,guards.length===3 && guards.every(a=>a.health>0));
    const combat=structuredClone(s.game);
    for(const [i,a] of combat.animals.filter(a=>[120,121,122].includes(a.id)).entries()) {
      a.pos={x:-64+(i-1)*3,z:-14};a.arrival=null;a.health=1;a.alert=0;
    }
    await load(combat,zh);
    await page.locator("canvas").screenshot({path:resolve(output,`thorn-three-${zh}.png`)});
    const key=await page.evaluate(()=>gizletInput.keysFor("y")[0]);
    await page.keyboard.down(key);await frames(2);await page.keyboard.up(key);await frames(12);
    s=await inspect();
    guards=s.game.animals.filter(a=>[120,121,122].includes(a.id));
    check(`all three driven off alive by actual roar (${zh})`,guards.length===3 && guards.every(a=>a.departure!==null && a.health>0 && a.corpse===0));
    check(`full victory pays eight once (${zh})`,s.game.pride.stores===8 && !!(s.game.campaign.steps&256));
    const saved=structuredClone(s.game);
    saved.animals=saved.animals.filter(a=>![120,121,122].includes(a.id));
    await load(saved,zh);s=await inspect();
    check(`completed save retains victory without guard respawn (${zh})`,s.game.pride.stores===8 && !s.game.animals.some(a=>[120,121,122].includes(a.id)));
    const watch=structuredClone(seed);
    watch.chapter=watch.story.chapter=19;
    Object.assign(watch.campaign,{active:true,screenplay:2,scenes_seen:65535,intro_seen:0xffffffff,
      steps:0,raid_done:false,food_mission:null});
    watch.player.pos={x:-50.5,z:-25};watch.player.invulnerable=600;
    watch.wild.next_event=600;watch.wild.raid_checked=true;watch.animals=[];
    await load(watch,zh);s=await inspect();
    check(`observation narration keeps approaching identity hidden (${zh})`,
      !/赤岩之王|Ridge King/.test([s.chapter_context,s.briefing,s.objective_hint].join(" ")));
    await page.locator("canvas").screenshot({path:resolve(output,`spring-observation-${zh}.png`)});
  }
  assert.deepEqual(errors,[]);
  await writeFile(resolve(output,"checks.json"),JSON.stringify({checks,errors},null,2));
  console.log(JSON.stringify({count:checks.length,checks,output}));
} finally {await browser.close();server.close();}
