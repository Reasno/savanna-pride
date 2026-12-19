import assert from "node:assert/strict";
import { chromium } from "playwright";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { serve } from "./server.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/choices";
await mkdir(output, {recursive:true});
const server = await serve();
const browser = await chromium.launch({headless:true,
  executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE || undefined,
  args:["--enable-unsafe-swiftshader"]});
const checks = [], errors = [];
try {
  const context = await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(() => {
    window.testPad = {buttons:[],axes:[0,0,0,0]};
    window.testPadEnabled = true;
    Object.defineProperty(navigator,"getGamepads",{value:()=>testPadEnabled?[{
      id:"Story choice controller",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:testPad.axes,
      buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
        touched:false,value:+testPad.buttons.includes(i)})),
    }]:[]});
  });
  const page = await context.newPage();
  page.on("pageerror",e=>errors.push(e.message));
  const url = `http://127.0.0.1:${server.address().port}`;
  const inspect = () => page.evaluate(()=>({...savannaState,...savannaInspection}));
  const ready = () => page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
  async function tap(button) {
    const start = (await inspect()).frame;
    await page.evaluate(b=>testPad.buttons=[b],button);
    await page.waitForFunction(n=>savannaState.frame>=n,start+3);
    await page.evaluate(()=>testPad.buttons=[]);
    await page.waitForFunction(n=>savannaState.frame>=n,start+6);
  }
  async function axis(x,y,frames=6) {
    const start=(await inspect()).frame;
    await page.evaluate(({x,y})=>testPad.axes=[x,y,0,0],{x,y});
    await page.waitForFunction(n=>savannaState.frame>=n,start+frames);
    await page.evaluate(()=>testPad.axes=[0,0,0,0]);
    await page.waitForFunction(n=>savannaState.frame>=n,start+frames+3);
  }
  async function key(name) {
    await page.evaluate(()=>window.testPadEnabled=false);
    const start=(await inspect()).frame;
    await page.keyboard.down(name);
    await page.waitForFunction(n=>savannaState.frame>=n,start+3);
    await page.keyboard.up(name);
    await page.waitForFunction(n=>savannaState.frame>=n,start+6);
    await page.evaluate(()=>window.testPadEnabled=true);
  }
  async function load(game, zh) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game,zh})=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh},view:{yaw:0,pitch:0.4}})),{game,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await tap(1);
    await page.evaluate(()=>{
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(()=>document.querySelector("canvas").width===640);
  }
  await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
  const seed = structuredClone((await inspect()).game);
  for (const zh of [true,false]) {
    for (const [chapter,scene] of [[6,3],[11,13],[17,9]]) {
      const savedScene = chapter === 11 ? 15 : chapter === 17 ? 10 : 3;
      for (const choice of [0,1]) {
        const game = structuredClone(seed);
        game.chapter=chapter;game.story.chapter=999;
        Object.assign(game.campaign,{screenplay:2,scenes_seen:65535,steps:chapter===6?1:0,
          instinct:chapter===6?"Undecided":"Restraint",hunt_target:"Undecided",
          pact:"Undecided",food_missions_done:7,food_mission:null,
          nara_joined:chapter>=8,sisters_joined:chapter>=15});
        game.pride.recruited=true;game.pride.cub=true;game.pride.stores=18;
        game.player.pos=chapter===6?{x:65,z:-30}:{x:0,z:8};
        game.player.hunger=100;game.player.stamina=100;game.animals=[];
        game.wild.next_event=600;game.wild.raid_checked=true;game.wild.secured=[true,true,true];
        // Ravine saves retain the completed rescue step.
        if(chapter===6)game.story.chapter=6;
        await load(game,zh);
        let s=await inspect();
        assert.equal(s.page,7);assert.deepEqual(s.story,[scene,0]);
        const frozen=structuredClone(s.game);
        if(choice===0) {
          for(let i=0;i<3;i++){
            await tap(1);s=await inspect();assert.deepEqual(s.story,[scene,i+1]);
            assert.deepEqual(s.game,frozen);
          }
        } else {
          await tap(0);s=await inspect();assert.deepEqual(s.story,[scene,3]);
        }
        assert.equal(s.story_choice_active,true);
        await tap(0);assert.equal((await inspect()).story_choice_active,true);
        assert.deepEqual((await inspect()).game,frozen,"B must not decide or resume the world");
        for(const button of [12,13,14]) {
          await tap(button);assert.equal((await inspect()).choice,0);
        }
        await tap(15);assert.equal((await inspect()).choice,1);
        await tap(15);assert.equal((await inspect()).choice,1,"right edge must not wrap");
        for(const button of [12,13]) {
          await tap(button);assert.equal((await inspect()).choice,1);
        }
        await tap(14);assert.equal((await inspect()).choice,0);
        await axis(1,0,45);assert.equal((await inspect()).choice,1,"held stick must stay right");
        await axis(0,-1);assert.equal((await inspect()).choice,1);
        await axis(-1,0,45);assert.equal((await inspect()).choice,0,"held stick must stay left");
        await key("ArrowRight");assert.equal((await inspect()).choice,1);
        await key("ArrowUp");assert.equal((await inspect()).choice,1);
        await key("ArrowDown");assert.equal((await inspect()).choice,1);
        await key("ArrowLeft");assert.equal((await inspect()).choice,0);
        if(choice===1)await tap(15);
        assert.equal((await inspect()).choice,choice);
        await page.locator("canvas").screenshot({path:resolve(output,`choice-${chapter}-${choice}-${zh?"zh":"en"}.png`)});
        await tap(1);s=await inspect();assert.equal(s.page,1);
        const field=chapter===6?"instinct":chapter===11?"hunt_target":"pact";
        const value=chapter===6?(choice?"Threat":"Restraint"):chapter===11?(choice?"Giraffe":"Elephant"):(choice?"Separate":"Shared");
        assert.equal(s.game.campaign[field],value);
        assert.ok(s.game.campaign.scenes_seen&(1<<savedScene));
        if(chapter===11) {
          const prey=s.game.animals.filter(a=>a.id===118);
          assert.equal(prey.length,1);assert.equal(prey[0].species,value);
          assert.ok(s.chapter_goal.includes(zh?(choice?"长颈鹿":"大象"):value.toLowerCase()));
          const caught=structuredClone(s.game),a=caught.animals.find(a=>a.id===118);
          a.health=0;a.food=choice?6:8;a.corpse=180;a.windup=0;
          caught.player.pos={...a.pos};caught.pride.stores=s.food_capacity;
          await load(caught,zh);assert.equal((await inspect()).page,1);
          await tap(3);assert.equal((await inspect()).game.chapter,12);
        } else if(chapter===6 && choice===1) {
          await page.waitForFunction(()=>savannaInspection.game.chapter===7);
          assert.equal((await inspect()).game.pride.cub,false);
        }
        const saved=structuredClone((await inspect()).game);
        saved.campaign.scenes_seen=65535;
        await load(saved,zh);
        assert.equal((await inspect()).page,1,"selected routes must not reopen the decision");
        assert.equal((await inspect()).game.campaign[field],value);
        checks.push(`chapter ${chapter+1}, choice ${choice+1}, ${zh?"zh":"en"}: read/skip, horizontal D-pad/stick/keyboard, held edges, vertical ignored, confirm, save and reload`);
      }
    }
  }
  assert.deepEqual(errors,[]);
  await writeFile(resolve(output,"checks.json"),JSON.stringify({status:"passed",checks,errors},null,2)+"\n");
  console.log(JSON.stringify({status:"passed",checks,errors},null,2));
  await context.close();
} finally {await browser.close();server.close();}
