import assert from "node:assert/strict";
import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output=process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/narrative-reveal";
await mkdir(output,{recursive:true});
const server=await serve(), url=`http://127.0.0.1:${server.address().port}`;
const browser=await chromium.launch({headless:true,args:["--enable-unsafe-swiftshader"]});
const page=await browser.newPage({viewport:{width:640,height:480}});
const checks=[], errors=[], samples=[];
page.on("pageerror",e=>errors.push(e.message));
const ready=()=>page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
const inspect=()=>page.evaluate(()=>({...savannaState,...savannaInspection}));
async function frames(n=4) {
  const target=(await inspect()).frame+n;
  await page.waitForFunction(target=>savannaState.frame>=target,target);
}
async function load(game,zh) {
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  await page.evaluate(({game,zh})=>gizletInput.storage.setItem("savanna.journey",
    JSON.stringify({schema:2,game,settings:{zh},view:{yaw:0,pitch:0.5}})),{game,zh});
  await page.goto(`${url}/?playtest=1`); await ready();
  await page.locator("canvas").click(); await page.keyboard.press("Enter"); await frames();
  await page.evaluate(()=>{document.documentElement.classList.add("hosted");window.dispatchEvent(new Event("resize"));});
  const s=await inspect();
  assert.equal(s.page,1);
  samples.push({chapter:s.chapter,zh,steps:s.game.campaign.steps,searches:s.game.campaign.searches,
    goal:s.chapter_goal,context:s.chapter_context,hint:s.objective_hint,subtitle:s.subtitle});
  return s;
}
function check(name,pass) { assert.ok(pass,name); checks.push(name); }
function words(s) { return [s.chapter_goal,s.chapter_context,s.briefing,s.objective_hint].join(" "); }
try {
  await page.goto(`${url}/?playtest=1`); await ready();
  const seed=structuredClone((await inspect()).game);
  function fixture(chapter) {
    const g=structuredClone(seed);
    g.chapter=g.story.chapter=chapter;
    Object.assign(g.campaign,{active:true,screenplay:2,scenes_seen:65535,intro_seen:0xffffffff,
      steps:0,food_mission:null,nara_joined:true,sisters_joined:true,
      raid_done:false,food_stolen:false,searches:0});
    g.pride.recruited=true; g.pride.stores=8;
    Object.assign(g.player,{pos:{x:0,z:0},invulnerable:600,hunger:100});
    g.animals=[]; g.wild.next_event=600; g.wild.raid_checked=true;
    return g;
  }
  for(const zh of [true,false]) {
    for(let stage=0;stage<4;stage++) {
      const g=fixture(20);
      Object.assign(g.campaign,{food_stolen:true,searches:stage,final_chase:stage===3?1:0});
      g.pride.stores=0;
      const s=await load(g,zh);
      check(`search stage survives load (${stage},${zh})`,s.game.campaign.searches===stage);
      check(`search hides future king and branch outcomes (${stage},${zh})`,
        !/赤岩之王|Ridge King|幼狮|cub|最后一只|last gazelle/.test(words(s)));
      if(stage===0) check(`first search hides later sites and prey (${zh})`,
        !/东岸|泉边|瞪羚|east|spring|gazelle/.test(words(s)));
      if(stage===1) check(`second search hides spring prey (${zh})`,
        !/泉边|瞪羚|spring|gazelle/.test(words(s)));
      if(stage===2) check(`spring search hides unseen gazelle (${zh})`,
        !/瞪羚|gazelle/.test(words(s)));
      if(stage===3) check(`fleeing gazelle is now named (${zh})`,/瞪羚|gazelle/.test(words(s)));
      if(zh && stage===0) await page.locator("canvas").screenshot({path:resolve(output,"first-search.png")});
    }
    const spring=fixture(16);
    spring.player.pos={x:-40,z:-22};
    spring.discoveries[4]=true;
    let s=await load(spring,zh);
    check(`spring inspection hides unidentified pride (${zh})`,!/荆棘|Thorn/.test(words(s)));
    const key=await page.evaluate(()=>gizletInput.keysFor("x")[0]);
    await page.keyboard.down(key); await frames(2); await page.keyboard.up(key); await frames(4);
    s=await inspect();
    check(`actual inspection reveals old wounds (${zh})`,
      !!(s.game.campaign.steps&2) && /荆棘|Thorn/.test(words(s)));
    if(zh) await page.locator("canvas").screenshot({path:resolve(output,"spring-after-inspection.png")});
    for(const pact of ["Shared","Separate"]) {
      const battle=fixture(21);
      battle.campaign.pact=pact;
      s=await load(battle,zh);
      check(`battle hides branch configuration (${pact},${zh})`,
        !/幼狮|cub|荆棘|Thorn|共饮|sharing|独占|claimed/.test(s.chapter_context));
    }
    const home=fixture(22); home.boss_dead=true;
    s=await load(home,zh);
    check(`return narration hides greeting checklist (${zh})`,
      !/科拉.*伊玛妮|Kora.*Imani|固定|fixed|登上巨岩|climb.*rock/i.test(s.chapter_context));
    if(zh) await page.locator("canvas").screenshot({path:resolve(output,"return-trail.png")});
  }
  assert.deepEqual(errors,[]);
  await writeFile(resolve(output,"checks.json"),JSON.stringify({checks,errors,samples},null,2)+"\n");
  console.log(JSON.stringify({count:checks.length,output}));
} catch(error) {
  await writeFile(resolve(output,"failure.json"),JSON.stringify({checks,errors,samples,state:await inspect()},null,2));
  await page.locator("canvas").screenshot({path:resolve(output,"failure.png")});
  throw error;
} finally {await browser.close();server.close();}
