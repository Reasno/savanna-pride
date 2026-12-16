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
  async function load(game,view={yaw:0,pitch:0.4}){
    await page.goto(`${url}/?scene=pride&playtest=1`);await ready();
    await page.evaluate(({game,view})=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh:true},view})),{game,view});
    await page.goto(`${url}/?playtest=1`);await ready();
    await page.locator("canvas").click();await tap("Enter");
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
    const loaded=await inspect();
    check(`staged chapter ${game.chapter+1} enters gameplay (page ${loaded.page})`,loaded.page===1);
    check(`staged chapter ${game.chapter+1} restores the requested save`,loaded.chapter===game.chapter);
  }
  try{
    await page.goto(`${url}/?playtest=1`);await ready();
    const seed=structuredClone((await inspect()).game);
    for(const chapter of [0,1,2,3,5,6,10,11,13,14]){
      const game=structuredClone(seed);
      game.chapter=chapter;game.story.chapter=999;
      game.campaign.screenplay=2;game.campaign.scenes_seen=65535;
      game.campaign.hunt_target=chapter>=11 ? "Elephant" : "Undecided";
      game.campaign.sisters_joined=chapter>=11;
      game.player.pos={x:42,z:20};game.player.hunger=100;game.pride.stores=10;
      game.wild.next_event=600;game.wild.raid_checked=true;
      await load(game);
      let s=await inspect();
      check(`chapter ${chapter+1}: no separate water family`,!s.field_actors.some(a=>a.role==="Keeper"));
      for(const [role,first] of [["Sena",2],["Nara",6]]){
        check(`chapter ${chapter+1}: ${role} respects story entry`,s.field_actors.some(a=>a.role===role)===(chapter>=first));
      }
      check(`chapter ${chapter+1}: sisters respect recruitment without duplicate field actors`,
        s.game.campaign.sisters_joined===(chapter>=11) &&
        s.field_actors.every(a=>a.role!=="Imani" && a.role!=="Kora"));
      check(`chapter ${chapter+1}: cubs respect both rescue chapters`,
        s.field_actors.filter(a=>a.role==="Cub").length===(chapter<6 ? 0 : 1));
      if(chapter===0 || chapter===14){
        await page.locator("canvas").screenshot({path:resolve(output,`field-entry-${chapter+1}.png`)});
      }
      await page.reload();await ready();
      await page.locator("canvas").click();await tap("Enter");
      s=await inspect();
      check(`chapter ${chapter+1}: reload keeps recruitment and staging`,
        s.game.campaign.sisters_joined===(chapter>=11) &&
        s.field_actors.every(a=>a.role!=="Imani" && a.role!=="Kora"));
    }
    const sites=[[2,{x:30,z:-12},"Sena",0],[3,{x:-24,z:-5},"Sena",0],[6,{x:55,z:-26},"Nara",1],
      [7,{x:65,z:-26},"Nara",1],[15,{x:-52,z:-32},"Imani",1]];
    for(const [chapter,pos,role,cubs] of sites){
      const game=structuredClone(seed);
      game.chapter=chapter;game.story.chapter=999;
      game.campaign.screenplay=2;game.campaign.scenes_seen=32767;
      game.player.pos=pos;game.player.hunger=100;game.pride.stores=5;
      game.pride.recruited=chapter>3;game.pride.cub=chapter>=6;
      game.campaign.nara_joined=chapter>=8;
      game.campaign.sisters_joined=chapter>=11;
      game.wild.next_event=600;game.wild.raid_checked=true;
      await load(game);
      let s=await inspect();
      if(chapter===15){
        check("spring guards remain active during the battle",
          s.game.animals.some(a=>[140,141].includes(a.id)&&a.health>0));
        check("joined sisters remain available for the spring battle",
          s.game.campaign.sisters_joined &&
          s.game.pride.companions.slice(1,3).every(c=>c.health>0));
        check("spring battle does not stage drinking actors",
          ["Sena","Nara","Imani","Kora"].every(role=>!s.field_actors.some(a=>a.role===role)));
        const cleared=structuredClone(s.game);
        for(const a of cleared.animals.filter(a=>[140,141].includes(a.id))){
          a.health=0;a.corpse=1;a.arrival=null;a.departure=null;
        }
        await load(cleared);
        s=await inspect();
        check("spring cleared state survives reload",
          s.game.animals.filter(a=>[140,141].includes(a.id)).every(a=>a.health===0));
      }
      check(`chapter ${chapter+1}: ${role} exists`,s.field_actors.some(a=>a.role===role));
      if(chapter===15){
        check("joined sisters are both staged at the spring",
          ["Imani","Kora"].every(role=>s.field_actors.some(a=>a.role===role)));
      }
      check(`chapter ${chapter+1}: cub count`,s.field_actors.filter(a=>a.role==="Cub").length===(chapter<6 ? 0 : 1));
      check("performers are separate from damageable animals",
        s.field_actors.every(a=>!s.game.animals.some(b=>b.pos.x===a.pos.x && b.pos.z===a.pos.z)));
      const gl=await page.locator("canvas").evaluate(c=>(c.getContext("webgl2")??c.getContext("webgl")).getError());
      check("field geometry renders",gl===0);
      await page.locator("canvas").screenshot({path:resolve(output,`screenplay-field-${chapter+1}.png`)});
    }
    {
      const game=structuredClone(seed);
      game.chapter=24;game.story.chapter=999;
      game.campaign.screenplay=2;game.campaign.scenes_seen=65535;
      game.pride.recruited=true;game.pride.cub=true;
      game.campaign.nara_joined=true;game.campaign.instinct="Restraint";
      game.player.pos={x:-5,z:12};game.player.hunger=100;game.pride.stores=12;
      game.pride.pos={x:-3,z:10};game.pride.companions[0].pos={x:-8,z:4};
      game.pride.command="Idle";game.pride.home_duties=["Idle","Idle","Idle"];
      game.narrative.actors[0].pos={x:1.8,z:6};
      game.wild.next_event=600;game.wild.raid_checked=true;
      await load(game,{yaw:Math.PI,pitch:0.52});await frames(240);
      const s=await inspect(),cub=s.field_actors.find(a=>a.role==="Cub");
      const distance=(a,b)=>Math.hypot(a.x-b.x,a.z-b.z);
      check("saved camp cub moves beside Nara's resting site",distance(cub.pos,{x:-1.6,z:3})<0.2);
      check("camp cub stays closer to Nara than Sena",
        distance(cub.pos,s.game.pride.companions[0].pos)<distance(cub.pos,s.game.pride.pos));
      await page.locator("canvas").screenshot({path:resolve(output,"naras-cub-camp.png")});
    }
    for(const pact of ["Shared","Separate"]){
      const game=structuredClone(seed);
      game.chapter=13;game.story.chapter=13;
      game.campaign.screenplay=2;game.campaign.scenes_seen=32767;game.campaign.pact=pact;
      game.campaign.flagged=true;game.campaign.guide={x:-24,z:-62};
      game.pride.companions[0].pos={x:-24,z:-62};
      game.pride.recruited=true;game.pride.cub=true;game.campaign.nara_joined=true;
      game.pride.stores=12;game.player.hunger=100;game.player.pos={x:0,z:8};
      game.wild.next_event=600;game.wild.raid_checked=true;
      await load(game);
      let s=await inspect(),initial=s.field_actors.find(a=>a.role==="Nara").pos;
      await frames(40);s=await inspect();
      check(`${pact}: Nara waits for distant player`,
        Math.hypot(initial.x-s.game.campaign.guide.x,initial.z-s.game.campaign.guide.z)<0.001);
      game.player.pos={x:-24,z:-64};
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
