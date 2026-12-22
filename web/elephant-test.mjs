import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const output = process.env.SAVANNA_ELEPHANT_OUTPUT || resolve("previews");
await mkdir(output, {recursive:true});
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({headless:true,
  executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE,
  args:["--enable-unsafe-swiftshader"]});
const checks = [], errors = [], measures = [];
const distance = (a,b) => Math.hypot(a.x-b.x,a.z-b.z);
const check = (name, pass) => { assert.ok(pass,name); checks.push(name); };
try {
  const context = await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(() => {
    window.testPad = {buttons:[],axes:[0,0,0,0]};
    Object.defineProperty(navigator,"getGamepads",{value:()=>[{
      id:"Elephant chapter controller",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:testPad.axes,
      buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
        touched:testPad.buttons.includes(i),value:testPad.buttons.includes(i)?1:0})),
    }]});
  });
  const page = await context.newPage();
  page.on("pageerror",e=>errors.push(e.message));
  const ready = () => page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12,
    null,{timeout:60000});
  const inspect = () => page.evaluate(()=>({...savannaState,...savannaInspection}));
  const frames = async n => {
    const start = (await inspect()).frame;
    await page.waitForFunction(n=>savannaState.frame>=n,start+n,{timeout:60000});
  };
  const input = (buttons=[],axes=[0,0,0,0]) => page.evaluate(({buttons,axes})=>{
    testPad.buttons=buttons;testPad.axes=axes;
  },{buttons,axes});
  async function tap(button) {
    await input([button]); await frames(3); await input(); await frames(3);
  }
  async function load(game,zh=true) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game,zh})=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh},view:{yaw:game.player.yaw,pitch:0.35}})),{game,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await tap(1);
    await page.evaluate(()=>{
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(()=>document.querySelector("canvas").width===640
      && document.querySelector("canvas").height===480);
    check("chapter enters gameplay",(await inspect()).page===1);
    check("staged save retains chapter",(await inspect()).chapter===game.chapter);
  }
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const game = structuredClone((await inspect()).game);
  game.chapter=11;game.story.chapter=999;game.campaign.steps=0;
  game.campaign.screenplay=2;game.campaign.scenes_seen=65535;
  game.campaign.hunt_target="Elephant";
  game.campaign.nara_joined=true;game.campaign.sisters_joined=false;
  game.pride.recruited=true;game.pride.cub=true;game.pride.stores=18;
  game.pride.command="Forage";game.pride.home_duties=["Forage","Forage","Forage"];
  game.player.pos={x:-35,z:27};game.player.yaw=Math.PI;
  game.player.hunger=100;game.player.level=4;game.player.skills=[2,1,1];
  game.player.health=122;game.player.stamina=118;
  game.pride.pos={x:-32,z:27};
  game.wild.next_event=600;game.wild.raid_checked=true;game.wild.safe_for=[600,600,600];
  await load(game);
  let s=await inspect();
  const elephant = s.game.animals.find(a=>a.id===118);
  check("mainline target is a single elephant",elephant?.species==="Elephant"
    && s.game.animals.filter(a=>a.id===118).length===1);
  check("elephant chapter preserves solo assignments",s.game.pride.command==="Forage"
    && s.game.pride.home_duties.every(duty=>duty==="Forage"));
  check("chapter goal describes elephant",s.chapter_goal.includes("大象"));
  check("prey visibly begin a saved exodus",s.game.animals.some(a=>a.final_departure && a.departure)
    && s.game.campaign.seasonal_prey.length>0);
  check("HUD directs flanking and stomp evasion",JSON.stringify(s.objective).includes("重踏")
    || JSON.stringify(s).includes("B 避开重踏"));
  await page.locator("canvas").screenshot({path:resolve(output,"chapter12-elephant.png")});
  // Record every published frame, including time spent taking screenshots.
  await page.evaluate(()=>{
    let sample=globalThis.savannaInspection;
    globalThis.exodusTrace={maximumStep:0,offscreenRelocations:0,visibleJumps:0,steps:0,
      missing:[],backtracked:[],goals:{},remaining:{},first:{},before:{},player:{x:0,z:0},moving:new Set()};
    const DRAW=66;
    const distance=(a,b)=>Math.hypot(a.x-b.x,a.z-b.z);
    Object.defineProperty(globalThis,"savannaInspection",{
      configurable:true,get:()=>sample,set(next){
        sample=next;
        if(globalThis.savannaState.page!==1)return;
        const trace=globalThis.exodusTrace;
        const observer=next.game.player.pos;
        for(const [id,pos] of Object.entries(trace.before)){
          const a=next.game.animals.find(a=>a.id===Number(id));
          if(!a){
            if(distance(pos,observer)<=DRAW
              || !next.game.campaign.seasonal_prey.some(saved=>saved.id===Number(id)))
              trace.missing.push(id);
            continue;
          }
          const step=distance(a.pos,pos);
          trace.maximumStep=Math.max(trace.maximumStep,step);
          if(step>0.75){
            // Direct repositioning is only legal while both ends are outside
            // the draw radius; anything else must be walked.
            if(distance(pos,trace.player)>DRAW&&distance(a.pos,observer)>DRAW)
              trace.offscreenRelocations++;
            else trace.visibleJumps++;
          }
          const goal=trace.goals[id];
          if(!goal)continue;
          const left=distance(a.pos,goal);
          if(trace.remaining[id]!==undefined&&left>trace.remaining[id]+0.75)
            trace.backtracked.push({id,from:trace.remaining[id],to:left});
          trace.remaining[id]=left;
          if(trace.remaining[id]>0.6)trace.moving.add(id);
        }
        trace.before={};
        for(const a of next.game.animals.filter(a=>a.final_departure && a.departure)){
          trace.before[a.id]={...a.pos};
          if(a.departure&&!trace.goals[a.id]){
            trace.goals[a.id]={...a.departure};
            trace.first[a.id]=distance(a.pos,a.departure);
            trace.remaining[a.id]=trace.first[a.id];
          }
        }
        trace.player={...observer};
        trace.steps++;
      },
    });
  });
  await frames(180);
  s=await inspect();
  check("solo hunters do not attack the elephant",s.game.animals.find(a=>a.id===118).health===elephant.health);
  check("solo hunters move away from the player",distance(s.game.pride.pos,s.game.player.pos)>8
    && distance(s.game.pride.companions[0].pos,s.game.player.pos)>8);
  const trace=await page.evaluate(()=>({...exodusTrace,moving:[...exodusTrace.moving]}));
  const goals=Object.keys(trace.goals);
  // A published sample can cover several fixed updates after a slow frame, so
  // continuity is checked per route: nothing moves backwards, nothing jumps
  // inside the draw radius, and every animal with ground left keeps closing in.
  const travelled=goals.filter(id=>trace.first[id]>=2);
  const progressed=travelled.filter(id=>trace.remaining[id]<=trace.first[id]-.25);
  const arrived=goals.filter(id=>trace.remaining[id]<=0.6);
  check("migrating animals only leave outside view with a saved record",trace.missing.length===0);
  check("migration never jumps inside the draw radius",trace.visibleJumps===0);
  check("migration has a continuous route",trace.backtracked.length===0);
  check("migrating animals keep walking to their destination",
    travelled.length>=6&&progressed.length===travelled.length);
  measures.push({migrationFrames:trace.steps,maximumStep:+trace.maximumStep.toFixed(2),
    offscreenRelocations:trace.offscreenRelocations,migrating:goals.length,
    travelled:travelled.length,progressed:progressed.length,arrived:arrived.length,
    remaining:Object.fromEntries(goals.map(id=>[id,+trace.remaining[id].toFixed(2)]))});
  const saved=structuredClone(s.game);
  await load(saved);
  s=await inspect();
  check("reloading preserves solo assignments",s.game.pride.command==="Forage"
    && s.game.pride.home_duties.every(duty=>duty==="Forage"));
  const elapsed=s.time;
  const migrating=saved.animals.filter(a=>a.final_departure && a.departure);
  check("reload keeps every migrating animal on its route",migrating.every(a=>{
    const b=s.game.animals.find(b=>b.id===a.id);
    return b ? b.final_departure&&distance(a.departure,b.departure)<0.001
      : distance(a.pos,saved.player.pos)>66
        && s.game.campaign.seasonal_prey.some(record=>record.id===a.id);
  }));
  // A lion far outside the draw radius may be placed ahead on reload; anything
  // the player could see must keep walking from where it stood.
  check("reload never moves a visible migrating animal",migrating.every(a=>{
    if(distance(a.pos,saved.player.pos)>66)return true;
    const b=s.game.animals.find(b=>b.id===a.id);
    return b&&distance(a.pos,b.pos)<7*elapsed+0.5;
  }));
  await page.locator("canvas").screenshot({path:resolve(output,"chapter12-elephant-exodus.png")});
  // A real attack input must hurt the elephant and draw a heavy counter.
  const fight=structuredClone(s.game),target=fight.animals.find(a=>a.id===118);
  // Stage the attack on open ground instead of beside the exodus route's rocks.
  target.pos={x:-35,z:27};target.home={...target.pos};
  target.arrival=null;target.departure=null;
  target.final_departure=false;target.story_fleeing=false;target.story_returning=false;
  fight.player.pos={x:target.pos.x+3.8,z:target.pos.z};fight.player.yaw=-Math.PI/2;
  fight.player.attack=0;fight.player.bite_origin=null;
  target.yaw=0;
  fight.pride.pos={x:target.pos.x-4,z:target.pos.z+3};
  fight.pride.command="Idle";fight.pride.home_duties=["Idle","Idle","Idle"];
  await load(fight);
  const beforeState=await inspect(),before=beforeState.game;
  const capacity=beforeState.food_capacity;
  if(!process.argv.includes("--return")){
  for(let i=0;i<24;i++){
    const current=await inspect(),a=current.game.animals.find(a=>a.id===118);
    if(a.health<before.animals.find(a=>a.id===118).health)break;
    const dx=a.pos.x-current.game.player.pos.x,dz=a.pos.z-current.game.player.pos.z;
    const length=Math.hypot(dx,dz)||1,yaw=current.camera.yaw;
    await input([1],[(-dx*Math.cos(yaw)+dz*Math.sin(yaw))/length,
      -(dx*Math.sin(yaw)+dz*Math.cos(yaw))/length,0,0]);
    await frames(8);
  }
  await input();
  s=await inspect();
  await page.locator("canvas").screenshot({path:resolve(output,"chapter12-elephant-combat.png")});
  check("controller A damages the elephant",s.game.animals.find(a=>a.id===118).health
    < before.animals.find(a=>a.id===118).health);
  measures.push({playerHealth:s.game.player.health,elephantHealth:s.game.animals.find(a=>a.id===118).health});
  await page.locator("canvas").screenshot({path:resolve(output,"chapter12-elephant-combat.png")});
  const warning=structuredClone(fight),heavy=warning.animals.find(a=>a.id===118);
  warning.player.pos={x:heavy.pos.x,z:heavy.pos.z+5.1};warning.player.yaw=Math.PI;
  heavy.health-=1;heavy.yaw=0;heavy.windup=0.8;heavy.alert=6;heavy.cooldown=0;
  heavy.strike_path=null;heavy.stun=0;
  warning.player.invulnerable=0;warning.player.attack=0;warning.player.bite_origin=null;
  warning.pride.health=0;warning.campaign.nara_joined=false;
  async function finishHeavyStrike() {
    await page.waitForFunction(()=>{
      const target=savannaInspection.game.animals.find(a=>a.id===118);
      return target?.windup===0 && target.cooldown>0;
    },null,{timeout:60000});
  }
  await load(warning);await finishHeavyStrike();
  const standing=(await inspect()).game.player.health;
  await load(warning);
  // Press within the actual telegraph; page startup and canvas timing vary.
  await page.waitForFunction(()=>{
    const target=savannaInspection.game.animals.find(a=>a.id===118);
    if (!(target?.windup>0 && target.windup<=0.18)) return false;
    testPad.buttons=[0];testPad.axes=[1,0,0,0];
    return true;
  },null,{timeout:60000});
  await frames(2);
  check("controller B starts a directional dodge",(await inspect()).game.player.dodge_remaining>0);
  await input();await finishHeavyStrike();
  const dodged=(await inspect()).game.player.health;
  assert.ok(standing<warning.player.health && dodged===warning.player.health,
    `directional dodge avoids the elephant heavy strike: ${JSON.stringify({
      standing,dodged,initial:warning.player.health,
    })}`);
  checks.push("directional dodge avoids the elephant heavy strike");
  measures.push({standing,dodged,initialHealth:warning.player.health});
  }
  // Collecting a staged kill with full stores must still finish the hunt.
  const caught=structuredClone(fight),dead=caught.animals.find(a=>a.id===118);
  dead.health=0;dead.food=8;dead.corpse=180;dead.windup=0;dead.alert=0;
  caught.player.pos={x:dead.pos.x,z:dead.pos.z+3};caught.player.attack=0;
  caught.pride.stores=capacity;caught.campaign.steps=0;
  await load(caught);await tap(3);s=await inspect();
  check("full-stock X confirms elephant hunt",s.chapter===12);
  check("full-stock catch does not inflate food",s.game.pride.stores===capacity);
  for(let i=0;i<12 && s.page===7;i++){await tap(1);s=await inspect();}
  await frames(6);s=await inspect();
  const returning=structuredClone(s.game);
  returning.campaign.scenes_seen=65535;
  returning.player.pos={x:65,z:-65};returning.player.attack=0;returning.player.bite_origin=null;
  const traveler=returning.animals.find(a=>a.id===1);
  check("retained prey is present after the hunt",!!traveler);
  const origin=saved.campaign.seasonal_prey.find(a=>a.id===1)?.home;
  check("pre-migration home is recorded",!!origin);
  check("chapter completion starts returning to the saved position",
    !traveler.final_departure && distance(traveler.home,origin)<0.001
      && (traveler.arrival && distance(traveler.arrival,origin)<0.001
        || !traveler.arrival && distance(traveler.pos,origin)<0.6));
  await load(returning);
  const reloaded=(await inspect()).game.animals.find(a=>a.id===1);
  // Outside the draw radius a saved traveller may already be placed back at its
  // origin; inside it the return must still be walked from the same target.
  const alreadyHome=!reloaded.arrival&&distance(reloaded.pos,origin)<0.6;
  check("return survives save reload",alreadyHome
    ||(!reloaded.final_departure&&reloaded.arrival&&distance(reloaded.arrival,origin)<0.001));
  let returned=reloaded;
  if(!alreadyHome){
    await page.waitForFunction(()=>!savannaInspection.game.animals.find(a=>a.id===1)?.arrival,
      null,{timeout:60000});
    returned=(await inspect()).game.animals.find(a=>a.id===1);
  }
  check("prey restores its pre-migration position",
    !returned.final_departure && !returned.arrival
    && !returned.departure && distance(returned.pos,origin)<0.6);
  measures.push({returnedPrey:returned.id,origin,position:returned.pos});
  await load(saved,false);s=await inspect();
  check("English chapter title is localized",JSON.stringify(s.localized_chapters[11]).includes("Hunt on the Plains"));
  check("WebGL renders elephant and exodus",await page.locator("canvas").evaluate(c=>
    (c.getContext("webgl2")??c.getContext("webgl")).getError())===0);
  check("no page errors",errors.length===0);
  const report={status:"passed",scope:process.argv.includes("--return")?"prey return":"elephant chapter",checks,measures,errors};
  await writeFile(resolve(output,"elephant-checks.json"),JSON.stringify(report,null,2)+"\n");
  console.log(JSON.stringify(report,null,2));
  await context.close();
} finally { await browser.close();server.close(); }
