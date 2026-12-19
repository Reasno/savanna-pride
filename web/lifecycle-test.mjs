import assert from "node:assert/strict";

export async function testLifecycle(browser, url) {
  const results = [];
  for (const hosted of [false, true]) {
    const context = await browser.newContext({viewport:{width:640,height:480}});
    await context.addInitScript(() => {
      window.resumePad = {connected:false,axes:[0,0,0,0],buttons:[]};
      Object.defineProperty(navigator, "getGamepads", {value:() => resumePad.connected ? [{
        id:"playtest pad", index:0, mapping:"standard", connected:true,
        timestamp:performance.now(), axes:resumePad.axes,
        buttons:Array.from({length:17}, (_, i) => ({
          pressed:resumePad.buttons.includes(i), touched:false, value:+resumePad.buttons.includes(i),
        })),
      }] : []});
      // Simulate a browser that has paused drawing but can still deliver events.
      const raf = window.requestAnimationFrame.bind(window);
      window.requestAnimationFrame = callback => raf(function emit(time) {
        if (window.holdGameFrames) raf(emit);
        else callback(time);
      });
    });
    const page = await context.newPage();
    const mode = hosted ? "hosted lifecycle" : "standalone lifecycle";
    const checks = [];
    const check = (name, pass, detail) => {
      checks.push({name,pass,...(detail === undefined ? {} : {detail})});
      if (!pass) console.error(mode, name, detail);
    };
    const entry = `${url}/${hosted ? "host.html" : ""}?playtest=1`;
    const ready = async () => {
      const frame = hosted
        ? await (await page.locator("iframe").contentFrame().locator("canvas").elementHandle()).ownerFrame()
        : page.mainFrame();
      await frame.waitForFunction(() => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection);
      if (!hosted) await frame.locator("canvas").focus();
      return frame;
    };
    try {
      await page.goto(entry);
      await page.bringToFront();
      let frame = await ready();
      const observe = () => frame.evaluate(() => ({...savannaState,...savannaInspection}));
      const count = async (frames = 4) => {
        const frameNumber = (await observe()).frame;
        await frame.waitForFunction(n => savannaState.frame >= n, frameNumber + frames);
      };
      const tap = async key => {
        await page.keyboard.down(key); await count();
        await page.keyboard.up(key); await count();
      };
      const recall = () => hosted
        ? page.evaluate(() => [saved["savanna.journey"],saved["savanna.journey.backup"]])
        : frame.evaluate(() => ["",".backup"].map(suffix => gizletInput.storage.getItem("savanna.journey"+suffix)));
      const seed = async (primary, backup) => {
        if (hosted) {
          await page.evaluate(({primary,backup}) => {
            Object.assign(saved, {"savanna.journey":primary,"savanna.journey.backup":backup});
            localStorage.setItem("savanna-host-test", JSON.stringify(saved));
          }, {primary,backup});
        } else {
          await frame.evaluate(({primary,backup}) => {
            gizletInput.storage.setItem("savanna.journey",primary);
            gizletInput.storage.setItem("savanna.journey.backup",backup);
          }, {primary,backup});
        }
      };
      const deactivate = () => page.evaluate(async () => {
        const {PROTOCOL} = await import("/sdk/input/1.js");
        document.querySelector("iframe").contentWindow.postMessage({
          protocol:PROTOCOL,state:{...host.state(),active:false},
        },"*");
      });
      await tap("Enter");
      assert.equal((await observe()).page, 1);
      await frame.waitForFunction(() => savannaInspection.opening_elapsed === null);
      await page.keyboard.down("KeyE");
      await page.keyboard.down("KeyR");
      await count(12);
      await page.keyboard.up("KeyR");
      await page.keyboard.up("KeyE");
      await tap("KeyP");
      const paused = await observe();
      const [valid] = await recall();
      assert.ok(valid && Math.abs(paused.camera.yaw) > 0.15 && Math.abs(paused.camera.pitch-0.36) > 0.04);
      await page.reload();
      frame = await ready();
      await tap("Enter");
      let s = await observe();
      check("reload restores the exact camera heading and pitch",
        Math.abs(s.camera.yaw-paused.camera.yaw) < 0.01 && Math.abs(s.camera.pitch-paused.camera.pitch) < 0.01,
        {before:[paused.camera.yaw,paused.camera.pitch],after:[s.camera.yaw,s.camera.pitch]});

      // Put the bad file on disk after pausing, so the exit checkpoint cannot repair it
      // before the next session has had a chance to load the backup.
      await tap("KeyP");
      const bad = JSON.stringify({schema:99,settings:{},game:null});
      await seed(bad, valid);
      await page.reload();
      frame = await ready();
      await tap("Enter");
      await tap("KeyP");
      const [primary, backup] = await recall();
      check("saving after backup recovery keeps the valid backup",
        JSON.parse(primary)?.game != null && backup === valid,
        {primary:JSON.parse(primary)?.schema, backup:JSON.parse(backup)?.schema});

      // Gameplay changes since the last manual save must survive leaving the page.
      await tap("KeyP");
      const start = await observe();
      await page.keyboard.down("ArrowUp");
      await frame.waitForFunction(p => Math.hypot(savannaState.x-p.x,savannaState.z-p.z)>2, start);
      await page.keyboard.up("ArrowUp");
      const moved = await observe();
      await frame.evaluate(() => { window.holdGameFrames = true; });
      if (hosted) {
        await deactivate();
        await page.waitForFunction(p => {
          const {x,z} = JSON.parse(saved["savanna.journey"]).game.player.pos;
          return Math.hypot(x-p.x,z-p.z)<0.15;
        }, moved, {timeout:5000, polling:25}).catch(() => {});
        s = await observe();
        const [last] = await recall();
        const pos = JSON.parse(last).game.player.pos;
        check("host deactivation saves even with rendering suspended",
          s.frame - moved.frame < 4 && Math.hypot(pos.x-moved.x,pos.z-moved.z)<0.15,
          {movement:Math.hypot(moved.x-start.x,moved.z-start.z),saved:pos,position:[moved.x,moved.z]});
        await page.reload();
        frame = await ready();
        await tap("Enter");
      } else {
        await page.reload();
        frame = await ready();
        await tap("Enter");
        s = await observe();
        check("page exit saves even with rendering suspended",
          Math.hypot(s.x-moved.x,s.z-moved.z)<0.15,
          {movement:Math.hypot(moved.x-start.x,moved.z-start.z),after:[s.x,s.z],position:[moved.x,moved.z]});

        // Reopening the game while a stick is still tilted must not move the pause selection.
        await frame.evaluate(() => {
          Object.assign(resumePad, {connected:true,axes:[0,1,0,0]});
          window.dispatchEvent(new Event("blur"));
        });
        await count(20);
        const held = await observe();
        await frame.evaluate(() => { resumePad.axes = [0,0,0,0]; });
        await count(8);
        await frame.evaluate(() => {
          resumePad.axes = [0,1,0,0];
          const releaseAfterMove = () => {
            if (savannaInspection.choice !== 0) resumePad.axes = [0,0,0,0];
            else requestAnimationFrame(releaseAfterMove);
          };
          requestAnimationFrame(releaseAfterMove);
        });
        await count(8);
        const fresh = await observe();
        check("held stick cannot move the pause selection until centered",
          held.page === 2 && held.choice === 0 && fresh.page === 2 && fresh.choice === 1
            && held.time === fresh.time,
          {held:[held.page,held.choice],afterCentering:[fresh.page,fresh.choice]});

        await frame.evaluate(() => { resumePad.connected = false; });
        await count(8);
        await tap("KeyP");
      }
      assert.equal((await observe()).page, 1);
      await tap("KeyP");
      for (let i = 0; i < 3; i++) await tap("ArrowDown");
      await tap("Enter");
      const settings = await observe();
      assert.equal(settings.page, 4);
      await tap("Enter"); // Change language without leaving the settings page.
      assert.notEqual((await observe()).zh, settings.zh);
      assert.equal((await observe()).hud_controls, false, "control hints default off for existing saves");
      await tap("ArrowUp"); // Wrap to radar, then move to control hints.
      await tap("ArrowUp");
      assert.equal((await observe()).choice, 7);
      await tap("Enter");
      assert.equal((await observe()).hud_controls, true);
      await frame.evaluate(() => { window.holdGameFrames = true; });
      if (hosted) {
        await deactivate();
        await page.waitForFunction(zh => JSON.parse(saved["savanna.journey"]).settings.zh === zh,
          !settings.zh, {timeout:5000, polling:25}).catch(() => {});
      }
      await page.reload();
      frame = await ready();
      check("an interruption in Settings keeps the latest choice on reload",
        (await observe()).zh === !settings.zh && (await observe()).hud_controls);

      if (!hosted) {
        const beforePreview = await recall();
        await page.goto(`${entry}&scene=water`);
        frame = await ready();
        assert.equal((await observe()).page, 1);
        await frame.evaluate(() => { window.dispatchEvent(new Event("blur")); });
        await count();
        const afterPreview = await recall();
        check("leaving a scene preview does not touch the journey save",
          afterPreview.every((data,i) => data === beforePreview[i]));
      }
      results.push({mode,checks});
    } finally {
      await context.close();
    }
  }
  assert.deepEqual(results.flatMap(r => r.checks.filter(c => !c.pass).map(c => `${r.mode}: ${c.name}`)), []);
  return results;
}
