import assert from "node:assert/strict";
import {resolve} from "node:path";
import {writeFile} from "node:fs/promises";

export async function testWaterRelationships(browser,url,output) {
  const context=await browser.newContext({viewport:{width:640,height:480}});
  await context.addInitScript(() => {
    window.waterPad={axes:[0,0,0,0],buttons:[]};
    Object.defineProperty(navigator,"getGamepads",{value:()=>[{
      id:"Water story controller",index:0,mapping:"standard",connected:true,
      timestamp:performance.now(),axes:waterPad.axes,
      buttons:Array.from({length:17},(_,i)=>({
        pressed:waterPad.buttons.includes(i),touched:false,value:+waterPad.buttons.includes(i),
      })),
    }]});
  });
  const page=await context.newPage(),checks=[],errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  page.on("console",m=>{if(m.type()==="error" || /panicked|abort|unreachable/.test(m.text())) errors.push(m.text());});
  const ready=()=>page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
  const inspect=()=>page.evaluate(()=>({...savannaState,...savannaInspection}));
  const check=(name,pass)=>{assert.ok(pass,name);checks.push(name);};
  async function frames(n=4) {
    const target=(await inspect()).frame+n;
    await page.waitForFunction(n=>savannaState.frame>=n,target);
  }
  async function input(axes=[0,0,0,0],buttons=[]) {
    await page.evaluate(({axes,buttons})=>Object.assign(waterPad,{axes,buttons}),{axes,buttons});
  }
  async function tap(button) {await input(undefined,[button]);await frames();await input();await frames();}
  async function load(game,zh=true) {
    await page.goto(`${url}/?scene=pride&playtest=1`);await ready();
    await page.evaluate(({game,zh})=>gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh},view:{yaw:0,pitch:0.5}})),{game,zh});
    await page.goto(`${url}/?playtest=1`);await ready();
    await page.locator("canvas").click();await tap(1);
    await page.evaluate(()=>{
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(()=>document.querySelector("canvas").width===640);
  }
  try {
    await page.goto(`${url}/?playtest=1`);await ready();
    const seed=structuredClone((await inspect()).game);
    function stage(chapter,alive) {
      const game=structuredClone(seed);
      game.chapter=chapter;game.story.chapter=chapter;game.animals=[];
      game.campaign.screenplay=2;game.campaign.scenes_seen=65535;
      game.campaign.steps=0;game.campaign.instinct=alive?"Restraint":"Threat";
      game.campaign.nara_joined=chapter===15;
      game.campaign.sisters_joined=chapter===15;
      game.pride.recruited=chapter===15;game.pride.cub=chapter===15 && alive;
      game.pride.stores=10;game.player.hunger=100;game.player.pos={x:39,z:-12};
      game.pride.pos={x:40,z:-15};game.pride.companions[0].pos={x:40,z:-15};
      game.narrative.actors[0].pos={x:41.4,z:-16};
      game.narrative.spoken_chapter=chapter;game.narrative.spoken=0;game.narrative.next_line=0;
      game.narrative.subtitle=null;game.wild.next_event=600;game.wild.raid_checked=true;
      if(chapter===15) {
        game.pride.command="Idle";
        game.pride.home_duties=["Forage","Guard","Idle"];
        game.campaign.instinct="Restraint";
        game.player.pos={x:-50.5,z:-34};
        game.pride.pos={x:-53.5,z:-24};
        for(const [i,p] of [{x:-50.5,z:-23},{x:-55.5,z:-22},{x:-47.5,z:-22}].entries())
          game.pride.companions[i].pos=p;
        game.narrative.actors[0].pos={x:-49.1,z:-24};
        game.campaign.group_drink_clock=0;
      }
      return game;
    }
    const approach = stage(15, true);
    approach.story.chapter = 14;
    approach.player.pos = {x:-34,z:-43};
    approach.pride.pos = {x:-33,z:-42};
    approach.pride.companions.forEach((c,i)=>c.pos={x:-33+i,z:-44});
    approach.narrative.actors[0].pos = {x:-33,z:-44};
    await load(approach);
    let travel = await inspect();
    const bank = {x:-50.5,z:-34};
    const gap = s => Math.hypot(bank.x-s.game.player.pos.x,bank.z-s.game.player.pos.z);
    check("drought: the approach from the painted stones leads toward Splitrock",
      travel.objective_hint.includes("沿蹄印前往裂石泉") && gap(travel)>17);
    for(let i=0;i<55 && gap(travel)>10;i++) {
      const p=travel.game.player.pos, yaw=travel.camera.yaw;
      const dx=(bank.x-p.x)/gap(travel), dz=(bank.z-p.z)/gap(travel);
      await input([-dx*Math.cos(yaw)+dz*Math.sin(yaw),-dx*Math.sin(yaw)-dz*Math.cos(yaw),0,0]);
      await frames(22); travel=await inspect();
    }
    await input();
    check("drought: controller reaches the new bank approach along the terrain",
      travel.game.chapter===15 && gap(travel)<=10);
    for(const zh of [true,false]) {
      let game=stage(2,true);
      await load(game,zh);
      let s=await inspect();
      check(`chapter three: Sena alone (${zh})`,s.field_actors.some(a=>a.role==="Sena")
        && !s.field_actors.some(a=>a.role==="Cub" || a.role==="Keeper"));
      check(`chapter three: not recruited (${zh})`,!s.game.pride.recruited);
      check(`chapter three: context describes the unfamiliar lioness (${zh})`,
        s.chapter_context.includes(zh?"雌狮":"lioness") && !/塞娜|Sena/.test(s.chapter_context));
      await tap(2);
      await page.waitForFunction(()=>savannaInspection.game.campaign.sena_drink_clock>0.25);
      s=await inspect();
      check(`chapter three: scent precedes the drinking performance (${zh})`,
        s.game.territories[0] && s.game.chapter===2 && s.mainline_scene_caption!==null);
      check(`chapter three: marked bank explains Sena's drinking (${zh})`,
        s.chapter_context.includes(zh?"塞娜":"Sena"));
      await page.waitForFunction(()=>savannaState.chapter===3);
      s=await inspect();
      check(`chapter three: Y leaves scent and opens the meeting (${zh})`,
        s.game.territories[0] && s.game.chapter===3 && s.page===7);
      if(zh) await page.locator("canvas").screenshot({path:resolve(output,"sena-water-field.png")});
      check(`chapter three: no retreat is needed (${zh})`,!s.game.pride.recruited);
      game=stage(2,true);game.chapter=3;game.story.chapter=3;
      game.campaign.scenes_seen=65535&~2;
      await load(game,zh);s=await inspect();
      check(`Sena illustrated scene selected (${zh})`,s.page===7 && s.story[0]===1);
      for(let i=0;i<4;i++) {
        s=await inspect();
        check(`Sena page ${i+1} has no cub parentage (${zh})`,
          !/幼崽|幼狮|cubs?/i.test(s.story_text.words));
        if(zh && i===1) await page.locator("canvas").screenshot({path:resolve(output,"sena-water-story.png")});
        await tap(1);
      }
      for(const alive of [true,false]) {
        game=stage(15,alive);
        await load(game,zh);s=await inspect();
        check(`drought: four adult lionesses (${alive},${zh})`,
          ["Sena","Nara","Imani","Kora"].every(role=>s.field_actors.some(a=>a.role===role)));
        check(`drought: exact existing cub count (${alive},${zh})`,
          s.field_actors.filter(a=>a.role==="Cub").length===Number(alive));
        const site=s.objective;
        for(let i=0;i<120;i++) {
          const p=s.game.player.pos, yaw=s.camera.yaw, dx=site.x-p.x,dz=site.z-p.z;
          const d=Math.hypot(dx,dz);
          if(d<1) break;
          await input([(-dx*Math.cos(yaw)+dz*Math.sin(yaw))/d,(-dx*Math.sin(yaw)-dz*Math.cos(yaw))/d,0,0]);
          await frames(6);s=await inspect();
        }
        await input();await frames();s=await inspect();
        check(`drought: X is collective drinking (${alive},${zh})`,
          s.interaction.includes(zh?"一起饮水":"Drink together"));
        check(`drought: discovered spring context guides the whole pride (${alive},${zh})`,
          s.game.discoveries[4] && s.chapter_context.includes(zh?"裂石泉":"spring you found") &&
          s.chapter_context.includes(zh?"全群":"Everyone") && !/纳拉|Nara/i.test(s.chapter_context));
        const start=s.game.pride.companions.map(c=>c.pos);
        const startTime=s.time;
        await frames(20);s=await inspect();
        check(`drought: companions walk continuously (${alive},${zh})`,
          s.game.pride.companions.every((c,i)=>Math.hypot(c.pos.x-start[i].x,c.pos.z-start[i].z)
            <=4.3*(s.time-startTime)+0.05));
        await tap(3);s=await inspect();
        check(`drought: X starts drinking (${alive},${zh})`,!!(s.game.campaign.steps&2));
        check(`drought: drinking context describes approaching companions (${alive},${zh})`,
          s.chapter_context.includes(zh?"同伴":"companions"));
        await page.waitForFunction(()=>savannaInspection.game.campaign.group_drink_clock>0.5);
        const settled=(await inspect()).field_actors.filter(a=>["Sena","Nara","Imani","Kora"].includes(a.role));
        if(zh) await page.locator("canvas").screenshot({path:resolve(output,
          alive?"drought-pride-cub.png":"drought-pride-adults.png")});
        await page.waitForFunction(()=>savannaInspection.game.chapter===16);
        s=await inspect();
        check(`drought: all arrive before completion (${alive},${zh})`,
          settled.length===4 && settled.every(({role,pos})=>{
            const actor=s.field_actors.find(a=>a.role===role), radius=Math.hypot(pos.x+52,pos.z+40);
            return radius>1 && radius<8 && actor && Math.hypot(actor.pos.x-pos.x,actor.pos.z-pos.z)<0.8;
          }));
        check(`drought: collective drink opens withdrawal (${alive},${zh})`,s.game.chapter===16);
        game=stage(15,alive);game.chapter=16;game.story.chapter=16;
        game.campaign.scenes_seen=65535&~(1<<8);
        await load(game,zh);s=await inspect();
        check(`drought illustrated scene selected (${alive},${zh})`,s.page===7 && s.story[0]===8);
        const words=[];
        for(let i=0;i<4;i++) {
          s=await inspect();words.push(s.story_text.words);
          if(zh && i===2) await page.locator("canvas").screenshot({path:resolve(output,"drought-pride-story.png")});
          await tap(1);
        }
        const story=words.join("");
        check(`drought story expresses group survival (${alive},${zh})`,
          [zh?"全群":"whole pride",zh?"四头雌狮":"Four lionesses",
            zh?"裂石泉":"Splitrock",zh?"下一餐":"next meal"].every(text=>story.toLowerCase().includes(text.toLowerCase())));
      }
    }
    check("no browser errors",errors.length===0);
    return {mode:"water relationships",checks};
  } catch (error) {
    await writeFile(resolve(output,"failure.json"),JSON.stringify({checks,errors,state:await inspect()},null,2));
    await page.locator("canvas").screenshot({path:resolve(output,"failure.png")});
    throw error;
  } finally {await context.close();}
}
