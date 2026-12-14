import { resolve } from "node:path";

// A playable expedition from a fresh save. The agent reads positions to steer,
// but all changes are made through mapped controller buttons and stick axes.
export async function testExpedition({ frame, output, inspect, frames, input, hold, tap, basis, check }) {
  let sample = await hold([0, 0, 0, 0], [0], 3);
  check("B jumps and spends stamina", sample.during.game.player.jump > 0 && sample.during.game.player.stamina < sample.before.game.player.stamina);
  await frames(50);
  check("jump lands", (await inspect()).game.player.jump === 0);
  sample = await hold([0, 0, 0, 0], [2], 3);
  check("Y roars", sample.during.game.stats.roars === sample.before.game.stats.roars + 1);
  sample = await hold([1, 0, 0, 0], [6]);
  check("L2 stalks slowly", sample.during.game.player.stalking && sample.during.game.player.speed < 2.2);
  sample = await hold([-1, 0, 0, 0], [7]);
  check("R2 sprints and spends stamina", sample.during.game.player.speed > 6 && sample.during.game.player.stamina < sample.before.game.player.stamina);

  async function invertSetting() {
    await tap(9);
    for (let i = 0; i < 3; i++) await tap(13);
    await tap(1);
    check("controller opens settings", (await inspect()).page === 4);
    for (let i = 0; i < 5; i++) await tap(13);
    await tap(1);
    await tap(0);
    await tap(9);
  }
  await invertSetting();
  sample = await hold([0, 0, 0, -1]);
  check("invert Y reverses only vertical camera control", sample.during.invert_y && sample.during.camera.pitch > sample.before.camera.pitch && sample.during.camera.yaw === sample.before.camera.yaw);
  await invertSetting();
  check("normal camera setting restored", !(await inspect()).invert_y);

  const distance = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
  function steer(s, target) {
    const dx = target.x - s.x, dz = target.z - s.z;
    const length = Math.hypot(dx, dz);
    const { forward, right } = basis(s);
    return [(dx * right[0] + dz * right[1]) / length, -(dx * forward[0] + dz * forward[1]) / length, 0, 0];
  }
  async function walkTo(target, tolerance = 1.3, buttons = [], observe = () => {}, keepButtons = false) {
    let s = await inspect();
    for (let i = 0; i < 160 && s.page === 1 && distance(s, target) > tolerance; i++) {
      await input(steer(s, target), buttons);
      await frames(5);
      s = await inspect();
      observe(s);
    }
    await input([0, 0, 0, 0], keepButtons ? buttons : []);
    await frames(3);
    check("walk to expedition waypoint", distance(s, target) <= tolerance,
      { target, position: [s.x, s.z], chapter: s.chapter, hp: s.game.player.health, defeats: s.game.stats.defeats,
        threats: s.game.animals.filter(a => a.health > 0 && a.alert > 0 && distance(s, a.pos) < 12)
          .map(a => [a.id, a.species, a.pos]) });
  }
  async function hunt(id, stalkFirst = false) {
    const start = await inspect();
    let staggerSeen = false;
    let knockSeen = false;
    for (let i = 0; i < 200; i++) {
      const current = await inspect();
      const target = current.game.animals.find(a => a.id === id);
      if (target.health === 0 || current.page !== 1) break;
      if (target.stun > 0) {
        staggerSeen = true;
        if (Math.hypot(target.knock.x, target.knock.z) > 0.1) knockSeen = true;
      }
      const d = distance(target.pos, current);
      const stalk = target.alert === 0;
      const withinBite = d < (stalkFirst && target.sena_hit ? 3.5 : 4.2);
      const approach = stalk ? [6] : stalkFirst && target.sena_hit ? [] : [7];
      await input(steer(current, target.pos), withinBite ? (stalk ? [1, 6] : [1]) : approach);
      await frames(4);
    }
    await input();
    await frames(3);
    const end = await inspect();
    return { end, prey: end.game.animals.find(a => a.id === id), seconds: end.time - start.time, staggerSeen, knockSeen };
  }
  // The first meal is on a short route out from the den.
  await walkTo({ x: -7, z: -6 }, 1.3, [6], () => {}, true);
  let s = await inspect();
  const prey = s.game.animals.filter(a => a.species === "Gazelle" && a.health > 0)
    .sort((a, b) => distance(a.pos, s) - distance(b.pos, s))[0];
  const hunts = s.game.stats.hunts;
  const { end, prey: hunted, seconds } = await hunt(prey.id);
  s = end;
  check("sprint, pursue and attack a live gazelle", hunted.health === 0 && s.game.stats.hunts > hunts, { seconds, health: hunted.health, stamina: s.game.player.stamina, distance: distance(hunted.pos, s) });
  // A completed hunt can still be in the return phase of the last pounce.
  // Approach the current carcass only after that animation has settled.
  await frame.waitForFunction(() => savannaInspection.game.player.attack === 0);
  s = await inspect();
  const carcass = s.game.animals.find(a => a.id === hunted.id);
  if (distance(carcass.pos, s) > 2.5) await walkTo(carcass.pos, 2.5);
  await frame.locator("canvas").screenshot({ path: resolve(output, "playtest-hunt.png") });
  await tap(3);
  s = await inspect();
  check("X collects into the shared food supply in the field",
    s.game.pride.stores === 1 && !("food" in s.game.player) && s.chapter === 1,
    { food: s.game.pride.stores, chapter: s.chapter });
  await frames(10);
  const hunger = (await inspect()).game.player.hunger;
  await tap(3);
  s = await inspect();
  check("X eats from the same supply without returning to the den",
    s.game.campaign.meals === 1 && s.game.pride.stores === 0 && s.game.player.hunger > hunger + 30 && s.chapter === 2,
    { food: s.game.pride.stores, chapter: s.chapter, hunger: s.game.player.hunger });
  check("the day's ledger records the live hunt and the actual meal",
    s.food_today.opening === 0 && s.food_today.hunted === 1 && s.food_today.player_meals === 1);
  check("the recruitment story opens after the first meal", s.page === 7 && s.story[0] === 1);
  await tap(1);
  check("the second illustration caption leaves the world paused", (await inspect()).story[1] === 1 && (await inspect()).time === s.time);
  await tap(0);

  const meet = (await inspect()).objective;
  await walkTo(meet, 4.5);
  await tap(3);
  s = await inspect();
  check("X recruits Sena after the first meal", s.chapter === 3 && s.game.pride.recruited && s.game.pride.stores === 0,
    { chapter: s.chapter, food: s.game.pride.stores, position: [s.x, s.z] });
  const invitation = s.objective;
  if (!invitation.label.includes("L2")) await walkTo(invitation, 2.5);
  s = await inspect();
  const zebra = s.game.animals.find(a => a.id === 103);
  check("the next marker leads to a live zebra without a second food chore",
    zebra.health === 64 && zebra.alert === 0 && s.objective.label.includes("L2") &&
    distance(s, zebra.pos) < 19 && distance(s, zebra.pos) > 10,
    { distance: distance(s, zebra.pos), invitation, objective: s.objective, food: s.game.pride.stores, alert: zebra.alert });
  for (let i = 0; i < 48; i++) {
    s = await inspect();
    if (s.game.pride.pos.z > zebra.pos.z + 3) break;
    await frames(5);
  }
  check("Sena moves to the far side while the zebra is unaware", s.game.pride.pos.z > zebra.pos.z + 3 &&
    s.game.pride.stores === 0 && s.game.animals.find(a => a.id === zebra.id).alert === 0,
    { sena: s.game.pride.pos, zebra: zebra.pos });
  // Releasing L2 here startles the zebra. The player still has a chance
  // to finish the hunt after Sena intercepts it.
  await walkTo(zebra.pos, 8.5, [6]);
  s = await inspect();
  check("letting go of L2 early startles the zebra", s.game.animals.find(a => a.id === zebra.id).alert > 0);
  for (let i = 0; i < 22; i++) {
    const [side, forward] = steer(s, zebra.pos);
    const angle = Math.atan2(side, -forward);
    if (Math.abs(angle) < 0.14) break;
    await input([0, 0, Math.sign(angle), 0]);
    await frames(5);
    s = await inspect();
  }
  await input();
  // Use the same full screen layout as the embedded player for the capture.
  const captureLayout = enabled => frame.evaluate(on => {
    document.documentElement.classList.toggle("hosted", on);
    window.dispatchEvent(new Event("resize"));
  }, enabled);
  await captureLayout(true);
  await frames(6);
  try {
    const canvas = frame.locator("canvas");
    check("ambush capture uses the handheld resolution",
      await canvas.evaluate(c => c.width === 640 && c.height === 480));
    await canvas.screenshot({ path: resolve(output, "playtest-sena-ambush.png") });
  } finally {
    await captureLayout(false);
  }
  await frames(3);
  const ambush = await hunt(zebra.id, true);
  s = ambush.end;
  check("a nonlethal hit staggers the prey and applies a knockback impulse",
    ambush.staggerSeen && ambush.knockSeen,
    { staggerSeen: ambush.staggerSeen, knockSeen: ambush.knockSeen });
  check("a real co-op hunt advances the journey with an empty store", ambush.prey.health === 0 && ambush.prey.sena_hit &&
    s.game.stats.cooperative_hunts === 1 && s.chapter === 4 && s.game.pride.stores === 0,
    { health: ambush.prey.health, helped: ambush.prey.sena_hit, chapter: s.chapter, seconds: ambush.seconds,
      time:s.time, page:s.page, hp:s.game.player.health, stamina: s.game.player.stamina,
      threats:s.game.animals.filter(a => a.alert > 0 && a.health > 0 && distance(s, a.pos) < 12)
        .map(a => [a.id, a.species, a.home]) });
  if (distance(ambush.prey.pos, s) >= 3.8) await walkTo(ambush.prey.pos, 2.5);
  await tap(3);
  check("X collects both meals from the marked zebra", (await inspect()).game.pride.stores === 2);
  await walkTo({ x: -20, z: 5 });
  await walkTo({ x: -5, z: 3 });
  await walkTo((await inspect()).objective, 4.5);
  await tap(3);
  s = await inspect();
  check("returning to Sena opens the den agreement", s.chapter === 5,
    { page: s.page, chapter: s.chapter, position: [s.x, s.z] });
  if (s.page === 7) await tap(0);
  await walkTo({ x: 0, z: 3 });
  await frame.locator("canvas").screenshot({ path: resolve(output, "playtest-home.png") });

  // Walk into the nearest solid (a den boulder near camp) and hold pressure:
  // the agent body must stop on its surface instead of clipping through.
  s = await inspect();
  for (let i = 0; i < 120; i++) {
    s = await inspect();
    if (s.body_gap < 0.06) break;
    await input(steer(s, { x: s.nearest_solid.x, z: s.nearest_solid.z }));
    await frames(4);
  }
  await input();
  await frames(3);
  const contact = await inspect();
  check("lion's full body stops at the rock surface", contact.body_clear && contact.body_gap >= -0.001 && contact.body_gap < 0.06, { gap:contact.body_gap, center:contact.nearest_solid });
  await input(steer(contact, { x: contact.nearest_solid.x, z: contact.nearest_solid.z }));
  await frames(12);
  await input();
  await frames(3);
  const pushing = await inspect();
  check("holding into the rock never penetrates it", pushing.body_clear && pushing.body_gap >= -0.001, { contact: contact.body_gap, pushing: pushing.body_gap });
  await frame.locator("canvas").screenshot({ path: resolve(output, "playtest-rock-contact.png") });

  // The opening journey cannot reach the eastern waterhole yet.
  const [limitX] = (await inspect()).access;
  function easternBodyLimit(state) {
    const ridge = state.access_ridges[0];
    if (!ridge) return state.access[0];
    const low = state.z + state.body_extents[0][1];
    const high = state.z + state.body_extents[1][1];
    const at = z => {
      const index = Math.max(0, Math.min(ridge.length - 1,
        (z - ridge[0].z) / (ridge.at(-1).z - ridge[0].z) * (ridge.length - 1)));
      const a = ridge[Math.floor(index)], b = ridge[Math.min(Math.floor(index) + 1, ridge.length - 1)];
      return a.x + (b.x - a.x) * (index - Math.floor(index));
    };
    return Math.min(at(low), at(high), ...ridge.filter(p => p.z >= low && p.z <= high).map(p => p.x));
  }
  await walkTo({ x: 17, z: 0 });
  for (let i = 0; i < 130; i++) {
    s = await inspect();
    if (easternBodyLimit(s) - s.x - s.body_extents[1][0] < 0.05) break;
    await input(steer(s, { x: limitX, z: s.z }), [7]);
    await frames(5);
  }
  await input();
  await frames(3);
  const wall = await inspect();
  const curvedLimit = easternBodyLimit(wall);
  check("locked eastern bank keeps the whole body inside", wall.body_clear && wall.x + wall.body_extents[1][0] <= curvedLimit + 0.02 && wall.x + wall.body_extents[1][0] >= curvedLimit - 0.15, { x: wall.x, extent:wall.body_extents[1][0], limit: curvedLimit });
  await input(steer(wall, { x: limitX + 10, z: wall.z }), [7]);
  await frames(15);
  await input();
  await frames(3);
  const held = await inspect();
  check("pushing the ridge face keeps the agent stable", Math.abs(held.x - wall.x) < 0.03, { wall: wall.x, held: held.x });
  await frame.locator("canvas").screenshot({ path: resolve(output, "playtest-boundary.png") });

  // Follow the main route from the den to the first territory. Only the
  // position and combat cue are observed; damage, progress and stores all
  // come from the same buttons a player uses.
  await walkTo({ x: 16, z: 5 });
  await walkTo({ x: 1, z: 16 });
  const trial = await inspect();
  const guard = state => state.game.animals.find(a => a.id === 105);
  check("the first territory marks its living guard", trial.chapter === 5
    && distance(trial.objective, guard(trial).pos) < 0.01, { objective: trial.objective });
  let attacked = false;
  let heldAttack = false;
  const stone = { x: -18, z: 28 };
  for (let i = 0; i < 280; i++) {
    s = await inspect();
    const target = guard(s);
    if (!target || target.health === 0 || s.page !== 1) break;
    const d = distance(s, target.pos);
    const move = steer(s, target.pos);
    const bite = d < 4.1 && !heldAttack;
    attacked ||= bite;
    heldAttack = bite;
    await input(d > 2.8 || bite ? move : [0, 0, 0, 0], bite ? [1] : []);
    await frames(4);
  }
  await input();
  await frames(4);
  s = await inspect();
  // The fixed melee encounter in combat-test.mjs checks the warning and B
  // response; a live guard here can also be interrupted before it strikes.
  check("the first territory guard can be beaten with A",
    attacked && guard(s).health === 0 && s.game.player.health > 0,
    { attacked, playerHp: s.game.player.health, guardHp: guard(s).health,
      seconds: s.time - trial.time, position: [s.x, s.z] });
  check("the gold marker returns to the stone after the guard falls",
    distance(s.objective, stone) < 0.01 && s.objective.label.includes("Y"));
  await walkTo(s.objective, 5);
  if (!(await inspect()).interaction.includes("Y")) await frames(30);
  await tap(2);
  s = await inspect();
  check("Y at the stone opens the east bank and its illustrated chapter",
    s.chapter === 6 && s.game.territories[0] && s.access[0] === s.bounds[0] && s.page === 7,
    { chapter: s.chapter, page: s.page, range: s.access, position: [s.x, s.z], context: s.interaction });
  await tap(0);
  let lastHealth = (await inspect()).game.player.health;
  const shoreStartHealth = lastHealth;
  const travelHits = [];
  function observeCrossing(state) {
    const hp = state.game.player.health;
    if (hp < lastHealth - 0.1) {
      travelHits.push({
        lost: Math.round(lastHealth - hp),
        position: [state.x, state.z],
        nearby: state.game.animals
          .filter(a => a.health > 0 && ["Hyena", "Nomad", "Warthog", "Buffalo"].includes(a.species)
            && distance(state, a.pos) < 6)
          .map(a => ({ id: a.id, species: a.species, fromHome: Math.round(distance(a.pos, a.home)), cooldown: a.cooldown })),
      });
    }
    lastHealth = hp;
  }
  const pass = (await inspect()).objective;
  check("the first crossing points to the meadow trail", pass.label.includes("草甸"), { objective: pass });
  await walkTo(pass, 1.6, [], observeCrossing);
  const shore = (await inspect()).objective;
  check("the path marker hands off to the drinkable bank", shore.label.includes("饮水")
    && shore.x > pass.x && shore.z < pass.z);
  await walkTo(shore, 1.8, [], observeCrossing);
  s = await inspect();
  check("the new objective leads through the former boundary to drinkable water",
    s.x > limitX && s.interaction.includes("饮水") && s.game.player.health >= shoreStartHealth - 17.1,
    { position: [s.x, s.z], context: s.interaction, shoreStartHealth, shoreHealth: s.game.player.health, travelHits });
  await tap(3);
  s = await inspect();
  check("X at the lake fills stamina and points to the cub’s tracks",
    s.chapter === 7 && s.game.stats.drinks === trial.game.stats.drinks + 1
    && s.game.player.stamina > 95 && s.game.stats.defeats === 0,
    { chapter: s.chapter, health: s.game.player.health, stamina: s.game.player.stamina, food: s.game.pride.stores });
  await captureLayout(true);
  await frames(6);
  try {
    const canvas = frame.locator("canvas");
    await canvas.screenshot({ path: resolve(output, "playtest-east-bank.png") });
  } finally {
    await captureLayout(false);
  }

  // Continue the same save from the water to the cub, without fighting or
  // changing the state of the guards.
  const waterStop = await inspect();
  await walkTo(waterStop.objective, 4.5, [6]);
  s = await inspect();
  check("the shoreline tracks lead into the cub rescue",
    s.chapter === 8, { chapter: s.chapter, position: [s.x, s.z], objective: s.objective });
  const rescueHint = s.objective.label;
  const cub = { x: 65, z: -30 };
  check("rescue guidance asks for L2 before offering X", rescueHint.includes("L2")
    && !s.interaction.includes("X  救援幼狮"));
  for (let i = 0; i < 150 && s.page === 1 && !s.interaction.includes("X  救援幼狮"); i++) {
    await input(steer(s, cub), [6]);
    await frames(4);
    s = await inspect();
  }
  await input([0, 0, 0, 0], [6]);
  await frames(3);
  const poised = await inspect();
  const cubGuards = state => state.game.animals.filter(a => a.id === 4 || a.id === 5);
  check("the marked approach allows a quiet rescue with both hyenas alive",
    poised.interaction.includes("X  救援幼狮") && cubGuards(poised).every(a => a.health > 0 && a.alert === 0)
    && poised.game.player.health >= waterStop.game.player.health
    && poised.game.stats.hyenas === waterStop.game.stats.hyenas,
    { hint: rescueHint, prompt: poised.interaction, hp: poised.game.player.health, position: [poised.x, poised.z],
      guards: cubGuards(poised).map(a => ({ alert: a.alert, hp: a.health, pos: a.pos })) });
  await captureLayout(true);
  await frames(6);
  try {
    const canvas = frame.locator("canvas");
    await canvas.screenshot({ path: resolve(output, "playtest-cub-rescue.png") });
  } finally {
    await captureLayout(false);
  }
  await input([0, 0, 0, 0], [6, 3]);
  await frames(3);
  await input();
  await frames(3);
  s = await inspect();
  check("X rescues the cub, opens its story and preserves the food supply",
    s.chapter === 9 && s.game.pride.cub && s.page === 7
      && s.game.pride.stores === waterStop.game.pride.stores,
    { chapter: s.chapter, story: s.story, health: s.game.player.health, food: s.game.pride.stores });
  await tap(0);

  async function stayWithGuide(chapter, endPrompt = "") {
    let state = await inspect();
    const start = state.time;
    let largestGap = 0;
    for (let i = 0; i < 480 && state.chapter === chapter && state.page === 1; i++) {
      if (endPrompt && state.interaction.includes(endPrompt)) break;
      const d = distance(state, state.objective);
      largestGap = Math.max(largestGap, distance(state, state.game.campaign.guide));
      const move = d > 0.4 ? steer(state, state.objective) : [0, 0, 0, 0];
      await input(move);
      await frames(6);
      state = await inspect();
    }
    await input();
    await frames(3);
    const end = await inspect();
    return { end, seconds: end.time - start, largestGap };
  }
  s = await inspect();
  const ravineDeparture = s;
  await walkTo(s.objective, 4.5, [6]);
  s = await inspect();
  check("the rescue leads to a readable invitation to meet Nara",
    s.chapter === 9 && s.interaction.includes("接应纳拉") && s.game.player.health >= ravineDeparture.game.player.health,
    { context: s.interaction, departureHp: ravineDeparture.game.player.health, hp: s.game.player.health });
  await tap(3);
  const outward = await stayWithGuide(9);
  s = outward.end;
  const reedGuard = state => state.game.animals.filter(a => a.id >= 210 && a.id < 220 && a.health > 0 && !a.departure);
  check("Nara leads to the ford and the three crossing guards are present",
    s.chapter === 10 && reedGuard(s).length === 3,
    { chapter: s.chapter, seconds: outward.seconds, largestGap: outward.largestGap,
      position: [s.x, s.z], hp: s.game.player.health, food: s.game.pride.stores, enemies: reedGuard(s).length });
  if (s.game.player.health < 64 && s.game.player.points > 0) {
    const before = s.game.player;
    await tap(8);
    for (let i = 0; i < 4 && (await inspect()).tab !== 2; i++) await tap(5);
    await tap(13);
    await tap(13);
    for (let i = 0; i < 2; i++) {
      const player = (await inspect()).game.player;
      if (player.health >= 64 || player.points === 0) break;
      await tap(1);
    }
    const trained = (await inspect()).game.player;
    check("earned Guardian points prepare a wounded lion for the ford",
      trained.points < before.points && trained.skills[2] > before.skills[2]
        && trained.health > before.health,
      { before: before.health, after: trained.health, pointsSpent: before.points - trained.points });
    await tap(0);
    s = await inspect();
  }
  const fightStart = s;
  let lastDodge = -Infinity;
  let attackedLastFrame = false;
  let dodges = 0;
  let presses = 0;
  let combatMeal = false;
  for (let i = 0; i < 570 && s.page === 1 && reedGuard(s).length; i++) {
    if (!combatMeal && s.game.player.health <= 29 && s.game.pride.stores >= 2
      && s.game.wild.meal_cooldown === 0) {
      const before = s;
      await input();
      await tap(9);
      await tap(13);
      await tap(13);
      await tap(1);
      const recovered = await inspect();
      check("a shared meal restores health without giving up Sena’s help",
        recovered.game.player.health >= before.game.player.health + 10
          && recovered.game.pride.stores === before.game.pride.stores - 1,
        { before: before.game.player.health, after: recovered.game.player.health });
      await tap(9);
      s = await inspect();
      combatMeal = true;
    }
    const enemies = reedGuard(s).sort((a, b) => distance(s, a.pos) - distance(s, b.pos));
    const enemy = enemies[0];
    const d = distance(s, enemy.pos);
    const yaw = s.game.player.yaw;
    const facing = ((enemy.pos.x - s.x) * Math.sin(yaw) + (enemy.pos.z - s.z) * Math.cos(yaw)) / d;
    let move = d > 3.4 || facing < 0.68 ? steer(s, enemy.pos) : [0, 0, 0, 0];
    let buttons = [];
    const swing = enemies.find(a => a.windup > 0 && a.windup < 0.22 && distance(s, a.pos) < 5.5);
    if (s.objective?.label.includes("吼退负伤守卫")) {
      buttons = [2];
    } else if (swing && s.time - lastDodge > 0.8 && s.game.player.stamina >= 9) {
      const away = steer(s, swing.pos);
      move = [-away[1], away[0], 0, 0];
      buttons = [0];
      lastDodge = s.time;
      dodges++;
    } else if (d < 4 && !attackedLastFrame && !enemies.some(a => a.windup > 0 && distance(s, a.pos) < 5)) {
      buttons = [1];
      presses++;
    }
    attackedLastFrame = buttons.includes(1);
    await input(move, buttons);
    await frames(4);
    s = await inspect();
  }
  await input();
  await frames(3);
  s = await inspect();
  check("the crossing can be won with directional dodges and pounces on the same save",
    s.page === 1 && reedGuard(s).length === 0 && presses > 0 && dodges > 0 && !s.game.stats.defeats,
    { seconds: s.time - fightStart.time, startHp: fightStart.game.player.health, hp: s.game.player.health,
      stamina: s.game.player.stamina, presses, dodges, combatMeal, defeats: s.game.stats.defeats,
      position: [s.x, s.z], remaining: reedGuard(s).map(a => [a.id, a.health]) });
  if (s.chapter === 10) {
    await walkTo(s.objective, 4.5);
    for (let i = 0; i < 70 && !(await inspect()).interaction.includes("Y"); i++) await frames(6);
    await tap(2);
  }
  s = await inspect();
  check("claiming the ford opens the supply escort",
    s.chapter === 11 && s.game.territories[1], { chapter: s.chapter, context: s.interaction });
  check("Nara stays at the crossing through the fight and handoff",
    distance(s.game.campaign.guide, fightStart.game.campaign.guide) < 2,
    { waiting: fightStart.game.campaign.guide, leaving: s.game.campaign.guide });
  const homeward = await stayWithGuide(11, "接应纳拉");
  s = homeward.end;
  const food = s.game.pride.stores;
  const gifts = s.food_today.gifts;
  check("Nara reaches the den with the real supplies",
    s.interaction.includes("接应纳拉") && distance(s.game.campaign.guide, {x: 0, z: 8}) < 9,
    { seconds: homeward.seconds, position: [s.x, s.z], guide: s.game.campaign.guide, hp: s.game.player.health });
  await tap(3);
  s = await inspect();
  check("the first supply run records five meals and opens the ridge trail",
    s.chapter === 12 && s.page === 7 && s.game.pride.stores === food + 5
      && s.food_today.gifts === gifts + 5 && s.access[1] < -34 && s.food_plan[0] > 0,
    { chapter: s.chapter, food: s.game.pride.stores, gifts: s.food_today.gifts, plan: s.food_plan });
  if (s.page === 7) await tap(0);

  await tap(8);
  for (let i = 0; i < 4 && (await inspect()).tab !== 3; i++) await tap(5);
  const ridgeRoster = await inspect();
  check("the first hunter gives six meals a day against eight needed",
    ridgeRoster.page === 3 && ridgeRoster.tab === 3
      && ridgeRoster.food_plan[0] === 6 && ridgeRoster.food_plan[1] === 8);
  await tap(1);
  await tap(13);
  const ridgePreview = await inspect();
  check("stationing Sena as a hunter balances food but gives up her company",
    ridgePreview.duty_forecast?.[0] === 8 && ridgePreview.duty_forecast?.[1] === 8
      && ridgePreview.game.pride.command === "Hunt"
      && ridgePreview.game.pride.stores === ridgeRoster.game.pride.stores);
  await tap(0);
  await tap(0);

  // Continue into the ridge using only the chapter marker.
  const ridgeStart = await inspect();
  const ridgeVisits = [];
  async function followRidge(chapter, ready = () => false) {
    let state = await inspect();
    for (let i = 0; i < 560 && state.chapter === chapter && state.page === 1 && !ready(state); i++) {
      if (!state.objective) break;
      if (!ridgeVisits.some(p => distance(p, state.objective) < 0.05)) {
        ridgeVisits.push(state.objective);
      }
      const d = distance(state, state.objective);
      await input(d > 0.35 ? steer(state, state.objective) : [0, 0, 0, 0], d < 15 && chapter !== 15 ? [6] : []);
      await frames(6);
      state = await inspect();
    }
    await input();
    await frames(3);
    return inspect();
  }
  s = await followRidge(12);
  check("the new ridge trail leads from camp to Splitrock without a forced return",
    s.chapter === 13 && !s.game.stats.defeats && ridgeVisits.length >= 2,
    { chapter: s.chapter, hp: s.game.player.health, startHp: ridgeStart.game.player.health,
      position: [s.x, s.z], visited: ridgeVisits });
  check("the first clue is the painted rock and the second is the wet trail",
    ridgeVisits[0].label.includes("彩绘岩") && ridgeVisits[1].label.includes("水痕"));
  s = await followRidge(13, state => state.interaction.includes("观察守泉者"));
  check("the overlook gives the observation prompt outside the spring bank",
    s.chapter === 13 && s.interaction.includes("观察守泉者") && s.body_clear,
    { chapter: s.chapter, hp: s.game.player.health, position: [s.x, s.z], prompt: s.interaction });
  await tap(3);
  s = await inspect();
  check("observing the spring keeper opens the illustrated choice setup",
    s.chapter === 14 && s.page === 7 && s.game.campaign.pact === "Undecided");
  await tap(0);
  s = await followRidge(14);
  check("both spring routes can be scouted from the same journey",
    s.chapter === 15 && !s.game.stats.defeats && s.game.pride.stores > 0,
    { chapter: s.chapter, hp: s.game.player.health, food: s.game.pride.stores, visited: ridgeVisits });
  s = await followRidge(15);
  check("walking behind the zebra reaches the pact without a reload",
    s.chapter === 16 && s.game.campaign.pact === "Undecided" && !s.game.stats.defeats,
    { chapter:s.chapter, hp:s.game.player.health, food:s.game.pride.stores, objective:s.objective });
  const atBend = s.game.animals.find(a => a.id === 118);
  await frames(40);
  const leaving = (await inspect()).game.animals.find(a => a.id === 118);
  check("the same zebra walks away after the chapter turns over",
    Boolean(atBend?.departure && leaving?.departure && distance(atBend.pos, leaving.pos) > 1),
    { atBend: atBend?.pos, leaving: leaving?.pos });
}
