import { chromium } from "playwright";
import { serve } from "./server.mjs";
import assert from "node:assert/strict";
import { mkdir, writeFile } from "node:fs/promises";
import { resolve } from "node:path";

const output = process.env.SAVANNA_MARKER_OUTPUT || "/tmp/savanna-pride-build/markers";
await mkdir(output, { recursive: true });
const server = await serve();
const url = `http://127.0.0.1:${server.address().port}`;
const browser = await chromium.launch({
  headless: true, executablePath: process.env.SAVANNA_BROWSER_EXECUTABLE,
  args: ["--enable-unsafe-swiftshader"],
});
const checks = [], captures = [], errors = [];
const dot = (a, b) => a.reduce((sum, v, i) => sum + v * b[i], 0);
const unit = a => a.map(v => v / Math.hypot(...a));
function project(s, world, width) {
  const eye = s.camera.position;
  const f = unit(s.camera.target.map((v, i) => v - eye[i]));
  const right = unit([-f[2], 0, f[0]]);
  const up = [-right[2] * f[1], right[2] * f[0] - right[0] * f[2], right[0] * f[1]];
  const delta = world.map((v, i) => v - eye[i]);
  const depth = dot(delta, f), focal = 240 / Math.tan(53 * Math.PI / 360);
  return {
    x: width / 2 + dot(delta, right) * focal / depth,
    y: 240 - dot(delta, up) * focal / depth, depth,
  };
}
function checkProjection(s, width, name) {
  const m = s.objective_marker;
  assert.ok(m && Number.isFinite(m.screen.x) && Number.isFinite(m.screen.z), name);
  if (m.overhead) {
    const expected = project(s, m.world, width);
    assert.ok(expected.depth > 0, `${name}: visible marker is in front of camera`);
    assert.ok(Math.hypot(expected.x - m.screen.x, expected.y - m.screen.z) < 0.01,
      `${name}: marker follows the perspective camera`);
  } else {
    assert.ok(m.screen.x >= 23.99 && m.screen.x <= width - 23.99
      && m.screen.z >= 23.99 && m.screen.z <= 375.01, `${name}: edge marker stays inside screen`);
    assert.ok(Math.min(Math.abs(m.screen.x - 24), Math.abs(m.screen.x - width + 24),
      Math.abs(m.screen.z - 24), Math.abs(m.screen.z - 375)) < 0.01,
    `${name}: offscreen target reaches the screen edge`);
  }
  checks.push(name);
}
try {
  for (const size of [{ width: 640, height: 480 }, { width: 1024, height: 768 }, { width: 1280, height: 720 }]) {
    const context = await browser.newContext({ viewport: size });
    const page = await context.newPage();
    page.on("pageerror", e => errors.push(e.message));
    page.on("console", message => {
      if (message.type() === "error") errors.push(message.text());
    });
    const inspect = () => page.evaluate(() => ({ ...savannaState, ...savannaInspection }));
    const ready = () => page.waitForFunction(() => globalThis.savannaInspection && savannaState.frame > 12);
    async function frames(n) {
      const start = (await inspect()).frame;
      await page.waitForFunction(n => savannaState.frame >= n, start + n);
    }
    async function tap(key) {
      await page.keyboard.down(key); await frames(3);
      await page.keyboard.up(key); await frames(3);
    }
    await page.goto(`${url}/?playtest=1`); await ready();
    const seed = structuredClone((await inspect()).game);
    const prey = structuredClone(seed.animals.find(a => a.id === 0));
    assert.ok(prey, "opening prey fixture");
    const width = size.width * 480 / size.height;
    async function load({ yaw = 0, pitch = 0.36, offset = [0, 10], species = "Gazelle", chapter = 0 } = {}) {
      // Capture mode leaves guest saves untouched while staging a checkpoint.
      await page.goto(`${url}/?scene=pride&playtest=1`); await ready();
      const game = structuredClone(seed);
      game.chapter = chapter;
      game.story.chapter = chapter;
      game.campaign.screenplay = 2;
      game.campaign.scenes_seen = 65535;
      game.campaign.steps = 0;
      game.player.pos = { x: -10, z: 2 };
      game.player.yaw = yaw;
      game.player.hunger = 90;
      game.pride.stores = 2;
      game.wild.next_event = 600;
      game.wild.raid_checked = true;
      game.animals = [structuredClone(prey)];
      Object.assign(game.animals[0], {
        species, pos: { x: -10 + offset[0], z: 2 + offset[1] },
        yaw: 0.7, alert: 0, speed: 0, phase: 0,
      });
      await page.evaluate(({ game, yaw, pitch }) => {
        gizletInput.storage.setItem("savanna.journey", JSON.stringify({
          schema: 2, game, settings: { zh: true }, view: { yaw, pitch },
        }));
      }, { game, yaw, pitch });
      await page.goto(`${url}/?playtest=1`); await ready();
      await page.locator("canvas").click(); await tap("Enter");
      await page.evaluate(() => {
        document.documentElement.classList.add("hosted");
        window.dispatchEvent(new Event("resize"));
      });
      await page.waitForFunction(size => {
        const c = document.querySelector("canvas");
        return c.width === size.width && c.height === size.height;
      }, size);
      await frames(4);
      const s = await inspect();
      assert.equal(s.page, 1);
      assert.equal(s.chapter, chapter);
      return s;
    }
    for (const [name, options] of [
      ["front", {}], ["left", { offset: [6, 10] }], ["right", { offset: [-6, 10] }],
      ["turned", { yaw: Math.PI / 2, offset: [10, 0] }],
      ["back", { offset: [0, -25] }], ["side-offscreen", { offset: [28, 2] }],
      ["high-pitch", { pitch: 0.9 }],
      ["elephant", { species: "Elephant" }], ["giraffe", { species: "Giraffe" }],
    ]) {
      let s = await load(options);
      checkProjection(s, width, `${size.width}×${size.height}: ${name}`);
      if (name === "front" || name === "turned") {
        assert.ok(s.objective_marker.overhead, `${name}: nearby animal is directly marked`);
        assert.equal(s.objective_marker.animal, 0);
        const target = s.game.animals.find(a => a.id === 0);
        assert.ok(Math.hypot(s.objective_marker.world[0] - target.pos.x,
          s.objective_marker.world[2] - target.pos.z) > 0.3, "head is ahead of body center");
      }
      if (name === "left") assert.ok(s.objective_marker.screen.x < width / 2,
        `world +X is screen-left: ${JSON.stringify({ camera: s.camera, objective: s.objective, marker: s.objective_marker })}`);
      if (name === "right") assert.ok(s.objective_marker.screen.x > width / 2,
        `world -X is screen-right: ${JSON.stringify({ camera: s.camera, objective: s.objective, marker: s.objective_marker })}`);
      if (name === "back") assert.ok(s.objective_marker.behind && !s.objective_marker.overhead,
        "behind-camera targets cannot mirror into the scene");
      if (name === "front") {
        const yaw = s.camera.yaw;
        await page.keyboard.down("KeyE"); await frames(18); await page.keyboard.up("KeyE");
        s = await inspect();
        assert.ok(Math.abs(s.camera.yaw - yaw) > 0.1, "camera turns through the mapped shoulder key");
        checkProjection(s, width, `${size.width}×${size.height}: camera rotation`);
        await frames(35); s = await inspect();
        checkProjection(s, width, `${size.width}×${size.height}: moving target`);
      }
      if (size.width === 640 && ["front", "back", "elephant", "giraffe", "side-offscreen"].includes(name)) {
        const path = resolve(output, `marker-${name}.png`);
        await page.locator("canvas").screenshot({ path });
        captures.push(path);
      }
    }
    const s = await load({ chapter: 2 });
    checkProjection(s, width, `${size.width}×${size.height}: ground objective`);
    assert.equal(s.objective_marker.animal, null, "ground tasks keep their own action coordinates");
    await context.close();
  }
  assert.deepEqual(errors, []);
  await writeFile(resolve(output, "checks.json"), JSON.stringify({ checks, captures, errors }, null, 2));
  console.log(`${checks.length} marker checks passed; ${output}`);
} finally {
  await browser.close();
  await new Promise(resolve => server.close(resolve));
}
