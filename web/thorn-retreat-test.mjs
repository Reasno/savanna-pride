import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testThornRetreat(browser, url, output) {
  const page = await browser.newPage({ viewport:{width:640,height:480} });
  const checks = [], errors = [];
  page.on("pageerror", error => errors.push(error.message));
  const inspect = () => page.evaluate(() => ({...savannaState,...savannaInspection}));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  async function frames(n=4) {
    const before = (await inspect()).frame;
    await page.waitForFunction(frame => savannaState.frame >= frame, before+n);
  }
  async function load(game, zh) {
    await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
    await page.evaluate(({game,zh}) => gizletInput.storage.setItem("savanna.journey",
      JSON.stringify({schema:2,game,settings:{zh},view:{yaw:0,pitch:0.65}})), {game,zh});
    await page.goto(`${url}/?playtest=1`); await ready();
    await page.locator("canvas").click(); await page.keyboard.press("Enter"); await frames();
    await page.evaluate(() => {document.documentElement.classList.add("hosted");window.dispatchEvent(new Event("resize"));});
    await frames();
    assert.equal((await inspect()).page, 1);
  }
  async function press(button, n=3) {
    const key = await page.evaluate(button => gizletInput.keysFor(button)[0], button);
    await page.keyboard.down(key); await frames(n); await page.keyboard.up(key); await frames();
  }
  function check(name, pass) { assert.ok(pass, name); checks.push(name); }
  try {
    await page.goto(`${url}/?playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    for (const zh of [true,false]) {
      for (const [chapter, ids, pos] of [
        [14,[160,161,162],{x:-34,z:-43}],
        [17,[120,121,122],{x:-64,z:-18}],
      ]) {
        const label = `chapter ${chapter+1}, ${zh ? "zh" : "en"}`;
        const g = structuredClone(seed);
        g.chapter = g.story.chapter = chapter;
        Object.assign(g.campaign,{active:true,screenplay:2,scenes_seen:65535,
          steps:0,pact:"Separate",nara_joined:true,sisters_joined:true,food_mission:null});
        Object.assign(g.player,{pos,yaw:0,invulnerable:600,hunger:100});
        Object.assign(g.pride,{stores:0,recruited:true,command:"Idle",home_duties:["Idle","Idle","Idle"]});
        g.animals=[]; g.wild.next_event=600; g.wild.raid_checked=true;
        await load(g,zh);
        const combat = structuredClone((await inspect()).game);
        const guards = combat.animals.filter(a => ids.includes(a.id));
        check(`three guards staged (${label})`, guards.length===3);
        for (const [i,a] of guards.entries()) {
          a.pos={x:pos.x+(i===0 ? 0 : (i===1 ? -5 : 5)),z:pos.z+3.2};
          a.home={...a.pos}; a.arrival=null; a.health=1; a.alert=0;
          a.cooldown=20; a.windup=0; a.charge=0;
        }
        await load(combat,zh);
        const before = (await inspect()).game;
        await press("a",18);
        let state = (await inspect()).game;
        const fleeing = state.animals.find(a => ids.includes(a.id) && a.departure);
        check(`actual final blow causes living retreat (${label})`,
          fleeing && fleeing.health>0 && fleeing.corpse===0 && fleeing.food===0);
        check(`defeat does not count as a hunt (${label})`,state.stats.hunts===before.stats.hunts);
        await page.locator("canvas").screenshot({path:resolve(output,`thorn-retreat-${chapter+1}-${zh}.png`)});
        const origin={...fleeing.pos}, id=fleeing.id;
        await frames(30);
        state=(await inspect()).game;
        const moved=state.animals.find(a=>a.id===id);
        check(`defeated lioness runs away (${label})`,
          moved && moved.health>0 && Math.hypot(moved.pos.x-origin.x,moved.pos.z-origin.z)>0.5);
        await load(state,zh);
        state=(await inspect()).game;
        check(`retreat survives reload (${label})`,
          state.animals.some(a=>a.id===id && a.health>0 && a.departure && a.corpse===0));
        // Restore the same combat fixture to test the optional wounded-guard roar.
        await load(combat,zh); await press("y");
        state=(await inspect()).game;
        check(`roar sends all three fleeing alive (${label})`,
          state.animals.filter(a=>ids.includes(a.id)).length===3 &&
          state.animals.filter(a=>ids.includes(a.id)).every(a=>a.health>0 && a.departure && a.corpse===0));
        const mask=chapter===14 ? 112 : 7168;
        const won = game => chapter===14 ? game.chapter===15 : (game.campaign.steps&mask)===mask;
        check(`victory records all three defeats (${label})`,won(state));
        if(chapter===17) check(`eight portions paid once (${label})`,state.pride.stores===8);
        await load(state,zh);
        state=(await inspect()).game;
        check(`reload preserves victory and reward (${label})`,
          won(state) && (chapter!==17 || state.pride.stores===8));
      }
    }
    assert.deepEqual(errors,[]);
    return {mode:"third-act Thorn retreat",checks};
  } finally { await page.close(); }
}
