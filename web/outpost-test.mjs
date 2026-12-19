import { resolve } from "node:path";

export async function testOutpost({ page, frame, output, schema, inspect, frames, input, tap, basis, check }) {
  const origin = new URL(page.url()).origin;
  const ready = () => frame.waitForFunction(
    () => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection,
  );
  const den = {x:-64,z:-8};
  const distance = (s, p) => Math.hypot(s.x - p.x, s.z - p.z);
  const guards = s => s.game.animals.filter(a => a.id >= 200 && a.id < 210 && a.health > 0 && !a.departure);
  const still = [0,0,0,0];
  function steer(s, p) {
    const {forward,right} = basis(s);
    const x = p.x - s.x, z = p.z - s.z;
    const d = Math.max(Math.hypot(x,z), 0.5);
    return [(x*right[0] + z*right[1])/d, -(x*forward[0] + z*forward[1])/d, 0, 0];
  }
  async function capture(name) {
    const viewport = page.viewportSize();
    await page.setViewportSize({width:640,height:480});
    const layout = on => frame.evaluate(enabled => {
      document.documentElement.classList.toggle("hosted", enabled);
      window.dispatchEvent(new Event("resize"));
    }, on);
    await layout(true);
    try {
      await frame.waitForFunction(() => document.querySelector("canvas").width === 640
        && document.querySelector("canvas").height === 480);
      await frame.locator("canvas").screenshot({path:resolve(output,name)});
    } finally {
      await layout(false);
      await page.setViewportSize(viewport);
    }
  }
  await page.goto(`${origin}/?playtest=1&scene=outpost`);
  await ready();
  const {game} = await inspect();
  game.campaign.scenes_seen = 255;
  game.animals = game.animals.filter(a => a.id >= 200 && a.id < 230);
  await frame.evaluate(({game,schema}) => {
    gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema, game, settings:{zh:true}}));
  },{game,schema});
  await page.goto(`${origin}/?playtest=1`);
  await ready();
  await tap(1);
  let s = await inspect();
  check("three hostile outposts expose the den to a 30 percent raid chance",
    s.page === 1 && guards(s).length === 2 && s.raid_chance === 30 && !s.game.wild.secured[0]);
  const before = s;
  let lastDodge = -Infinity, dodges = 0, retreats = 0;
  for (let i = 0; i < 500 && s.page === 1 && guards(s).length; i++) {
    const enemies = guards(s).sort((a,b) => distance(s,a.pos) - distance(s,b.pos));
    const enemy = enemies[0];
    const d = distance(s,enemy.pos);
    const yaw = s.game.player.yaw;
    const facing = ((enemy.pos.x-s.x)*Math.sin(yaw) + (enemy.pos.z-s.z)*Math.cos(yaw))/Math.max(d,0.01);
    const strike = enemies.find(a => a.windup > 0 && a.windup < 0.22 && distance(s,a.pos) < 5.2);
    let move = d > 3.45 || facing < 0.67 ? steer(s,enemy.pos) : still;
    let buttons = [];
    if (enemies.some(a => a.health <= 50 && distance(s,a.pos) < 16)
        && s.game.player.roar === 0 && s.game.player.stamina >= 20) {
      buttons = [2];
      retreats++;
    } else if (strike && s.time-lastDodge > 0.8 && s.game.player.stamina >= 9) {
      const [side,forward] = steer(s,strike.pos);
      move = [-forward,side,0,0];
      buttons = [0];
      dodges++;
      lastDodge = s.time;
    } else if (d < 4.1 && !enemies.some(a => a.windup > 0 && distance(s,a.pos) < 5)) {
      buttons = [1];
    }
    await input(move, buttons);
    await frames(4);
    s = await inspect();
  }
  await input();
  check("dodges, bites and roars clear a live outpost",
    guards(s).length === 0 && !s.game.stats.defeats && retreats > 0 && dodges > 0 && s.raid_chance === 20,
    { hp:s.game.player.health, guards:guards(s).map(a => a.health), retreats, dodges, seconds:s.time-before.time });
  for (let i = 0; i < 140 && s.interaction !== "Y  宣示据点"; i++) {
    await input(distance(s,den) >= 5 ? steer(s,den) : still);
    await frames(5);
    s = await inspect();
  }
  await input();
  check("the cleared outpost advertises Y before it is secured",
    s.interaction === "Y  宣示据点" && s.game.wild.safe_for[0] > 0 && !s.game.wild.secured[0],
    { position:[s.x,s.z], prompt:s.interaction });
  await capture("playtest-outpost-clear.png");
  await tap(2);
  s = await inspect();
  check("Y secures the outpost without changing food or main progress",
    s.game.wild.secured[0] && s.game.wild.safe_for[0] === 0 && s.raid_chance === 20
      && s.game.pride.stores === before.game.pride.stores && s.chapter === before.chapter);
  await tap(8);
  await tap(1);
  await capture("playtest-outpost-atlas.png");
  await tap(0);
  await page.reload();
  await ready();
  await tap(1);
  s = await inspect();
  check("the secured outpost stays clear and keeps the lower raid chance after reload",
    s.game.wild.secured[0] && guards(s).length === 0 && s.raid_chance === 20);
}
