import { resolve } from "node:path";

export async function testEnding({ frame, output, inspect, frames, input, tap, basis, check }) {
  const distance = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
  const steer = (s, target) => {
    const dx = target.x - s.x, dz = target.z - s.z;
    const { forward, right } = basis(s);
    const d = Math.max(0.6, Math.hypot(dx, dz));
    return [(dx * right[0] + dz * right[1]) / d,
      -(dx * forward[0] + dz * forward[1]) / d, 0, 0];
  };
  const follow = async (chapter, stop = () => false, target = s => s.objective) => {
    let s = await inspect();
    let detour = null;
    for (let i = 0; i < 550 && s.page === 1 && s.chapter === chapter && s.objective && !stop(s); i++) {
      const goal = target(s);
      if (detour && distance(s, detour) < 1) detour = null;
      if (chapter === 22 && !detour && s.body_gap < 0.12) {
        const rock = s.nearest_solid;
        const dx = s.x - rock.x, dz = s.z - rock.z;
        const d = Math.max(0.01, Math.hypot(dx, dz));
        const side = (-dz * (goal.x - s.x) + dx * (goal.z - s.z)) >= 0 ? 1 : -1;
        detour = { x: s.x + (dx - dz * side * 2) / d * 2,
          z: s.z + (dz + dx * side * 2) / d * 2 };
      }
      await input(steer(s, detour || goal));
      await frames(7);
      s = await inspect();
    }
    await input();
    return s;
  };
  const summary = s => ({
    chapter:s.chapter, page:s.page, prompt:s.interaction, objective:s.objective,
    hp:s.game.player.health, stamina:s.game.player.stamina, food:s.game.pride.stores,
    defeats:s.game.stats.defeats, position:[s.x,s.z],
  });
  const capture = async name => {
    const page = frame.page();
    const before = page.viewportSize();
    await page.setViewportSize({width:640,height:480});
    async function layout(enabled) {
      await frame.evaluate(on => {
        document.documentElement.classList.toggle("hosted", on);
        window.dispatchEvent(new Event("resize"));
      }, enabled);
    }
    await layout(true);
    try {
      const canvas = frame.locator("canvas");
      await frame.waitForFunction(() => document.querySelector("canvas").width === 640
        && document.querySelector("canvas").height === 480);
      await canvas.screenshot({path:resolve(output, name)});
    } finally {
      await layout(false);
      await page.setViewportSize(before);
    }
  };
  let s = await inspect();
  async function eat() {
    await input();
    const before = await inspect();
    await tap(9);
    await tap(13);
    await tap(13);
    await tap(1);
    await tap(9);
    const after = await inspect();
    check("a preparation meal is consumed and restores health",
      after.game.campaign.meals > before.game.campaign.meals
        && after.game.player.health > before.game.player.health,
      {before:summary(before),after:summary(after)});
    return after;
  }
  if (s.chapter === 16) {
    s = await follow(16, state => state.interaction === "X  选择分时共饮", () => ({x:-52,z:-40}));
    check("the fresh expedition can choose shared water", s.interaction === "X  选择分时共饮", summary(s));
    await tap(3);
    s = await follow(17, state => state.interaction === "Y  吼叫宣示领地");
    check("the shared route reaches the claim without a fight", s.interaction === "Y  吼叫宣示领地", summary(s));
    await tap(2);
    await frame.waitForFunction(() => savannaState.chapter === 18, null, {timeout:12000});
    s = await inspect();
  }
  let meals = 0;
  while (s.chapter === 18 && s.game.player.health < 86 && s.game.pride.stores > 4 && meals < 12) {
    s = await eat();
    meals++;
  }
  check("the lion prepares at the claimed spring before the ridge journey",
    s.chapter === 18 && s.game.player.health >= 64 && !s.game.stats.defeats, summary(s));
  const claimed = s;
  s = await follow(18, state => state.interaction.includes("查看新蹄印"));
  check("the ridge tracks are reachable without pulling the slope patrols",
    s.interaction.includes("查看新蹄印") && s.game.player.health >= claimed.game.player.health - 0.02,
    summary(s));
  await tap(3);
  s = await follow(19);
  check("the hoofprints lead to a meeting on the ridge", s.chapter === 20 && !s.game.stats.defeats,
    summary(s));
  s = await follow(20, state => state.interaction.includes("分享两份食物"));
  check("the two-meal handoff is visible at the scout", s.interaction.includes("分享两份食物"), summary(s));
  await capture("playtest-ridge-rendezvous.png");

  s = await inspect();
  const prep = s;
  if (s.game.player.points > 0) {
    await tap(8);
    await tap(5);
    await tap(13);
    await tap(13);
    await tap(1);
    await tap(0);
    s = await inspect();
    check("a growth point can prepare the lion for the king", s.game.player.skills[2] > prep.game.player.skills[2], summary(s));
  }
  let meetingMeals = 0;
  while (s.game.player.health < 64 && s.game.pride.stores > 4 && meetingMeals < 12) {
    s = await eat();
    meals++;
    meetingMeals++;
  }
  check("the lion can recover at the meeting point before entering combat",
    s.game.player.health >= 61 && s.game.stats.defeats === 0, {before:summary(prep),after:summary(s),meals});
  const shared = s.food_today.shared;
  await tap(3);
  s = await inspect();
  check("sending two meals opens the ridge king illustration and posts the expense",
    s.chapter === 21 && s.page === 7 && s.food_today.shared === shared + 2, summary(s));
  await tap(0);
  s = await inspect();
  const king = state => state.game.animals.find(a => a.species === "Rival");
  const entered = s;
  let dodges = 0, counters = 0, charges = 0;
  let pressedB = false, inCharge = false;
  for (let i = 0; i < 1080 && s.chapter === 21 && s.page === 1; i++) {
    const a = king(s);
    const d = distance(s, a.pos);
    // Meals cannot be eaten during the Ridge King fight; healing is done
    // before entering the chapter.
    if (s.in_combat && s.game.player.health <= 54) {
      check("eating is unavailable while the king is attacking",
        s.interaction !== "X  进食" && s.interaction !== "X  Eat" && s.game.pride.stores > 2,
        {prompt:s.interaction, food:s.game.pride.stores});
    }
    if (a.charge > 0 && !inCharge) charges++;
    inCharge = a.charge > 0;
    const warning = a.windup > 0 && a.windup < (a.rush ? 0.72 : 0.22) || a.charge > 0 && d < 8;
    let move, buttons = [];
    if (warning) {
      const side = {x: Math.cos(a.yaw), z: -Math.sin(a.yaw)};
      const sign = (s.x-a.pos.x)*side.x + (s.z-a.pos.z)*side.z >= 0 ? 1 : -1;
      const signAwayFromWall = Math.abs(s.z - s.bounds[1]) < 4 && side.z * sign < 0 ? -sign : sign;
      move = steer(s, {x:s.x + side.x * signAwayFromWall, z:s.z + side.z * signAwayFromWall});
      if (s.game.player.jump === 0 && s.game.player.stamina >= 9 && !pressedB
          && (a.charge > 0 || a.windup < (a.rush ? 0.32 : 0.22))) {
        buttons = [0];
        dodges++;
      }
    } else {
      const yaw = s.game.player.yaw;
      const facing = ((a.pos.x - s.x) * Math.sin(yaw) + (a.pos.z - s.z) * Math.cos(yaw)) / Math.max(d, 0.01);
      move = d > 4.0 || facing < 0.66 ? steer(s, a.pos) : [0,0,0,0];
      if (d < 5.0 && a.windup === 0 && a.cooldown >= 0.65 && s.game.player.stamina >= 6) {
        buttons = [1];
        if (s.game.player.attack === 0) counters++;
      }
    }
    pressedB = buttons.includes(0);
    await input(move, buttons);
    await frames(4);
    s = await inspect();
  }
  await input();
  check("directional dodges and counterattacks beat the ridge king in his arena",
    s.chapter === 22 && s.game.boss_dead && !s.game.stats.defeats && dodges > 0 && counters > 0 && charges > 0,
    { ...summary(s), entered:summary(entered), dodges, counters, charges, meals, seconds:s.time - entered.time, king:king(s) });
  s = await follow(22, state => state.interaction.includes("让幼狮带路"));
  check("the horizon marker takes the player to the cub", s.interaction.includes("让幼狮带路"), summary(s));
  await tap(3);
  s = await follow(23);
  check("following the cub opens the final illustration without a defeat",
    s.chapter === 24 && s.page === 7 && !s.game.stats.defeats && s.game.achievements[9], summary(s));
  await capture("playtest-ending.png");
  await tap(0);
  const after = await inspect();
  check("life at the den continues after the final scene",
    after.page === 1 && after.chapter === 24 && !after.objective && after.food_plan[0] > after.food_plan[1],
    { ...summary(after), daily:after.food_plan });
}
