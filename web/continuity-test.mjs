import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const output = resolve(process.env.SAVANNA_CONTINUITY_OUTPUT || "previews/continuity");
await mkdir(output, {recursive:true});
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({headless:true,
  executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE,
  args:["--enable-unsafe-swiftshader"]});
const checks=[], traces=[], errors=[];
try {
  const context=await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(()=>{
    window.pad={buttons:[],axes:[0,0,0,0]};
    Object.defineProperty(navigator,"getGamepads",{value:()=>[{
      id:"Continuity controller",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:pad.axes,
      buttons:Array.from({length:17},(_,i)=>({pressed:pad.buttons.includes(i),
        touched:false,value:Number(pad.buttons.includes(i))})),
    }]});
  });
  const page=await context.newPage();
  page.on("pageerror",e=>errors.push(e.message));
  const ready=()=>page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12,null,{timeout:60000});
  const inspect=()=>page.evaluate(()=>({...savannaState,...savannaInspection}));
  const frames=async n=>{
    const start=(await inspect()).frame;
    await page.waitForFunction(n=>savannaState.frame>=n,start+n,{timeout:60000});
  };
  const tap=async button=>{
    await page.evaluate(button=>pad.buttons=[button],button);
    await frames(3);await page.evaluate(()=>pad.buttons=[]);await frames(3);
  };
  const check=(name,pass)=>{assert.ok(pass,name);checks.push(name);};
  async function load(game) {
    await page.goto(`${url}/?scene=pride&playtest=1`);await ready();
    await page.evaluate(game=>gizletInput.storage.setItem("savanna.journey",JSON.stringify({
      schema:2,game,settings:{zh:true},view:{yaw:game.player.yaw,pitch:0.35},
    })),game);
    await page.goto(`${url}/?playtest=1`);await ready();
    await page.locator("canvas").click();await tap(1);
    await page.evaluate(()=>{
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
      let sample=globalThis.savannaInspection;
      globalThis.motion={frames:0,maximumStep:0,jumps:[],births:[],disappearances:[],before:{}};
      Object.defineProperty(globalThis,"savannaInspection",{
        configurable:true,get:()=>sample,set(next){
          sample=next;
          if(savannaState.page!==1)return;
          const bodies={};
          for(const a of next.game.animals)
            bodies[`animal-${a.id}`]={pos:a.pos,visible:a.health>0 || a.corpse>0,alive:a.health>0};
          bodies.sena={pos:next.game.pride.pos,visible:true};
          next.game.pride.companions.forEach((a,i)=>bodies[`companion-${i}`]={pos:a.pos,visible:true});
          next.game.narrative.actors.forEach((a,i)=>bodies[`field-${i}`]={pos:a.pos,visible:true});
          if(next.game.wild.rescue_lioness)bodies.stranger={pos:next.game.wild.rescue_lioness.pos,visible:true,alive:true};
          const trace=motion, player=next.game.player.pos;
          for(const [id,a] of Object.entries(bodies)){
            const b=trace.before[id];
            if(b?.visible && a.visible
              && (Math.hypot(a.pos.x-player.x,a.pos.z-player.z)<=66
                || Math.hypot(b.pos.x-player.x,b.pos.z-player.z)<=66)){
              const step=Math.hypot(a.pos.x-b.pos.x,a.pos.z-b.pos.z);
              trace.maximumStep=Math.max(trace.maximumStep,step);
              // A published sample can cover a few fixed updates, and crowding
              // resolves overlaps a body width at a time. Relocations in this
              // game are tens of metres, so this bound still catches them.
              if(step>2)trace.jumps.push({id,step});
            } else if(!b && a.alive && Math.hypot(a.pos.x-player.x,a.pos.z-player.z)<55){
              trace.births.push(id);
            }
          }
          for(const [id,b] of Object.entries(trace.before))
            if(!bodies[id] && b.alive && Math.hypot(b.pos.x-player.x,b.pos.z-player.z)<55)
              trace.disappearances.push(id);
          trace.before=bodies;trace.frames++;
        },
      });
      const initial={...savannaInspection};
      savannaInspection=initial;
      motion.births=[];
    });
    check("staged game starts",(await inspect()).page===1);
  }
  await page.goto(`${url}/?scene=pride&playtest=1`);await ready();
  const seed=structuredClone((await inspect()).game);
  for(const [name,chapter,pos] of [
    ["ambush-entry",4,{x:-30,z:-7}],
    ["mother-escort",7,{x:63,z:-27}],
    ["pride-gathering",8,{x:18,z:27}],
    ["elephant-exodus",11,{x:-35,z:27}],
    ["cub-homecoming",23,{x:63,z:-27}],
    ["animal-crowding",24,{x:0,z:-25}],
  ].filter(([name])=>!process.env.SAVANNA_CONTINUITY_SCENE || name===process.env.SAVANNA_CONTINUITY_SCENE)){
    const game=structuredClone(seed);
    game.chapter=chapter;game.story.chapter=999;
    game.campaign.screenplay=2;game.campaign.scenes_seen=32767;
    game.campaign.food_missions_done=7;game.campaign.food_mission=null;
    game.campaign.nara_joined=chapter!==7;
    game.campaign.sisters_joined=chapter>=14;
    game.pride.recruited=true;game.pride.cub=true;game.pride.stores=60;
    game.player.pos=pos;game.player.hunger=100;game.player.invulnerable=20;
    game.wild.next_event=600;game.wild.raid_checked=true;
    game.wild.dens_seen=[true,true,true];game.wild.secured=[true,true,true];
    if(chapter===24){
      const animal=game.animals[0];
      game.animals=Array.from({length:8},(_,i)=>({...structuredClone(animal),id:i,
        species:i%2?"Buffalo":"Hyena",health:i%2?180:96,
        pos:{x:i*0.05,z:-25},home:{x:0,z:-25},alert:0}));
    }
    await load(game);
    await frames(150);
    await page.evaluate(()=>pad.axes=[0.5,0,0.4,0]);
    await frames(30);await page.evaluate(()=>pad.axes=[0,0,0,0]);
    await frames(30);
    const trace=await page.evaluate(()=>motion);
    await writeFile(resolve(output,`${name}-trace.json`),JSON.stringify(trace,null,2));
    check(`${name}: visible frames stay continuous`,trace.frames>100 && !trace.jumps.length);
    check(`${name}: live animals enter outside view`,!trace.births.length);
    check(`${name}: visible live animals keep their identities`,!trace.disappearances.length);
    const gl=await page.locator("canvas").evaluate(c=>(c.getContext("webgl2")??c.getContext("webgl")).getError());
    check(`${name}: WebGL submits the scene`,gl===0);
    traces.push({name,...trace,before:undefined});
    await page.locator("canvas").screenshot({path:resolve(output,`${name}.png`)});
  }
  check("no browser runtime errors",!errors.length);
  await writeFile(resolve(output,"checks.json"),JSON.stringify({checks,traces,errors},null,2));
  console.log(JSON.stringify({checks:checks.length,traces},null,2));
  await context.close();
}finally{await browser.close();await new Promise(r=>server.close(r));}
