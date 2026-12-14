import assert from "node:assert/strict";
import {writeFile} from "node:fs/promises";
import {resolve} from "node:path";

export async function testSlope(browser,url,output) {
  const context=await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(()=>{
    window.testPad={axes:[0,0,0,0],buttons:[]};
    Object.defineProperty(navigator,"getGamepads",{value:()=>[{
      id:"Camp slope controller",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:testPad.axes,
      buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
        touched:false,value:+testPad.buttons.includes(i)})),
    }]});
  });
  const page=await context.newPage(),checks=[],errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  let frame;
  const ready=async()=>{
    frame=await (await page.locator("iframe").contentFrame().locator("canvas").elementHandle()).ownerFrame();
    await frame.waitForFunction(()=>globalThis.savannaInspection&&savannaState.frame>12,null,{timeout:60000});
  };
  const inspect=()=>frame.evaluate(()=>({...savannaState,...savannaInspection}));
  const input=(axes=[0,0,0,0],buttons=[])=>page.evaluate(
    ({axes,buttons})=>Object.assign(testPad,{axes,buttons}),{axes,buttons});
  const frames=async n=>{
    const start=(await inspect()).frame;
    await frame.waitForFunction(goal=>savannaState.frame>=goal,start+n,{timeout:30000});
  };
  const tap=async b=>{
    await input(undefined,[b]);await frames(2);const during=await inspect();
    await input();await frames(2);return during;
  };
  const check=(name,pass,detail)=>{
    assert.ok(pass,`${name}: ${JSON.stringify(detail)}`);
    checks.push({name,pass:true,detail});
  };
  const shot=name=>frame.locator("canvas").screenshot({path:resolve(output,`${name}.png`)});
  const axesFor=(s,dx,dz)=>{
    const p=s.camera.position,t=s.camera.target,n=Math.hypot(t[0]-p[0],t[2]-p[2]);
    const f=[(t[0]-p[0])/n,(t[2]-p[2])/n],r=[-f[1],f[0]],d=Math.hypot(dx,dz);
    return [(dx*r[0]+dz*r[1])/d,-(dx*f[0]+dz*f[1])/d,0,0];
  };
  const walk=async target=>{
    for(let i=0;i<180;i++){
      const s=await inspect(),dx=target[0]-s.x,dz=target[1]-s.z,d=Math.hypot(dx,dz);
      if(d<.22){await input();await frames(3);return inspect();}
      const axes=axesFor(s,dx,dz),strength=Math.min(1,d/.6);
      await input(axes.map((v,j)=>j<2?v*strength:v));await frames(3);
    }
    throw Error(`Slope route stopped toward ${target}: ${JSON.stringify(await inspect())}`);
  };
  try{
    await page.goto(`${url}/host.html?scene=pride&playtest=1`);await ready();
    const game=(await inspect()).game;
    game.chapter=8;game.story.chapter=8;game.campaign.scenes_seen=32767;
    game.player.pos={x:5.2,z:5.5};game.player.yaw=0;
    game.player.health=100;game.player.hunger=100;
    game.player.jump=0;game.player.jump_v=0;game.player.ledge_jump=false;
    game.wild.safe_for=[600,600,600];
    await frame.evaluate(game=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,settings:{zh:true},game,view:{yaw:0,pitch:.38}})),game);
    await frames(4);
    await page.goto(`${url}/host.html?playtest=1`);await ready();await tap(1);
    let s=await inspect(),base=s.ground_height;
    check("continues the seeded camp journey",Math.hypot(s.x-5.2,s.z-5.5)<.5);
    check("renders at 640x480",await frame.locator("canvas").evaluate(c=>c.width===640&&c.height===480));
    await shot("camp-slope-start");
    s=await walk([5.2,18.5]);
    check("walks continuously up the flank without jumping",s.ground_height>base+4
      &&s.game.stats.dodges===0&&s.body_clear,{height:s.ground_height,position:[s.x,s.z]});
    await shot("camp-slope-ascent");
    s=await walk([0,18.5]);
    check("stands on the summit",s.ground_height>base+4.2&&s.body_clear&&s.camera_clear,
      {base,height:s.ground_height,body:s.body_clear,camera:s.camera_clear});
    await shot("camp-slope-summit");
    await input([0,0,.5,0]);await frames(20);await input();await frames(3);
    s=await inspect();
    check("looking around preserves support",s.body_clear&&s.camera_clear);
    const takeoff=s.ground_height;
    const beforeJump=s.game.stats.dodges;
    const duringJump=await tap(0);
    check("B performs one summit jump",duringJump.game.stats.dodges===beforeJump+1,
      {before:beforeJump,after:duringJump.game.stats.dodges});
    await frame.waitForFunction(()=>!savannaInspection.game.player.ledge_jump,null,{timeout:15000});
    s=await inspect();
    check("lands on the summit",s.game.player.jump===0&&s.body_clear
      &&s.camp_rock_height!==null&&s.ground_height>takeoff-.6,
      {takeoff,height:s.ground_height,body:s.body_clear,player:s.game.player});
    await walk([5.2,18.5]);
    s=await walk([5.2,5.5]);
    check("walks back down to ground",Math.abs(s.ground_height-base)<.15&&s.body_clear);
    check("the trip preserves health",s.game.player.health===100);
    await shot("camp-slope-return");
    await page.goto(`${url}/host.html?scene=camp-slope&zh=1&photo=1&playtest=1`);await ready();
    await shot("camp-slope");
    check("no browser errors",errors.length===0,errors);
    await writeFile(resolve(output,"slope-checks.json"),JSON.stringify({status:"passed",checks},null,2));
    return {scene:"continuous camp slope",checks};
  }finally{await context.close();}
}
