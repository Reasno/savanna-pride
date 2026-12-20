import { resolve } from "node:path";

// Scene fixtures supply deterministic starting saves. Everything after
// resuming the save uses the same controller as the opening expedition.
export async function testEncounters({ page, frame, output, schema, inspect, frames, input, tap, basis, check }) {
  const origin = new URL(page.url()).origin;
  const ready = () => frame.waitForFunction(
    () => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection,
  );
  const distance = (s, p) => Math.hypot(p.x - s.x, p.z - s.z);
  const guards = s => s.game.animals.filter(a => a.id >= 300 && a.id < 310 && a.health > 0);
  function steer(s, p, side = false) {
    let x = p.x - s.x, z = p.z - s.z;
    if (side) [x, z] = [z, -x];
    const length = Math.hypot(x, z) || 1;
    const { forward, right } = basis(s);
    return [(x * right[0] + z * right[1]) / length, -(x * forward[0] + z * forward[1]) / length, 0, 0];
  }
  async function load(scene) {
    await page.goto(`${origin}/?playtest=1&scene=encounter-${scene}`);
    await ready();
    const {game, food_capacity} = await inspect();
    game.campaign.scenes_seen = 131071;
    game.wild.dens_seen = [true, true, true];
    game.wild.safe_for = [600, 600, 600];
    game.discoveries = [true, true, true, true, true, true];
    game.animals = guards({game});
    game.player.hunger = 90;
    if (scene === "carcass") {
      game.player.skills[0] = 5;
      game.pride.stores = food_capacity - 1;
    } else {
      // Resume outside the guards' standing detection range.
      game.player.pos.z += 6;
    }
    await frame.evaluate(({game, schema}) => {
      gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema, game, settings:{zh:true}}));
    }, {game, schema});
    await page.goto(`${origin}/?playtest=1`);
    await ready();
    await tap(1);
    const s = await inspect();
    check(`${scene} is active after resuming`, s.page === 1 && guards(s).length === 2,
      {page:s.page,guards:guards(s).length,encounter:s.game.wild.encounter,notices:s.notices});
    return s;
  }
  let s = await load("rescue");
  let site = s.game.wild.encounter.pos;
  for (let i = 0; i < 65 && distance(s, site) > 5.8; i++) {
    await input(steer(s, site), [6]);
    await frames(6);
    s = await inspect();
  }
  await input([0,0,0,0], [6]);
  await frames(3);
  s = await inspect();
  for (let i = 0; i < 90 && s.interaction !== "X  救援雌狮"; i++) {
    await frames(12);
    s = await inspect();
  }
  check("L2 approach offers rescue while the two hyenas are alive and unaware",
    s.interaction === "X  救援雌狮" && guards(s).length === 2 && guards(s).every(a => a.alert === 0),
    { distance: distance(s, site), prompt: s.interaction, guards: guards(s).map(a => a.alert),
      lioness:s.game.wild.rescue_lioness, marker:s.purple_marker });
  await frame.locator("canvas").screenshot({ path: resolve(output, "playtest-rescue-stealth.png") });
  const rescued = s.game.wild.completed;
  await input([0,0,0,0], [6,3]);
  await frames(4);
  await input();
  await frames(3);
  s = await inspect();
  check("L2 and X complete the rescue without combat or spending food",
    s.game.wild.completed === rescued + 1 && !s.game.wild.encounter && s.game.stats.hunts === 0
    && s.game.pride.stores === 6 && guards(s).length === 2);

  s = await load("carcass");
  site = s.game.wild.encounter.pos;
  const completed = s.game.wild.completed;
  for (let i = 0; i < 260 && guards(s).length; i++) {
    const target = guards(s).sort((a,b) => distance(s,a.pos) - distance(s,b.pos))[0];
    const dodge = target.windup > 0 && target.windup < 0.15;
    await input(steer(s, target.pos, dodge), dodge ? [0] : [1]);
    await frames(4);
    s = await inspect();
  }
  for (let i = 0; i < 80 && distance(s, site) > 5.5; i++) {
    await input(steer(s, site));
    await frames(5);
    s = await inspect();
  }
  await input();
  await frames(3);
  s = await inspect();
  check("the contested carcass is ready after defeating the scavengers",
    s.interaction === "X  收集猎物" && guards(s).length === 0 && s.game.stats.defeats === 0,
    { distance: distance(s, site), prompt: s.interaction, health: s.game.player.health });
  await frame.locator("canvas").screenshot({ path: resolve(output, "playtest-carcass-ready.png") });
  const food = s.game.pride.stores;
  const expectedMeals = Math.min(3, s.food_capacity - food);
  await tap(3);
  s = await inspect();
  check("X collects up to three meals within the current capacity and completes the hunt",
    !s.game.wild.encounter && s.game.pride.stores === food + expectedMeals
    && s.game.pride.stores <= s.food_capacity && s.game.wild.completed === completed + 1,
    { food, stores: s.game.pride.stores, capacity: s.food_capacity });
}
