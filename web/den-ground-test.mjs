import {chromium} from "playwright";
import {serve} from "./server.mjs";
import assert from "node:assert/strict";
import {mkdir,writeFile} from "node:fs/promises";
import {resolve} from "node:path";

const output=resolve(process.env.SAVANNA_TEST_OUTPUT || "previews");
await mkdir(output,{recursive:true});
const server=await serve(),url=`http://127.0.0.1:${server.address().port}`;
const browser=await chromium.launch({headless:true,args:["--enable-unsafe-swiftshader"]});
const checks=[],errors=[];
const captureOnly=process.argv.includes("--capture-only");
const selected=process.argv.find(a=>a.startsWith("--den="))?.split("=")[1];
try{
  const context=await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(()=>{
    window.testPad={axes:[0,0,0,0],buttons:[]};
    Object.defineProperty(navigator,"getGamepads",{value:()=>[{
      id:"Den ground verification",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:testPad.axes,
      buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
        touched:false,value:+testPad.buttons.includes(i)})),
    }]});
  });
  const page=await context.newPage();
  page.on("pageerror",e=>errors.push(e.message));
  page.on("console",m=>{if(m.type()==="error")errors.push(m.text());});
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
  const tap=async b=>{await input(undefined,[b]);await frames(2);await input();await frames(3);};
  const shot=name=>frame.locator("canvas").screenshot({path:resolve(output,`${name}.png`)});
  await page.goto(`${url}/host.html?scene=outpost&playtest=1`);await ready();
  const seed=(await inspect()).game;
  for(const [index,[x,z]] of [[-68,44],[60,70],[-36,68]].entries()){
    if(selected!==undefined && index!==Number(selected))continue;
    const game=structuredClone(seed);
    const yaw=index===2?0:Math.PI;
    game.player.pos={x,z:z+(index===2?-6:6)};
    game.player.yaw=yaw;
    game.player.health=game.player.hunger=100;
    game.animals=[];
    game.wild.safe_for=[600,600,600];
    game.wild.secured=[false,false,false];
    game.wild.dens_seen=[true,true,true];
    game.campaign.scenes_seen=32767;
    game.campaign.intro_seen=0xffffffff;
    game.notices=[];
    await frame.evaluate(({game,yaw})=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,settings:{zh:true},game,view:{yaw,pitch:.6}})),{game,yaw});
    await frames(4);
    await page.goto(`${url}/host.html?playtest=1`);await ready();await tap(1);
    let s=await inspect();
    assert.equal(s.page,1);
    assert.equal(s.game.wild.secured[index],false);
    await shot(`den-ground-${index}`);
    if(captureOnly)continue;
    const start=s;
    await input([0,-1,0,0]);await frames(30);await input();await frames(3);
    s=await inspect();
    assert.ok(Math.hypot(s.x-start.x,s.z-start.z)>1,"walk onto the den floor");
    assert.ok(s.game.player.health>=start.game.player.health,"no damage while crossing the floor");
    assert.ok(s.interaction.includes("宣示"),`den ${index}: ${s.interaction}`);
    await tap(2);s=await inspect();
    assert.equal(s.game.wild.secured[index],true,"Y secures the den");
    await shot(`den-ground-${index}-secured`);
    await tap(8);await tap(1);await shot(`den-ground-${index}-map`);await tap(8);
    await page.reload();await ready();await tap(1);s=await inspect();
    assert.equal(s.game.wild.secured[index],true,"secured state persists");
    const gl=await frame.locator("canvas").evaluate(c=>(c.getContext("webgl2")??c.getContext("webgl")).getError());
    assert.equal(gl,0);
    checks.push({index,position:[x,z],walked:Math.hypot(s.x-start.x,s.z-start.z),
      declared:true,persisted:true,webgl:gl});
  }
  assert.deepEqual(errors,[]);
  if(!captureOnly)await writeFile(resolve(output,"den-ground-checks.json"),JSON.stringify({checks,errors},null,2)+"\n");
  console.log(JSON.stringify({checks,errors},null,2));
}finally{
  await browser.close();server.close();
}
