import { resolve } from "node:path";

export async function testCombatCues({ page, frame, output, schema, inspect, frames, input, tap, basis, check }) {
  const origin = new URL(page.url()).origin;
  const boss = s => s.game.animals.find(a => a.species === "Rival");
  const ready = () => frame.waitForFunction(
    () => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection,
  );
  async function load(scene, faceAway = false, observe = false) {
    await page.goto(`${origin}/?playtest=1&scene=combat-${scene}`);
    await ready();
    const {game} = await inspect();
    game.campaign.scenes_seen = 255;
    game.wild.dens_seen = [true, true, true];
    game.wild.safe_for = [600, 600, 600];
    if (faceAway) game.player.yaw = 0;
    await frame.evaluate(({game, schema}) => {
      gizletInput.storage.setItem("savanna.journey", JSON.stringify({schema, game, settings:{zh:true}}));
    }, {game,schema});
    await page.goto(`${origin}/?playtest=1`);
    await ready();
    if (observe) await frame.evaluate(() => {
      // Latch the short-lived parts of the attack as the game reports them.
      // Capturing a screenshot can take longer than the whole charge.
      let sample = globalThis.savannaInspection;
      const trace = globalThis.combatTrace = {};
      Object.defineProperty(globalThis, "savannaInspection", {
        configurable: true,
        get: () => sample,
        set(next) {
          sample = next;
          const state = globalThis.savannaState;
          if (state.page !== 1) return;
          const king = next.game.animals.find(a => a.species === "Rival");
          if (!king) return;
          if (king.windup > 0) trace.warning ??= { ...state, ...next };
          if (king.charge > 0) trace.charged = true;
          if (trace.charged && king.charge === 0 && king.cooldown > 1.3) {
            trace.recovery ??= { health: next.game.player.health };
          }
        },
      });
    });
    await tap(1);
    return inspect();
  }
  const stopped = () => frame.waitForFunction(() =>
    globalThis.savannaInspection?.game.animals.some(a => a.species === "Rival" && a.charge === 0 && a.cooldown > 1.3));

  await load("charge", true, true);
  let s = await frame.evaluate(() => globalThis.combatTrace.warning);
  const {forward} = basis(s);
  check("the fixed warning works while the charging king is behind the camera",
    s.combat_prompt?.includes("侧闪冲锋") && s.combat_bearing === "身后来袭"
    && (boss(s).pos.x-s.x)*forward[0] + (boss(s).pos.z-s.z)*forward[1] < 0);
  await frame.locator("canvas").screenshot({path:resolve(output,"playtest-charge-offscreen.png")});
  const health = s.game.player.health;
  const recovery = await frame.waitForFunction(() => globalThis.combatTrace.recovery);
  const {health:standing} = await recovery.jsonValue();
  await recovery.dispose();
  check("standing in the charge lane costs health", standing < health, { before:health, after:standing });

  s = await load("charge", true);
  await frame.waitForFunction(() =>
    globalThis.savannaInspection?.game.animals.some(
      a => a.species === "Rival" && a.windup > 0 && a.windup < 0.31,
    ));
  const launch = await inspect();
  await input([1,0,0,0], [0,1]);
  await frames(2);
  check("side + B starts a grounded dodge even while A is held",
    (await inspect()).game.player.dodge_remaining > 0 && (await inspect()).game.player.jump === 0);
  await input([0,0,0,0], [1]); // Release the stick and B while continuing to hold attack.
  await frame.waitForFunction(() => globalThis.savannaInspection?.game.player.dodge_remaining === 0);
  const landed = await inspect();
  await stopped();
  await input();
  s = await inspect();
  const lateral = Math.hypot(landed.x-launch.x,landed.z-launch.z);
  check("a short directional B input clears the lane even with attack held",
    s.game.player.health === health && standing < s.game.player.health && lateral > 2.25,
    { standing, sidestep:s.game.player.health, travel:lateral });

  s = await load("counter");
  const before = boss(s).health;
  check("the fixed prompt switches to counter while the king is recovering",
    s.combat_prompt?.includes("趁收招反击") && boss(s).windup === 0 && boss(s).charge === 0);
  await tap(1);
  await frames(17);
  s = await inspect();
  check("A lands a counter during the recovery window", boss(s).health < before,
    { before, after:boss(s).health });

  s = await load("melee");
  check("the melee tell points to a strike directly ahead",
    s.combat_prompt?.includes("闪避来袭") && s.combat_bearing === "前方来袭",
    { prompt:s.combat_prompt, direction:s.combat_bearing });
  const start = s;
  const attackerId = s.game.animals.find(a => a.windup > 0).id;
  await tap(0);
  await frames(28);
  s = await inspect();
  const attacker = s.game.animals.find(a => a.id === attackerId);
  check("a neutral B tap backs away from the committed melee strike",
    s.z - start.z > 2.25 && s.game.player.health === start.game.player.health
      && s.body_clear && attacker.windup === 0 && attacker.strike_path == null,
    { distance:s.z - start.z, before:start.game.player.health, after:s.game.player.health,
      windup:attacker.windup, strike:attacker.strike_path });
}
