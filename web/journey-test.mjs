import { resolve } from "node:path";

export async function testGuidedChapters({ page, frame, output, schema, inspect, frames, input, tap, basis, check }) {
  const origin = new URL(page.url()).origin;
  const ready = () => frame.waitForFunction(
    () => globalThis.savannaState?.frame > 12 && globalThis.savannaInspection,
  );
  const distance = (pose, target) => Math.hypot(pose.x - target.x, pose.z - target.z);
  for (const scene of ["escort", "herd"]) {
    await page.goto(`${origin}/?playtest=1&scene=journey-${scene}`);
    await ready();
    const { game } = await inspect();
    game.campaign.scenes_seen = 255;
    game.wild.dens_seen = [true, true, true];
    game.wild.safe_for = [600, 600, 600];
    game.wild.next_event = 600;
    game.animals = game.animals.filter(a => a.id === 118);
    await frame.evaluate(({ game, schema }) => {
      gizletInput.storage.setItem("savanna.journey", JSON.stringify({ schema, game, settings:{zh:true} }));
    }, { game, schema });
    await page.goto(`${origin}/?playtest=1`);
    await ready();
    await tap(1);
    let s = await inspect();
    const chapter = s.chapter;
    check(`${scene} resumes on the right chapter`, s.page === 1 && chapter === (scene === "escort" ? 9 : 15));
    if (scene === "escort") {
      const nara = s.game.campaign.guide;
      check("from the ford, the gold marker points back to waiting Nara",
        distance(s.objective, nara) < 0.01 && distance(s, nara) > 18);
    } else {
      const zebra = s.game.animals.find(a => a.id === 118);
      check("the herd marker is behind the zebra on the way to the bend",
        distance(s.objective, zebra.pos) > 5 && s.objective.z > zebra.pos.z);
    }
    await frame.locator("canvas").screenshot({path:resolve(output, `playtest-${scene}-marker.png`)});
    for (let i = 0; i < 320 && s.chapter === chapter; i++) {
      const dx = s.objective.x - s.x;
      const dz = s.objective.z - s.z;
      const len = Math.hypot(dx,dz);
      const {forward, right} = basis(s);
      const scale = 1 / Math.max(0.55, len);
      await input([
        (dx * right[0] + dz * right[1]) * scale,
        -(dx * forward[0] + dz * forward[1]) * scale,
        0, 0,
      ]);
      await frames(6);
      s = await inspect();
    }
    await input();
    check(`${scene} completes by following markers with the stick`,
      s.chapter === chapter + 1 && s.game.stats.defeats === 0,
      { chapter:s.chapter, pos:[s.x,s.z], objective:s.objective, guide:s.game.campaign.guide });
  }
}
