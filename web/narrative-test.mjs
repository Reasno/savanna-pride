import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testNarrative(browser,url,output) {
  const context=await browser.newContext({viewport:{width:640,height:480}});
  const page=await context.newPage(), checks=[];
  const ready=()=>page.waitForFunction(()=>globalThis.savannaInspection && savannaState.frame>12);
  const inspect=()=>page.evaluate(()=>({...savannaState,...savannaInspection}));
  const check=(name,pass)=>{assert.ok(pass,name);checks.push(name);};
  async function frames(n=4){
    const start=(await inspect()).frame;
    await page.waitForFunction(n=>savannaState.frame>=n,start+n);
  }
  async function tap(key){
    await page.keyboard.down(key); await frames();
    await page.keyboard.up(key); await frames();
  }
  try{
    for(const zh of [true,false]){
      await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
      const game=structuredClone((await inspect()).game);
      game.chapter=0;game.story.chapter=0;
      game.campaign.screenplay=1;game.campaign.scenes_seen=32767;
      game.campaign.steps=0;game.pride.recruited=false;
      game.player.pos={x:0,z:8};game.player.hunger=100;game.pride.stores=0;
      game.animals=[];game.narrative={learned:0};
      await page.evaluate(({game,zh})=>gizletInput.storage.setItem("savanna.journey",
        JSON.stringify({schema:2,game,settings:{zh}})),{game,zh});
      await page.goto(`${url}/?playtest=1`);await ready();
      await page.locator("canvas").click();await tap("Enter");
      await page.evaluate(() => {
        document.documentElement.classList.add("hosted");
        window.dispatchEvent(new Event("resize"));
      });
      await page.waitForFunction(() => document.querySelector("canvas").width === 640
        && document.querySelector("canvas").height === 480);
      let s=await inspect();
      check("camp narration begins at the camp",s.page===1 && !s.game.pride.recruited);
      check("resuming explains the chapter before field dialogue",s.briefing===s.chapter_context
        && s.subtitle===null);
      await page.waitForFunction(()=>savannaInspection.subtitle!==null,null,{timeout:60000});
      s=await inspect();
      check("subtitle names its speaker",s.subtitle?.speaker===(zh ? "旁白" : "Narrator"));
      check("subtitle uses the selected language",
        /[\u3400-\u9fff]/u.test(s.subtitle?.text || "") === zh);
      if (zh) await page.locator("canvas").screenshot({
        path:resolve(output,"narrator-subtitle-640.png")});
      await tap("KeyI");s=await inspect();
      check("camp X opens current dialogue",s.page===9 && s.dialogue[0]===0);
      if (zh) await page.locator("canvas").screenshot({
        path:resolve(output,"narrator-dialogue-640.png")});
      const before=structuredClone(s);await frames(16);s=await inspect();
      check("dialogue freezes time, food and hunger",s.time===before.time
        && s.game.pride.stores===before.game.pride.stores
        && s.game.player.hunger===before.game.player.hunger);
      await tap("Enter");
      check("confirm advances one line",(await inspect()).dialogue[1]===1);
      await page.locator("canvas").screenshot({path:resolve(output,`screenplay-dialogue-${zh?"zh":"en"}.png`)});
      await tap("KeyJ");s=await inspect();
      check("back preserves chapter and view",s.page===1 && s.chapter===0
        && Math.abs(s.camera.yaw-before.camera.yaw)<0.001);
      await tap("KeyP");
      const saved=await page.evaluate(()=>JSON.parse(gizletInput.storage.getItem("savanna.journey")));
      check("memory and completed line are saved",!!(saved.game.narrative.learned&1)
        && saved.game.narrative.next_line===1);
    }
    return {mode:"screenplay dialogue",checks};
  }finally{await context.close();}
}
