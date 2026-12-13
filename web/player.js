const statusText = document.querySelector("#status");
const parameters = new URLSearchParams(location.search);
const captures = new Set(["title", "water", "spring", "spring-wide", "pride", "ridge", "journal", "growth", "den", "den-assignment", "den-food-book", "water-choice", "edge", "foothill", "foothill-locked", "retreat", "encounter-rescue", "encounter-carcass", "journey-escort", "journey-herd", "combat-charge", "combat-counter", "combat-melee", "field-water", "field-pact", "field-pact-atlas", "outpost"]);
const scene = parameters.get("scene");
const model = /^model-(front|face|side|rear|three-quarter|roar|pounce|stalk|lioness|cub|rival|lod|(?:corpse|bones)-(?:gazelle|zebra|warthog|buffalo|hyena|nomad|rival)|walk-[0-7]|run-[0-7]|bite-(?:[0-9]|1[0-6])|jump-(?:[0-9]|[12][0-9]))$/.test(scene || "");
const story = /^story-[0-7]$/.test(scene || "");
const melee = /^melee-(hyena|buffalo|warthog|nomad|rival)-(?:[0-9]|1[0-9]|2[0-4])$/.test(scene || "");
var Module = {
  canvas: document.querySelector("#canvas"),
  arguments: captures.has(scene) || model || story || melee ? ["--capture", scene, "/capture.png", ...(parameters.has("zh") ? ["--zh"] : []), ...(parameters.has("photo") ? ["--photo"] : [])] : [],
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
