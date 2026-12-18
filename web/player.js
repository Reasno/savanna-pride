const statusText = document.querySelector("#status");
const parameters = new URLSearchParams(location.search);
const captures = new Set(["title", "water", "spring", "spring-wide", "pride", "ridge", "journal", "growth", "den", "den-assignment", "den-food-book", "water-choice", "edge", "foothill", "foothill-locked", "retreat", "encounter-rescue", "encounter-carcass", "journey-escort", "journey-herd", "combat-charge", "combat-counter", "combat-melee", "field-water", "field-pact", "field-pact-atlas", "outpost", "wildlife-giraffe", "wildlife-elephant"]);
const scene = parameters.get("scene");
const drinkingModel = /^model-animal-(gazelle|zebra|warthog|buffalo)-drink-(?:[0-9]|[12][0-9]|3[01])$/.test(scene || "");
const lionessModel = /^model-lioness-(?:front|face|side|top|roar|lod|(?:walk|run)-(?:[0-9]|1[0-9]|2[0-3])|bite-(?:[0-9]|1[0-6])|drink-(?:[0-9]|[12][0-9]|3[01]))$/.test(scene || "");
for (const name of ["camp-front", "camp-side", "camp-overview", "camp-far", "camp-summit", "camp-slope"]) captures.add(name);
const model = /^model-(front|face|side|top|rear|three-quarter|roar|pounce|stalk|lioness|cub|rival|lod|animal-(?:gazelle|zebra|warthog|buffalo|hyena|giraffe|elephant)(?:-(?:run|walk)-(?:[0-9]|1[0-9]|2[0-3]))?|(?:corpse|bones)-(?:gazelle|zebra|warthog|buffalo|hyena|giraffe|elephant|nomad|rival)|walk-[0-7]|run-[0-7]|stride-(?:walk|run)-(?:[0-9]|1[0-9]|2[0-3])|bite-(?:[0-9]|1[0-6])|jump-(?:[0-9]|[12][0-9]))$/.test(scene || "");
const story = /^(?:story|tableau)-(?:[0-9]|1[0-4])$/.test(scene || "");
const melee = /^melee-(hyena|buffalo|warthog|nomad|rival)-(?:[0-9]|1[0-9]|2[0-4])$/.test(scene || "");
const dodgeModel = /^model-dodge-(left|right|back|forward)-(?:[0-9]|1[0-9])$/.test(scene || "");
var Module = {
  canvas: document.querySelector("#canvas"),
  arguments: captures.has(scene) || model || drinkingModel || lionessModel || dodgeModel || story || melee ? ["--capture", scene, "/capture.png", ...(parameters.has("zh") ? ["--zh"] : []), ...(parameters.has("photo") ? ["--photo"] : [])] : [],
  print: console.log,
  printErr: console.warn,
  onRuntimeInitialized() {
    statusText.hidden = true;
    document.documentElement.dataset.ready = "true";
  },
  onAbort(error) {
    statusText.hidden = false;
    statusText.textContent = "The game could not start. Reload to try again.";
    console.error(error);
  },
};
