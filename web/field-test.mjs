import { resolve } from "node:path";

export async function testFieldActions({ page, frame, output, schema, inspect, frames, input, tap, basis, check }) {
  const origin = new URL(page.url()).origin;
  const stone = { x:-18, z:-81 };
  const distance = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
  const guard = s => s.game.animals.find(a => a.id === 120 && a.health > 0);
  function steer(s, target) {
    const dx = target.x - s.x, dz = target.z - s.z;
    const { forward, right } = basis(s);
    const length = Math.max(0.5, Math.hypot(dx, dz));
    return [(dx * right[0] + dz * right[1]) / length,
      -(dx * forward[0] + dz * forward[1]) / length, 0, 0];
  }
  const ready = () => frame.waitForFunction(
    () => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection,
  );
  async function load(scene, setup) {
    await page.goto(`${origin}/?playtest=1&scene=field-${scene}`);
    await ready();
    const {game} = await inspect();
    game.campaign.scenes_seen = 255;
    game.wild.dens_seen = [true, true, true];
    game.wild.safe_for = [600, 600, 600];
    game.wild.next_event = 600;
    game.animals = [];
    if (scene === "pact") {
      game.pride.recruited = true;
      game.pride.cub = true;
      game.pride.pos = { x:game.player.pos.x + 4, z:game.player.pos.z + 2 };
      game.player.hunger = 75;
    }
    setup(game);
    await frame.evaluate(({game, schema}) => {
      gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema, game, settings:{zh:true}}));
    }, {game,schema});
    await page.goto(`${origin}/?playtest=1`);
    await ready();
    await tap(1);
    return inspect();
  }

  async function claim(s, pact, reserve) {
    const start = s;
    let lastDodge = -Infinity;
    let pressedA = false;
    let attacked = false;
    let claimed = false;
    for (let i = 0; i < 430 && s.chapter === 17 && s.page === 1; i++) {
      const enemy = guard(s);
      let buttons = [];
      let move = [0, 0, 0, 0];
      if (enemy) {
        const d = distance(s, enemy.pos);
        const yaw = s.game.player.yaw;
        const facing = ((enemy.pos.x - s.x) * Math.sin(yaw) + (enemy.pos.z - s.z) * Math.cos(yaw)) / Math.max(d, 0.01);
        if (d > 3.3 || facing < 0.65) move = steer(s, enemy.pos);
        if (d < 5.5 && enemy.windup > 0 && enemy.windup < 0.22
            && s.time - lastDodge > 0.8 && s.game.player.stamina >= 9) {
          const [side, forward] = steer(s, enemy.pos);
          move = [-forward, side, 0, 0];
          buttons = [0];
          lastDodge = s.time;
        } else if (d < 4.1 && enemy.windup === 0 && !pressedA) {
          buttons = [1];
          attacked = true;
        }
      } else if (distance(s, stone) > 4.7) {
        move = steer(s, s.objective);
      } else if (!claimed && s.interaction === "Y  吼叫宣示领地") {
        claimed = true;
        buttons = [2];
      }
      pressedA = buttons.includes(1);
      await input(move, buttons);
      await frames(4);
      s = await inspect();
    }
    await input();
    check(`${pact}: controller claims the second spring and restores its supply`,
      s.chapter === 18 && !s.game.stats.defeats && s.game.territories[2] && claimed
      && (pact === "Shared" ? !attacked : attacked && lastDodge > -Infinity),
      { chapter:s.chapter, prompt:s.interaction, hp:s.game.player.health, guard:guard(s)?.health,
        position:[s.x,s.z], sena:s.game.pride.pos, seconds:s.time - start.time });
    check(`${pact}: opening stock and the food ledger agree`,
      s.game.pride.stores === reserve && s.food_today.gifts === reserve - start.game.pride.stores,
      { food:s.game.pride.stores, gifts:s.food_today.gifts, before:start.game.pride.stores });
    await frame.locator("canvas").screenshot({path:resolve(output, `playtest-water-${pact.toLowerCase()}.png`)});
  }

  let s = await load("water", game => { game.player.stamina = 78; });
  check("missing stamina offers drink before food", s.interaction === "X  饮水", s.interaction);
  await tap(3);
  s = await inspect();
  check("drinking at the shore fills stamina and changes X to eating",
    s.game.stats.drinks === 1 && s.game.player.stamina === 100
    && s.interaction === "X  进食" && s.game.pride.stores === 2);
  await tap(3);
  s = await inspect();
  check("at full stamina X consumes exactly one meal without leaving the shore",
    s.game.stats.drinks === 1 && s.game.campaign.meals === 1 && s.game.pride.stores === 1
    && s.interaction === "刚吃过，稍等再进食。");

  s = await load("pact", () => {});
  check("the overlap nearest the side trail offers Y only", s.interaction === "Y  标记独占水道");
  await tap(3);
  s = await inspect();
  check("pressing X on the side trail does not share water or spend food",
    s.chapter === 16 && s.game.campaign.pact === "Undecided" && s.game.pride.stores === 2);
  await tap(2);
  s = await inspect();
  check("Y confirms separate water and brings a guard to the Ash hunting ground",
    s.chapter === 17 && s.game.campaign.pact === "Separate" && Boolean(guard(s)));
  await claim(s, "Separate", 18);

  s = await load("pact", game => { game.player.pos.x = -3.8; });
  check("the overlap nearest the spring offers X only", s.interaction === "X  选择分时共饮");
  await tap(2);
  s = await inspect();
  check("roaring at the shared spring does not select the separate path",
    s.chapter === 16 && s.game.campaign.pact === "Undecided");
  await tap(3);
  s = await inspect();
  check("X confirms shared water and the Ash hunting ground has no guard",
    s.chapter === 17 && s.game.campaign.pact === "Shared" && !guard(s));
  await claim(s, "Shared", 14);
}
