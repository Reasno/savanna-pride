import { chromium } from "playwright";
import { serve } from "./server.mjs";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { testControllers } from "./controller-test.mjs";
import { testLifecycle } from "./lifecycle-test.mjs";
import { testStories } from "./story-test.mjs";
import { testCompanions } from "./companion-test.mjs";
import { testNarrative } from "./narrative-test.mjs";
import { testLandscape } from "./landscape-test.mjs";
import { testMusic } from "./music-test.mjs";
import { testFieldScenes } from "./field-scene-test.mjs";
import { testLedges } from "./ledge-test.mjs";
import { testSlope } from "./slope-test.mjs";
import { testClarity } from "./clarity-test.mjs";
import { testFoodMissions } from "./food-mission-test.mjs";
import { testDrinking } from "./drinking-test.mjs";
import { testWaterRelationships } from "./water-relationships-test.mjs";
import { testCampAvoidance } from "./camp-test.mjs";
import { testThornRetreat } from "./thorn-retreat-test.mjs";

const output = process.env.SAVANNA_TEST_OUTPUT || "/tmp/savanna-pride-build/browser";
await mkdir(output, { recursive:true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({ headless:true, executablePath:process.env.SAVANNA_BROWSER_EXECUTABLE, args:["--enable-unsafe-swiftshader","--autoplay-policy=no-user-gesture-required"] });
const failures = [], results = [];
async function ready(page, hosted=false) {
  if (hosted) await page.locator("iframe").waitFor();
  const frame = hosted ? await page.locator("iframe").contentFrame().locator("canvas").elementHandle().then(h => h.ownerFrame()) : page.mainFrame();
  await frame.waitForFunction(() => globalThis.savannaState?.frame > 12, null, { timeout:60000 });
  return frame;
}
const state = frame => frame.evaluate(() => globalThis.savannaState);
async function frames(frame, n=4) {
  const before = (await state(frame)).frame;
  await frame.waitForFunction(target => globalThis.savannaState?.frame >= target, before+n);
}
async function tap(page, frame, key) {
  await page.keyboard.down(key);
  await frames(frame);
  await page.keyboard.up(key);
  await frames(frame);
}
function checkErrors(page) {
  page.on("pageerror", error => failures.push(error.message));
  page.on("console", message => {
    if (message.type() === "error" || /Failed to compile|SHADER:.*fail|TEXTURE:.*fail|Cannot initialize/.test(message.text())) failures.push(message.text());
  });
}
async function checkGraphics(canvas, scene) {
  const error = await canvas.evaluate(c => {
    const gl = c.getContext("webgl2") ?? c.getContext("webgl");
    return gl?.getError() ?? -1;
  });
  assert.equal(error, 0, `${scene}: WebGL scene submission`);
}
try {
  const lifecycleOnly = process.argv.includes("--lifecycle");
  if (process.argv.includes("--thorn-retreat")) {
    results.push(await testThornRetreat(browser, url, output));
  } else if (process.argv.includes("--camp")) {
    results.push(await testCampAvoidance(browser, url, output));
  } else if (process.argv.includes("--water-relationships")) {
    results.push(await testWaterRelationships(browser,url,output));
  } else if (process.argv.includes("--drinking")) {
    results.push(await testDrinking(browser, url, output));
  } else if (process.argv.includes("--food-missions")) {
    results.push(await testFoodMissions(browser, url, output));
  } else if (process.argv.includes("--clarity")) {
    results.push(await testClarity(browser, url, output));
  } else if (process.argv.includes("--slope")) {
    results.push(await testSlope(browser, url, output));
  } else if (process.argv.includes("--ledge")) {
    results.push(await testLedges(browser, url, output));
  } else if (process.argv.includes("--field-scenes")) {
    results.push(await testFieldScenes(browser, url, output));
  } else if (process.argv.includes("--landscape")) {
    results.push(await testLandscape(browser, url, output));
  } else if (process.argv.includes("--music")) {
    results.push(await testMusic(browser, url));
  } else if (process.argv.includes("--narrative")) {
    results.push(await testNarrative(browser, url, output));
  } else if (process.argv.includes("--companions")) {
    results.push(await testCompanions(browser, url, output));
  } else if (process.argv.includes("--story")) {
    results.push(await testStories(browser, url, output));
  } else {
  if (!process.argv.includes("--screenshots") && !process.argv.includes("--integration") && !lifecycleOnly) {
    results.push(...await testControllers(browser, url, output, { probe: process.argv.includes("--probe-controls") }));
    if (!["--controls", "--probe-controls"].some(arg => process.argv.includes(arg))) {
      results.push(await testStories(browser, url, output));
      results.push(await testCompanions(browser, url, output));
      results.push(await testNarrative(browser, url, output));
      results.push(await testLandscape(browser, url, output));
      results.push(await testMusic(browser, url));
      results.push(await testFieldScenes(browser, url, output));
      results.push(await testClarity(browser, url, output));
      results.push(await testFoodMissions(browser, url, output));
      results.push(await testDrinking(browser, url, output));
      results.push(await testWaterRelationships(browser, url, output));
      results.push(await testCampAvoidance(browser, url, output));
      results.push(await testThornRetreat(browser, url, output));
      console.log("Gameplay modules passed:", results.map(r => r.mode).join(", "));
    }
  }
  if (!["--screenshots","--controls","--probe-controls","--modules","--integration"].some(arg => process.argv.includes(arg))) {
    results.push(...await testLifecycle(browser, url));
  }
  if (!lifecycleOnly && !["--controls","--probe-controls","--modules"].some(arg => process.argv.includes(arg))) {
  for (const hosted of (process.argv.includes("--screenshots") ? [] : [false,true])) {
    const context = await browser.newContext({ viewport:hosted ? {width:1024,height:768} : {width:560,height:700}, deviceScaleFactor:1 });
    const page = await context.newPage();
    checkErrors(page);
    await page.goto(url + (hosted ? "/host.html?remap=1" : "/"));
    await page.bringToFront();
    let frame = await ready(page, hosted);
    if (!hosted) await page.locator("canvas").click();
    await frames(frame);
    assert.equal((await state(frame)).page, 0, "title screen");
    if (hosted) {
      assert.equal(await frame.evaluate(() => {
        try { void localStorage.length; return false; } catch { return true; }
      }), true, "hosted storage must be unavailable");
      await tap(page, frame, "KeyK");
      assert.equal((await state(frame)).page, 0, "remapped K acts as back, not confirm");
    }
    await tap(page, frame, "Enter");
    assert.equal((await state(frame)).page, 1, "new game starts");
    await frame.waitForFunction(() => savannaState.time > 0);
    const initial = await state(frame);
    await page.keyboard.down("ArrowUp");
    await frame.waitForFunction(p => Math.hypot(savannaState.x-p.x, savannaState.z-p.z)>4, initial);
    await page.keyboard.up("ArrowUp");
    await tap(page, frame, "KeyP");
    const paused = await state(frame);
    assert.equal(paused.page, 2, "pause");
    await frames(frame,12);
    assert.equal((await state(frame)).time, paused.time, "pause freezes simulation");
    const saved = hosted
      ? await page.evaluate(() => JSON.parse(window.saved["savanna.journey"]))
      : await frame.evaluate(() => JSON.parse(gizletInput.storage.getItem("savanna.journey")));
    assert.ok(saved.game);
    assert.ok(Math.hypot(saved.game.player.pos.x-initial.x, saved.game.player.pos.z-initial.z)>3);
    await page.reload();
    frame = await ready(page,hosted);
    if (!hosted) await page.locator("canvas").click();
    await page.keyboard.down("Enter");
    // Enter confirms the menu and is also bound to bite. Check several
    // frames during a whole pounce, not just its stationary return frame.
    for (let i=0;i<12;i++) {
      await frames(frame,3);
      const restored = await state(frame);
      assert.equal(restored.page,1);
      assert.ok(Math.hypot(restored.x-saved.game.player.pos.x, restored.z-saved.game.player.pos.z)<0.02, "held confirm after reload must not pounce");
    }
    await page.keyboard.up("Enter");
    await frames(frame,4);
    await tap(page,frame,"KeyO");
    assert.equal((await state(frame)).page,3,"journal");
    await page.screenshot({path:resolve(output,hosted ? "hosted-journal.png" : "standalone-journal.png")});
    await tap(page,frame,hosted ? "KeyK" : "KeyJ");
    assert.equal((await state(frame)).page,1,"back from journal");
    await tap(page,frame,"KeyP");
    assert.equal((await state(frame)).page,2,"pause before injecting an unreadable save");
    const corrupt = JSON.stringify({schema:99,settings:{},game:null});
    if (hosted) {
      await page.evaluate(({good,bad}) => {
        saved["savanna.journey.backup"] = good;
        saved["savanna.journey"] = bad;
        localStorage.setItem("savanna-host-test",JSON.stringify(saved));
      }, {good:JSON.stringify(saved),bad:corrupt});
    } else {
      await frame.evaluate(({good,bad}) => {
        gizletInput.storage.setItem("savanna.journey.backup",good);
        gizletInput.storage.setItem("savanna.journey",bad);
      }, {good:JSON.stringify(saved),bad:corrupt});
    }
    await page.reload();
    frame = await ready(page,hosted);
    if (!hosted) await page.locator("canvas").click();
    await tap(page,frame,"Enter");
    assert.ok(Math.hypot((await state(frame)).x-saved.game.player.pos.x,(await state(frame)).z-saved.game.player.pos.z)<0.02,"backup recovery");
    // Headless Chrome keeps all tabs focused. Exercise the lifecycle contract
    // with the same event / parent message delivered by the real player.
    if (hosted) {
      await page.evaluate(async () => {
        const { PROTOCOL } = await import("/sdk/input/1.js");
        document.querySelector("iframe").contentWindow.postMessage({
          protocol: PROTOCOL, state:{...host.state(),active:false},
        }, "*");
      });
    } else {
      await page.evaluate(() => window.dispatchEvent(new Event("blur")));
    }
    await frame.waitForFunction(() => savannaState.page === 2, null, {timeout:10000});
    assert.equal((await state(frame)).page,2,"inactive notification pauses game");
    results.push({mode:hosted ? "sandboxed player" : "standalone",checks:["start","movement","pause","journal","reload persistence","corrupt save backup recovery","injected background notification",...(hosted ? ["opaque origin","custom key mapping"] : [])]});
    await context.close();
  }
  if (!process.argv.includes("--integration")) {
  const context = await browser.newContext({viewport:{width:1024,height:768}, deviceScaleFactor:1});
  const page = await context.newPage();
  checkErrors(page);
  for (const scene of ["water","pride","ridge","journal","growth","title","den"]) {
    await page.goto(`${url}/host.html?scene=${scene}`);
    const frame = await ready(page,true);
    const canvas = frame.locator("canvas");
    const size = await canvas.evaluate(c => [c.width,c.height]);
    assert.deepEqual(size,[1024,768]);
    await checkGraphics(canvas, scene);
    await canvas.screenshot({path:resolve(output,`${scene}.png`)});
  }
  await page.setViewportSize({width:640,height:480});
  for (const scene of ["journal", "water", "spring", "spring-wide", "water-choice", "den", "den-assignment", "den-food-book", "edge", "foothill", "foothill-locked", "retreat", "encounter-rescue", "encounter-carcass", "journey-escort", "journey-herd", "combat-charge", "combat-counter", "combat-melee", "field-water", "field-pact", "field-pact-atlas", ...Array.from({ length:15 }, (_, i) => `story-${i}`)]) {
    await page.goto(`${url}/host.html?scene=${scene}&zh=1`);
    const frame = await ready(page, true);
    const canvas = frame.locator("canvas");
    assert.deepEqual(await canvas.evaluate(c => [c.width,c.height]), [640,480], scene);
    await checkGraphics(canvas, scene);
    await canvas.screenshot({path:resolve(output,`${scene}-zh-640.png`)});
  }
  await page.setViewportSize({width:1280,height:720});
  await page.goto(`${url}/host.html?scene=water`);
  const frame = await ready(page,true);
  assert.deepEqual(await frame.locator("canvas").evaluate(c => [c.width,c.height]),[1280,720]);
  await frame.locator("canvas").screenshot({path:resolve(output,"water-wide.png")});
  results.push({mode:"rendering",checks:["seven 1024×768 scenes","Chinese story, combat cues, encounters and den pages at 640×480","wide 1280×720"]});
  await context.close();
  }
  }
  }
  assert.deepEqual(failures,[],"browser errors");
  const report = {status:process.argv.includes("--probe-controls") ? "observed" : "passed", browser:browser.version(), results};
  await writeFile(resolve(output,"report.json"),JSON.stringify(report,null,2)+"\n");
  console.log(JSON.stringify(report,null,2));
} finally {
  if (failures.length) console.error("Browser errors:",failures);
  await browser.close();
  server.close();
}
