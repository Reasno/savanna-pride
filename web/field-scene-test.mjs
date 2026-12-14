import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testFieldScenes(browser,url,output){
  const context=await browser.newContext({viewport:{width:640,height:480}});
  const page=await context.newPage(),checks=[],errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  const ready=()=>page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
  const inspect=()=>page.evaluate(()=>({...savannaState,...savannaInspection}));
  const check=(name,pass)=>{assert.ok(pass,name);checks.push(name);};
  async function frames(n=4){
    const start=(await inspect()).frame;
    await page.waitForFunction(n=>savannaState.frame>=n,start+n);
  }
  async function tap(key){
    await page.keyboard.down(key);await frames();
    await page.keyboard.up(key);await frames();
  }
  async function load(game){
    await page.goto(`${url}/?scene=pride&playtest=1`);await ready();
    await page.evaluate(game=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh:true}})),game);
    await page.goto(`${url}/?playtest=1`);await ready();
    await page.locator("canvas").click();await tap("Enter");
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
    check("staged chapter enters gameplay",(await inspect()).page===1);
  }
  try{
    await page.goto(`${url}/?playtest=1`);await ready();
    const seed=structuredClone((await inspect()).game);
    const sites=[[2,{x:30,z:-12},"Keeper",2],[6,{x:55,z:-26},"Nara",1],
      [7,{x:65,z:-26},"Nara",1],[14,{x:42,z:20},"Imani",1]];
    for(const [chapter,pos,role,cubs] of sites){
      const game=structuredClone(seed);
      game.chapter=chapter;game.story.chapter=999;
      game.campaign.screenplay=1;game.campaign.scenes_seen=32767;
      game.player.pos=pos;game.player.hunger=100;game.pride.stores=5;
      game.pride.recruited=chapter>=3;game.pride.cub=chapter>=6;
      game.campaign.nara_joined=chapter>=8;
      game.wild.next_event=600;game.wild.raid_checked=true;
      await load(game);
      const s=await inspect();
      check(`chapter ${chapter+1}: ${role} exists`,s.field_actors.some(a=>a.role===role));
      check(`chapter ${chapter+1}: cub count`,s.field_actors.filter(a=>a.role==="Cub").length===3);
      check("performers are separate from damageable animals",
        s.field_actors.every(a=>!s.game.animals.some(b=>b.pos.x===a.pos.x && b.pos.z===a.pos.z)));
      const gl=await page.locator("canvas").evaluate(c=>(c.getContext("webgl2")??c.getContext("webgl")).getError());
      check("field geometry renders",gl===0);
      await page.locator("canvas").screenshot({path:resolve(output,`screenplay-field-${chapter+1}.png`)});
    }
    for(const pact of ["Shared","Separate"]){
      const game=structuredClone(seed);
      game.chapter=22;game.story.chapter=999;
      game.campaign.screenplay=1;game.campaign.scenes_seen=32767;game.campaign.pact=pact;
      game.pride.recruited=true;game.pride.cub=true;game.campaign.nara_joined=true;
      game.pride.stores=12;game.player.hunger=100;game.player.pos={x:0,z:8};
      game.wild.next_event=600;game.wild.raid_checked=true;
      await load(game);
      let s=await inspect(),initial=s.field_actors.find(a=>a.role==="Nara").pos;
      await frames(40);s=await inspect();
      check(`${pact}: Nara waits for distant player`,
        Math.hypot(initial.x-s.game.campaign.guide.x,initial.z-s.game.campaign.guide.z)<0.001);
      game.player.pos={x:-38,z:-67};
      game.pride.companions[0].pos={x:-41,z:-67};
      await load(game);
      s=await inspect();initial=s.field_actors.find(a=>a.role==="Nara").pos;
      await frames(50);s=await inspect();
      check(`${pact}: Nara guides on physical terrain`,
        Math.hypot(initial.x-s.game.campaign.guide.x,initial.z-s.game.campaign.guide.z)>0.3);
      check(`${pact}: guide and objective remain visible`,!!s.objective);
    }
    check("no runtime errors",errors.length===0);
    return {mode:"screenplay field actors",checks};
  }finally{await context.close();}
}
