import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";

export async function testLedges(browser, url, output) {
  const checks = [], flights = [];
  for (const [name, start, direction, yaw] of [
    ["west", {x:-1.8,z:18.5}, [-1,0], -Math.PI/2],
    ["north", {x:0,z:19.6}, [0,1], 0],
  ]) {
    const context = await browser.newContext({viewport:{width:640,height:480},locale:"zh-CN"});
    await context.addInitScript(() => {
      window.testPad = {axes:[0,0,0,0],buttons:[]};
      Object.defineProperty(navigator,"getGamepads",{value:()=>[{
        id:"Ledge jump regression",index:0,mapping:"standard",connected:true,
        timestamp:performance.now(),axes:testPad.axes,
        buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
          touched:false,value:+testPad.buttons.includes(i)})),
      }]});
    });
    const page = await context.newPage(), errors = [];
    let frame;
    page.on("pageerror", e=>errors.push(e.message));
    const ready=async()=>{
      frame=await (await page.locator("iframe").contentFrame().locator("canvas").elementHandle()).ownerFrame();
      await frame.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12,null,{timeout:60000});
    };
    const inspect=()=>frame.evaluate(()=>({...savannaState,...savannaInspection}));
    const input=(axes=[0,0,0,0],buttons=[])=>page.evaluate(({axes,buttons})=>Object.assign(testPad,{axes,buttons}),{axes,buttons});
    async function frames(n=2) {
      const s=await inspect();
      await frame.waitForFunction(goal=>savannaState.frame>=goal,s.frame+n,{timeout:30000});
    }
    async function tap(b) {
      await input(undefined,[b]); await frames(2); await input(); await frames(2);
    }
    const check=(label,pass,detail)=>{
      assert.ok(pass,`${name}: ${label}: ${JSON.stringify(detail)}`);
      checks.push({name:`${name}: ${label}`,pass:true,detail});
    };
    const shot=label=>frame.locator("canvas").screenshot({path:resolve(output,`ledge-${name}-${label}.png`)});
    try {
      await page.goto(`${url}/host.html?scene=pride&playtest=1`); await ready();
      const game=(await inspect()).game;
      game.chapter=8; game.story.chapter=8;
      game.campaign.scenes_seen=32767;
      game.player.pos=start; game.player.yaw=yaw;
      game.player.health=100; game.player.hunger=100;
      game.player.jump=0; game.player.jump_v=0; game.player.ledge_jump=false;
      game.wild.safe_for=[600,600,600];
      await frame.evaluate(({game,yaw})=>gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({schema:2,settings:{zh:true},game,view:{yaw,pitch:.36}})),{game,yaw});
      await frames(3);
      await page.goto(`${url}/host.html?playtest=1`); await ready();
      await tap(1);
      let s=await inspect();
      check("renders at handheld resolution",await frame.locator("canvas").evaluate(c=>c.width===640&&c.height===480));
      check("starts supported on the summit",s.page===1 && s.body_clear && s.camp_rock_height!==null,
        {page:s.page,position:[s.x,s.z],height:s.ground_height});
      await shot("start");
      const camera=s.camera, cp=camera.position, ct=camera.target;
      const len=Math.hypot(ct[0]-cp[0],ct[2]-cp[2]);
      const f=[(ct[0]-cp[0])/len,(ct[2]-cp[2])/len],r=[-f[1],f[0]];
      const axes=[direction[0]*r[0]+direction[1]*r[1],-(direction[0]*f[0]+direction[1]*f[1]),0,0];
      await input(axes,[0]); await frames(2); await input();
      s=await inspect();
      check("forward + B prepares on the summit",s.game.player.ledge_jump
        && (s.game.player.jump_prepare>0 || s.game.player.jump>0));
      const samples=[{time:s.time,x:s.x,z:s.z,feet:s.ground_height+s.game.player.jump}];
      let fell=false, airborneShot=false;
      for(let i=0;i<90 && s.game.player.ledge_jump;i++){
        await frames(2); s=await inspect();
        samples.push({time:s.time,x:s.x,z:s.z,feet:s.ground_height+s.game.player.jump});
        if(s.ground_height+s.game.player.jump < samples[0].feet-.5){
          fell=true;
          if(s.game.player.jump>0 && !airborneShot){await shot("fall");airborneShot=true;}
        }
      }
      check("descends from the summit toward the sloped ground",fell,{position:[s.x,s.z],jump:s.game.player.jump});
      check("lands with planted body and landing recovery",!s.game.player.ledge_jump
        && s.game.player.jump===0 && s.body_clear,{player:s.game.player});
      check("landing reaches the lower slope",samples.at(-1).feet<samples[0].feet-2.5,samples);
      check("altitude changes continuously",samples.every((v,i)=>i===0
        || Math.abs(v.feet-samples[i-1].feet)<Math.max(.8,(v.time-samples[i-1].time)*20)),samples);
      check("health is preserved",s.game.player.health===100);
      await frames(12); s=await inspect(); await shot("land");
      check("camera settles at landing height",Math.abs(s.camera.target[1]-s.ground_height-1.1)<.35 && s.camera_clear,s.camera);
      await tap(9); s=await inspect();
      const saved=await page.evaluate(()=>JSON.parse(window.saved["savanna.journey"]));
      check("pause saves the landed position",s.page===2 && Math.hypot(saved.game.player.pos.x-s.x,saved.game.player.pos.z-s.z)<.01);
      check("no browser errors",errors.length===0,errors);
      flights.push({name,samples});
    } finally {
      await context.close();
    }
  }
  const report={mode:"ledge-jump",status:"passed",checks,flights};
  await writeFile(resolve(output,"ledge-checks.json"),JSON.stringify(report,null,2));
  return report;
}
