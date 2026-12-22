import assert from "node:assert/strict";
import { writeFile } from "node:fs/promises";
import { resolve } from "node:path";

export async function testControllers(browser, url, output, {probe=false}={}) {
  const reports = [];
  for (const hosted of [false,true]) {
    const context = await browser.newContext({viewport:{width:640,height:480},locale:"zh-CN"});
    await context.addInitScript(() => {
      window.testPad = {axes:[0,0,0,0],buttons:[]};
      Object.defineProperty(navigator,"getGamepads",{value:() => [{
        id:"Screenplay regression controller",index:0,mapping:"standard",connected:true,
        timestamp:performance.now(),axes:testPad.axes,
        buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
          touched:false,value:+testPad.buttons.includes(i)})),
      }]});
    });
    const page = await context.newPage(), checks = [], errors = [];
    page.on("pageerror",e=>errors.push(e.message));
    await page.goto(`${url}/${hosted?"host.html":""}?playtest=1`);
    const frame = hosted
      ? await (await page.locator("iframe").contentFrame().locator("canvas").elementHandle()).ownerFrame()
      : page.mainFrame();
    await frame.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
    const inspect=()=>frame.evaluate(()=>({...savannaState,...savannaInspection}));
    const check=(name,pass,detail)=>{
      assert.ok(pass,`${name}: ${JSON.stringify(detail)}`);
      checks.push({name,pass});
    };
    async function frames(n=4) {
      const start=(await inspect()).frame;
      await frame.waitForFunction(n=>savannaState.frame>=n,start+n,{timeout:120000});
    }
    async function input(axes=[0,0,0,0],buttons=[]) {
      await page.evaluate(({axes,buttons})=>Object.assign(testPad,{axes,buttons}),{axes,buttons});
    }
    async function hold(axes,buttons=[],n=10) {
      const before=await inspect();
      await input(axes,buttons); await frames(n);
      const during=await inspect();
      await input(); await frames(3);
      return {before,during,after:await inspect()};
    }
    const tap=button=>hold([0,0,0,0],[button],3);
    function basis(s) {
      const p=s.camera.position,t=s.camera.target;
      const length=Math.hypot(t[0]-p[0],t[2]-p[2]);
      const forward=[(t[0]-p[0])/length,(t[2]-p[2])/length];
      return {forward,right:[-forward[1],forward[0]]};
    }
    function steer(s,p) {
      const dx=p.x-s.x,dz=p.z-s.z,l=Math.max(0.01,Math.hypot(dx,dz));
      const {forward,right}=basis(s);
      return [(dx*right[0]+dz*right[1])/l,-(dx*forward[0]+dz*forward[1])/l,0,0];
    }
    const distance=(s,p)=>Math.hypot(s.x-p.x,s.z-p.z);
    async function walkTo(p,tolerance=1.4,buttons=[]) {
      let s=await inspect();
      for(let i=0;i<300 && s.page===1 && distance(s,p)>tolerance;i++){
        await input(steer(s,p),buttons); await frames(6); s=await inspect();
      }
      await input(); await frames();
      check("controller reaches waypoint",distance(s,p)<=tolerance,{p,position:[s.x,s.z],page:s.page});
    }
    try {
      await tap(1);
      check("fresh game begins with the playable hunt",(await inspect()).page===1);
      // The cutscene advances in simulation time. A software renderer can
      // take longer than the default Playwright timeout to draw its frames.
      await frame.waitForFunction(() => savannaInspection.opening_elapsed === null,
        null,{timeout:120000});
      for(const [name,axes,direction] of [
        ["right",[1,0,0,0],[1,0]],["left",[-1,0,0,0],[-1,0]],
        ["forward",[0,-1,0,0],[0,1]],["back",[0,1,0,0],[0,-1]],
      ]){
        const {before,during}=await hold(axes);
        const {right,forward}=basis(before),dx=during.x-before.x,dz=during.z-before.z;
        check(`left stick ${name}`,dx*(right[0]*direction[0]+forward[0]*direction[1])
          +dz*(right[1]*direction[0]+forward[1]*direction[1])>0.15);
      }
      const full=(await hold([1,0,0,0])).during.game.player.speed;
      const half=(await hold([0.6,0,0,0])).during.game.player.speed;
      check("half deflection gives half movement speed",half/full>0.4 && half/full<0.6);
      let sample=await hold([0.1,0.1,0,0]);
      check("deadzone keeps the lion still",distance(sample.before,sample.during)<0.02);
      sample=await hold([0,0,1,0]);
      check("right stick turns right",sample.during.camera.yaw<sample.before.camera.yaw);
      sample=await hold([0,0,-1,0]);
      check("right stick turns left",sample.during.camera.yaw>sample.before.camera.yaw);
      sample=await hold([0,0,0,-1]);
      check("right stick looks up",sample.during.camera.pitch<sample.before.camera.pitch);
      sample=await hold([0,0,0,1]);
      check("right stick looks down",sample.during.camera.pitch>sample.before.camera.pitch);
      sample=await hold([1,0,0,0],[6]);
      check("L2 stalks",sample.during.game.player.stalking && sample.during.game.player.speed<2.2);
      sample=await hold([-1,0,0,0],[7]);
      check("R2 sprints",sample.during.game.player.speed>6);
      sample=await tap(0);
      check("B alone starts a grounded back dodge",sample.during.game.player.dodge_remaining>0
        && sample.during.game.player.jump===0 && sample.during.game.player.jump_prepare===0);
      await frames(50);
      // B is classified against the lion head direction, so first align the
      // head with the camera forward axis using the forward stick.
      const headingDelta=s=>Math.atan2(
        Math.sin(s.game.player.yaw-s.camera.yaw),
        Math.cos(s.game.player.yaw-s.camera.yaw));
      for(let i=0;i<40 && Math.abs(headingDelta(await inspect()))>0.12;i++){
        await input([0,-1,0,0]); await frames(4);
      }
      await input(); await frames(4);
      sample=await hold([0,1,0,0],[0],3);
      check("camera-back + B stays a grounded dodge with the head facing forward",
        sample.during.game.player.dodge_remaining>0 && sample.during.game.player.jump===0,
        {headingDelta:headingDelta(sample.during)});
      await frames(40);
      sample=await hold([0,-1,0,0],[0],3);
      check("forward + B starts dedicated jump preparation",
        sample.during.game.player.jump_prepare>0 || sample.during.game.player.jump>0,
        {headingDelta:headingDelta(sample.during)});
      check("jump does not grant dodge protection",sample.during.game.player.evade===0);
      await frames(70);
      check("jump lands",(await inspect()).game.player.jump===0);
      sample=await tap(2);
      check("Y roars",sample.during.game.stats.roars===sample.before.game.stats.roars+1);
      const camera=(await inspect()).camera;
      await tap(9); const paused=await inspect(); await frames(12);
      check("Start pauses the world",paused.page===2 && (await inspect()).time===paused.time);
      await tap(9);
      check("Start resumes with the same view",Math.abs((await inspect()).camera.yaw-camera.yaw)<0.001);
      await tap(8); check("journal opens",(await inspect()).page===3);
      await tap(0); check("journal closes with the same view",
        (await inspect()).page===1 && Math.abs((await inspect()).camera.yaw-camera.yaw)<0.001);
      await frame.locator("canvas").screenshot({path:resolve(output,`${hosted?"hosted":"standalone"}-controls.png`)});
      if(!hosted && !probe){
        await walkTo({x:-7,z:-6},1.5,[6]);
        let startled=false, closest=Infinity;
        for(let i=0;i<260;i++){
          const s=await inspect(),prey=s.game.animals.find(a=>a.id===0);
          if(prey.health===0)break;
          startled ||= prey.alert>0;
          const gap=distance(s,prey.pos);
          closest=Math.min(closest,gap);
          await input(steer(s,prey.pos),gap<3.65?[1]:[]);
          await frames(4);
        }
        await input();
        await frame.waitForFunction(()=>savannaInspection.game.player.attack===0);
        let s=await inspect(),prey=s.game.animals.find(a=>a.id===0);
        check("startled opening gazelle caught without sprinting",startled && prey.health===0,
          {startled,closest,player:[s.x,s.z],prey:prey.pos,health:prey.health});
        await walkTo(prey.pos,2.4); await tap(3);
        s=await inspect();
        check("collecting does not skip the opening",s.chapter===0 && s.game.pride.stores===1);
        await frames(10); await tap(3); s=await inspect();
        check("eating uses the same reserve",s.chapter===0 && s.game.pride.stores===0
          && s.food_today.player_meals===1);
        await walkTo({x:0,z:8},6);
        await frame.waitForFunction(()=>savannaState.page===7);
        s=await inspect();
        check("returning opens the completed opening scene",s.chapter===1 && s.story[0]===0);
        await tap(0);
        check("skipping scene returns to the next task",(await inspect()).page===1);
      }
      check("no runtime errors",errors.length===0,errors);
      reports.push({mode:hosted?"sandboxed gamepad":"standalone gamepad",checks});
    }finally{await context.close();}
  }
  await writeFile(resolve(output,"controls-report.json"),JSON.stringify(reports,null,2)+"\n");
  return reports;
}
