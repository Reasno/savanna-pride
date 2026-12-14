import assert from "node:assert/strict";
import { resolve } from "node:path";

export async function testCompanions(browser, url, output) {
  const context = await browser.newContext({ viewport: { width: 640, height: 480 }, locale: "zh-CN" });
  await context.addInitScript(() => {
    window.testPad = { buttons: [] };
    Object.defineProperty(navigator, "getGamepads", { value: () => [{
      id: "Companion test controller", index: 0, mapping: "standard",
      connected: true, timestamp: performance.now(), axes: [0, 0, 0, 0],
      buttons: Array.from({ length: 17 }, (_, i) => ({
        pressed: testPad.buttons.includes(i), touched: testPad.buttons.includes(i),
        value: testPad.buttons.includes(i) ? 1 : 0,
      })),
    }] });
  });
  const page = await context.newPage();
  const checks = [];
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
  const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
  async function frames(n = 3) {
    const start = (await inspect()).frame;
    await page.waitForFunction(target => savannaState.frame >= target, start + n);
  }
  async function tap(button) {
    await page.evaluate(button => { testPad.buttons = [button]; }, button);
    await frames();
    await page.evaluate(() => { testPad.buttons = []; });
    await frames();
  }
  function check(name, pass, detail) {
    assert.ok(pass, `${name}: ${JSON.stringify(detail)}`);
    checks.push({ name, pass, detail });
  }
  try {
    await page.goto(`${url}/?playtest=1&scene=pride`);
    await ready();
    const { game } = await inspect();
    game.chapter = 24;
    game.story.chapter = 24;
    game.campaign.scenes_seen = 32767;
    game.campaign.nara_joined = true;
    game.campaign.sisters_joined = true;
    game.boss_dead = true;
    game.pride.recruited = true;
    game.pride.stores = 24;
    game.player.pos = { x: 0, z: -40 };
    game.player.yaw = 0;
    game.player.hunger = 75;
    game.pride.pos = { x: -2, z: -37 };
    game.pride.command = "Hunt";
    const prey = structuredClone(game.animals.find(a => a.species === "Buffalo"));
    assert.ok(prey, "preview supplies a buffalo");
    Object.assign(prey, { id: 0, pos: { x: 0, z: -35 }, home: { x: 0, z: -35 },
      health: 180, alert: 3, cooldown: 0, windup: 0, charge: 0, corpse: 0 });
    game.animals = [prey];
    game.pride.companions.forEach((c, i) => Object.assign(c,
      { pos: { x: (i + 1) * 2, z: -37 }, health: 120, cooldown: 0 }));
    await page.evaluate(game => {
      gizletInput.storage.setItem("savanna.journey", JSON.stringify({ schema: 2, settings: { zh: true }, game }));
    }, game);
    await page.goto(`${url}/?playtest=1`);
    await ready();
    await page.evaluate(() => {
      document.documentElement.classList.add("hosted");
      window.dispatchEvent(new Event("resize"));
    });
    await page.waitForFunction(() => document.querySelector("canvas").width === 640
      && document.querySelector("canvas").height === 480);
    await page.locator("canvas").click();
    await tap(1);
    await tap(8);
    for (let i = 0; i < 3; i++) await tap(5);
    check("roster opens", (await inspect()).tab === 3, { page: (await inspect()).page });
    for (let member = 1; member < 4; member++) {
      await tap(13);
      await tap(1);
      for (let i = 0; i < 5 && (await inspect()).duty_menu > 0; i++) await tap(12);
      const preview = await inspect();
      check(`member ${member} can choose cooperative hunting`, preview.duty_menu === 0);
      await tap(1);
      check(`member ${member} hunting assignment is saved`,
        (await inspect()).game.pride.home_duties[member - 1] === "Hunt");
    }
    await tap(0);
    const strikes = [false, false, false];
    for (let i = 0; i < 100; i++) {
      const state = await inspect();
      state.game.pride.companions.forEach((c, j) => { strikes[j] ||= c.cooldown > 0; });
      if (strikes.every(Boolean)) break;
      await frames(2);
    }
    const after = await inspect();
    check("all three additional companions attack in gameplay", strikes.every(Boolean), strikes);
    check("group hunting deals real damage", after.game.animals[0].health < prey.health,
      { initialHealth: prey.health, currentHealth: after.game.animals[0].health });
    await page.locator("canvas").screenshot({ path: resolve(output, "cooperative-hunt-hud-640.png") });
    for (const zh of [true, false]) {
      await page.goto(`${url}/?playtest=1&scene=pride`);
      await ready();
      const paused = structuredClone(after.game);
      paused.pride.stores = 0;
      paused.player.hunger = 75;
      await page.evaluate(({ game, zh }) => {
        gizletInput.storage.setItem("savanna.journey", JSON.stringify({ schema: 2, settings: { zh }, game }));
      }, { game: paused, zh });
      await page.goto(`${url}/?playtest=1`);
      await ready();
      await page.evaluate(() => {
        document.documentElement.classList.add("hosted");
        window.dispatchEvent(new Event("resize"));
      });
      await page.waitForFunction(() => document.querySelector("canvas").width === 640);
      await tap(1);
      await tap(8);
      for (let i = 0; i < 3; i++) await tap(5);
      const state = await inspect();
      check(`empty food roster remains available in ${zh ? "Chinese" : "English"}`,
        state.tab === 3 && state.game.pride.stores === 0);
      await page.locator("canvas").screenshot({
        path: resolve(output, `pride-food-empty-${zh ? "zh" : "en"}-640.png`),
      });
    }
    for (const player of [{ x: 0, z: 2 }, { x: 48, z: 40 }]) {
      const defense = structuredClone(after.game);
      defense.player.pos = player;
      defense.player.health = 166;
      defense.player.hunger = 100;
      defense.player.skills[2] = 3;
      defense.pride.stores = 24;
      defense.pride.command = "Idle";
      defense.pride.home_duties = ["Idle", "Idle", "Guard"];
      defense.pride.companions[2].pos = { x: 4, z: 0 };
      defense.pride.companions[2].health = 156;
      defense.wild.encounter = { kind: "Raid", pos: { x: 0, z: -16 }, seconds: 180 };
      defense.wild.raid_checked = true;
      defense.wild.secured = [true, true, true];
      defense.wild.next_event = 600;
      const raider = structuredClone(prey);
      Object.assign(raider, { id: 300, species: "Nomad", pos: { x: 0, z: -16 },
        home: { x: 0, z: -16 }, health: 80, alert: 0, cooldown: 0, windup: 0,
        stun: 0, stagger_resist: 0, strike_path: null, charge: 0, corpse: 0 });
      defense.animals = [raider];
      await page.goto(`${url}/?playtest=1&scene=pride`);
      await ready();
      await page.evaluate(game => {
        gizletInput.storage.setItem("savanna.journey", JSON.stringify({ schema: 2, settings: { zh: true }, game }));
      }, defense);
      await page.goto(`${url}/?playtest=1`);
      await ready();
      await tap(1);
      let fighting = await inspect();
      for (let i = 0; i < 80 && fighting.game.animals.find(a => a.id === 300).health === 80; i++) {
        await frames(6);
        fighting = await inspect();
      }
      check(`camp guard attacks without movement at player ${player.x}`,
        fighting.game.animals.find(a => a.id === 300).health < 80
          && Math.hypot(fighting.x - player.x, fighting.z - player.z) < 0.02,
        { page: fighting.page, player: [fighting.x, fighting.z], raider: fighting.game.animals.find(a => a.id === 300),
          guard: fighting.game.pride.companions[2], duty: fighting.game.pride.home_duties[2], food: fighting.game.pride.stores });
      await page.reload();
      await ready();
      await tap(1);
      for (let i = 0; i < 120; i++) {
        fighting = await inspect();
        if (!fighting.game.wild.encounter) break;
        await frames(6);
      }
      check(`guard resumes and repels raid at player ${player.x}`,
        !fighting.game.wild.encounter
          && fighting.game.wild.completed === defense.wild.completed + 1
          && fighting.game.wild.failed === defense.wild.failed
          && fighting.game.player.health === 166
          && fighting.game.pride.home_duties[2] === "Guard");
      if (player.x === 0) {
        await page.evaluate(() => {
          document.documentElement.classList.add("hosted");
          window.dispatchEvent(new Event("resize"));
        });
        let returned = (await inspect()).game.pride.companions[2];
        for (let i = 0; i < 60 && Math.hypot(returned.pos.x - 4, returned.pos.z) >= 2; i++) {
          await frames(6);
          returned = (await inspect()).game.pride.companions[2];
        }
        check("guard returns to its post after combat",
          Math.hypot(returned.pos.x - 4, returned.pos.z) < 2, returned);
        await page.locator("canvas").screenshot({ path: resolve(output, "camp-guard-return-640.png") });
      }
    }
    check("browser stays error free", errors.length === 0, errors);
    return { mode: "companion hunting", checks };
  } finally {
    await context.close();
  }
}
