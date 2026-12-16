import { chromium } from "playwright";
import { serve } from "./server.mjs";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import assert from "node:assert/strict";

const output = process.env.SAVANNA_WILDLIFE_OUTPUT || "/tmp/savanna-rare-gameplay";
await mkdir(output, { recursive:true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({headless:true,
  executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE,
  args:["--enable-unsafe-swiftshader"]});
const results = [], errors = [];
try {
  for (const species of ["Giraffe", "Elephant"]) {
    for (const group of [false,true]) {
    const context = await browser.newContext({viewport:{width:640,height:480}});
    await context.addInitScript(() => {
      window.testPad = {buttons:[]};
      Object.defineProperty(navigator,"getGamepads",{value:()=>[{
        id:"Rare wildlife controller",index:0,mapping:"standard",connected:true,
        timestamp:performance.now(),axes:[0,0,0,0],
        buttons:Array.from({length:17},(_,i)=>({pressed:testPad.buttons.includes(i),
          touched:testPad.buttons.includes(i),value:testPad.buttons.includes(i)?1:0})),
      }]});
    });
    const page = await context.newPage();
    page.on("pageerror",e=>errors.push(e.message));
    const ready = () => page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12,null,{timeout:60000});
    const size = async () => {
      await page.evaluate(()=>{
        document.documentElement.classList.add("hosted");
        window.dispatchEvent(new Event("resize"));
      });
      await page.waitForFunction(()=>document.querySelector("canvas").width===640
        && document.querySelector("canvas").height===480);
    };
    const inspect = () => page.evaluate(()=>({...savannaState,...savannaInspection}));
    const frames = async n => {
      const start = (await inspect()).frame;
      await page.waitForFunction(target=>savannaState.frame>=target,start+n,{timeout:60000});
    };
    const buttons = b => page.evaluate(b=>{testPad.buttons=b;},b);
    await page.goto(`${url}/?playtest=1&scene=wildlife-${species.toLowerCase()}&zh=1`);
    await ready();
    await size();
    const initial = (await inspect()).game;
    assert.equal(initial.animals.length,1);
    assert.equal(initial.animals[0].species,species);
    await page.locator("canvas").screenshot({path:resolve(output,`${species.toLowerCase()}-scene.png`)});
      const game = structuredClone(initial);
      // Exercise free hunting: at the spring-drinking chapter the companions
      // have an active story destination even when assigned to hunt.
      game.chapter=game.story.chapter=24;
      game.boss_dead=true;
      game.campaign.screenplay=2;
      game.campaign.outline=1;
      game.campaign.scenes_seen=(1<<17)-1;
      game.wild.safe_for=[600,600,600];
      game.player.yaw=0;
      game.player.attack=0;
      game.player.bite_origin=null;
      game.player.hunger=100;
      game.animals[0].health--;
      game.animals[0].alert=6;
      game.pride.command=group?"Hunt":"Idle";
      game.pride.recruited=group;
      game.pride.home_duties=group?["Hunt","Hunt","Hunt"]:["Idle","Idle","Idle"];
      // A lioness who has not joined keeps her old duty, so the group case
      // must field the hunters it assigns.
      game.campaign.nara_joined=group;
      game.campaign.sisters_joined=group;
      game.pride.companions.forEach((c,i)=>Object.assign(c,{
        pos:{x:(i+1)*2,z:-37},health:120,cooldown:0,
      }));
      await page.evaluate(game=>{
        gizletInput.storage.setItem("savanna.journey",JSON.stringify({schema:2,settings:{zh:true},game}));
      },game);
      await page.goto(`${url}/?playtest=1`);
      await ready();
      await size();
      await page.locator("canvas").click();
      await buttons([1]);
      await frames(3);
      await buttons([]);
      await frames(3);
      assert.equal((await inspect()).page,1);
      await buttons([1]);
      await frames(170);
      await buttons([]);
      const state=await inspect();
      const prey=state.game.animals[0];
      assert.ok(prey.health<game.animals[0].health,`${species} can be bitten`);
      if (group) {
        assert.ok(prey.sena_hit,`${species} records hunter assistance`);
        assert.ok(state.game.pride.companions.some(c=>c.health<120),`${species} hunters participate and face danger`);
      } else {
        assert.ok(state.game.player.health<100,`${species} heavy strike threatens the lone player`);
        assert.equal(prey.sena_hit,false);
      }
      await page.locator("canvas").screenshot({path:resolve(output,`${species.toLowerCase()}-${group?"group":"solo"}.png`)});
      results.push({species,group,playerHealth:state.game.player.health,preyHealth:prey.health,assisted:prey.sena_hit});
    await context.close();
    }
  }
  assert.deepEqual(errors,[]);
  await writeFile(resolve(output,"report.json"),JSON.stringify({status:"passed",results,errors},null,2)+"\n");
  console.log(JSON.stringify({status:"passed",results,errors},null,2));
} finally {
  await browser.close();
  server.close();
}
