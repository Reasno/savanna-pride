use crate::math::V2;

#[derive(Debug, Clone, Copy)]
pub struct Text(pub &'static str, pub &'static str);
impl Text {
    pub fn get(self, zh: bool) -> &'static str {
        if zh { self.1 } else { self.0 }
    }
}

pub struct StoryScene {
    pub chapter: usize,
    id: u8,
    pub illustration: u8,
    pub title: Text,
    pub lines: &'static [Text],
    pub next: Text,
}
impl StoryScene {
    pub const fn bit(&self) -> u8 {
        1 << self.id
    }
}
pub const STORY_SCENES: [StoryScene; 8] = [
    StoryScene {
        chapter: 0,
        id: 0,
        illustration: 0,
        title: Text("The last hunter", "最后一个猎手"),
        lines: &[
            Text(
                "The river has dried. Herds follow the water north, and the other lions have gone with them. You stayed beside the empty den. Keeping a home alive means finding water and prey.",
                "河床干了，兽群沿着水痕北上。其他狮子也跟着离开，你还守在空巢旁。要让这里重新成为家，就得找到水和猎物。",
            ),
            Text(
                "You lift your head to roar. Nothing comes out but a dry breath. You glance toward the empty sleeping places, glad no one heard.",
                "你仰头想吼一声，喉咙里却只挤出干涩的气音。你看了看旁边空着的卧处，庆幸没有谁听见。",
            ),
            Text(
                "Fresh hoofprints cross the mud. You start after them too quickly, then stop until your breathing settles. Pride will not carry you through a hunt.",
                "新蹄印穿过干泥。你急着追上去，跑了几步，又停下来等呼吸平稳。再不服气，也得给自己留点力气。",
            ),
            Text(
                "A lone gazelle grazes beyond the grass. You lower yourself into cover. For now, one meal is enough to give you another chance.",
                "草丛那头，一只落单的瞪羚正在吃草。你伏低身体。先捉住今天的猎物，才有力气想明天的事。",
            ),
        ],
        next: Text(
            "Follow the ! and hunt the gazelle.",
            "跟着感叹号，猎取今天的第一只猎物。",
        ),
    },
    StoryScene {
        chapter: 2,
        id: 4,
        illustration: 4,
        title: Text("Another hunter", "古树旁的狮影"),
        lines: &[
            Text(
                "A lioness waits beneath the acacia. You stand tall to hide your tired legs. She looks past your mane at the hoofprints you have both been following.",
                "古树下站着一只雌狮。你挺起胸膛，想藏住腿上的疲惫。她没看你的鬃毛，只看了看你们都在追的蹄印。",
            ),
            Text(
                "Sena: I tried that zebra alone yesterday. It ran straight past me. I can block the far side today, if you'll take this one. Half each.",
                "塞娜：昨天我独自追过那只斑马，没截住。今天我堵远处，你守这边。捕到了，一狮一半。",
            ),
            Text(
                "You nearly say you can manage alone. Sena is already testing the wind. She has admitted her failed hunt without lowering her head.",
                "你差点说自己也能捉。塞娜已经转头试风向了。她说起昨天扑空的事，既没低头，也没有找借口。",
            ),
            Text(
                "You: There's shelter by the dry river. Sena: Then show me after the hunt. She waits for your answer; this time, you give her a nod.",
                "你：干河边有个能过夜的地方。塞娜：那就猎完带我去。她等着你的答复。这一次，你点了点头。",
            ),
        ],
        next: Text(
            "Meet Sena at the acacia. Press X to speak.",
            "到古树旁找塞娜，按 X 交谈。",
        ),
    },
    StoryScene {
        chapter: 6,
        id: 1,
        illustration: 1,
        title: Text("Two sets of tracks", "两道足迹"),
        lines: &[
            Text(
                "The hyena has gone. You rake the territory stone until dust falls from it, then look to Sena. She is rubbing a sore paw against the cool earth.",
                "鬣狗退走了。你在领地石上抓下深痕，回头想让塞娜看看。她却正把酸疼的前爪贴在凉土上。",
            ),
            Text(
                "You: We could drive off the rest. Sena: We could. And come home too tired to hunt. I'd rather have water than another fight.",
                "你：还可以把剩下的也赶走。塞娜：可以。然后累得没力气打猎。我现在更想喝水。",
            ),
            Text(
                "You start to answer, then notice your own thirst. Sena points out the green reeds and the worn meadow path that bends around the patrols.",
                "你想接话，才发觉舌头也干得发疼。塞娜指向东边的绿芦苇：草甸有条小路，从巡猎地旁边绕过去。",
            ),
            Text(
                "You step onto the path and wait for her. She adds a claw mark beside yours before joining you. Neither of you needs to make it deeper.",
                "你走上小路，停下来等她。塞娜在你的爪痕旁添了一道，才转身跟来。你没再回去把自己的抓得更深。",
            ),
        ],
        next: Text(
            "Follow the path to Jade Waterhole. Press X at the shore.",
            "沿小路到碧水潭，靠近岸边按 X 饮水。",
        ),
    },
    StoryScene {
        chapter: 9,
        id: 5,
        illustration: 5,
        title: Text("Room for one more", "多留一个位置"),
        lines: &[
            Text(
                "Once you're clear of the ravine, the cub flinches when you reach toward him. You stop. Sena lies down nearby and gives him room to come closer.",
                "离开沟谷后，你刚伸爪，幼狮就往后缩。你停住了。塞娜在旁边卧下，给他留出自己靠过来的空地。",
            ),
            Text(
                "The cub whispers his name: Tavi. You: He's safe. Why is he still afraid? Sena: He doesn't know us yet. Give him time. After a while, he falls asleep against her flank.",
                "幼狮小声说自己叫塔维。你：已经安全了，他怎么还怕？塞娜：他还不认识我们。等一等。过了好一会儿，塔维才挨着她的肋侧睡着。",
            ),
            Text(
                "You think about the food back at the den. You could carry him out of danger today; tomorrow he will need food again. You: I don't know if I can feed three.",
                "你想起营地的食物。把他带出险境只要一次，喂饱他却得一天又一天。你：我不知道自己能不能养活三个。",
            ),
            Text(
                "Sena: Neither do I, alone. I'll take him home. Find Nara on the east bank and stay with her to the ford. We need a safe route to bring food home.",
                "塞娜：只靠我，我也不知道。我带他回营，你去东岸接纳拉，到渡口时别把她落下。我们需要一条能把肉带回来的路。",
            ),
        ],
        next: Text(
            "Find Nara, then stay close as she crosses.",
            "接应纳拉，沿路跟紧她，一起走到渡口。",
        ),
    },
    StoryScene {
        chapter: 12,
        id: 6,
        illustration: 6,
        title: Text("Someone to count on", "可以托付的事"),
        lines: &[
            Text(
                "Nara brings five meals along the secured ford route. You move to take the load. Nara: Let me put it down first. I've carried it this far.",
                "纳拉沿守下的渡口带回五份肉。你迎上去想接。纳拉：先让我放下吧。这一路，我已经带回来了。",
            ),
            Text(
                "She counts the meals before resting. Nara: I can hunt or guard the den. Choose what we need, but don't count me in two places at once.",
                "她把肉数清，才卧下歇脚。纳拉：我能驻猎，也能守营。缺哪样，你来定。但别把我算成两只狮子。",
            ),
            Text(
                "You had planned to hunt again before climbing the slope. You: If I leave, will there be enough? Nara: Check the stores and the duties. Then tell us the plan.",
                "你本想上山前再独自猎一趟。你：我走了，食物够吗？纳拉：看看库存，再看看谁驻猎。算清楚了，就把安排告诉我们。",
            ),
            Text(
                "You ask her about the slope. She noticed water at the painted rocks on her way back. You listen until she finishes, without turning to leave.",
                "你请她说说山上的路。她回程时见过彩绘岩，石缝有水痕。你等她把路说完，这次没有急着转身出发。",
            ),
        ],
        next: Text(
            "Check the Pride roster or follow the trail uphill.",
            "在日志的狮群页排班，再沿水痕上南坡。",
        ),
    },
    StoryScene {
        chapter: 14,
        id: 2,
        illustration: 2,
        title: Text("Who needs the spring", "泉水两边"),
        lines: &[
            Text(
                "The spring keeper stands across the water path. You plant your paws to face her. Two cubs peer from the rocks, and you let your shoulders drop.",
                "守泉者横在水道前。你撑开前爪，准备与她对峙。石后探出两只幼崽，你慢慢松下绷紧的肩膀。",
            ),
            Text(
                "Keeper: If your hunters take this bank, where do mine drink? You look toward Sena. She stays quiet; the keeper is waiting for your answer.",
                "守泉者：你们的猎手占了这边，我的孩子去哪儿喝水？你看向塞娜。她没替你回答。守泉者还在等你开口。",
            ),
            Text(
                "You: We need water too. Let us see the trails before we decide. Sena: Shared hours may work. Separate paths may work. We must be able to keep our word.",
                "你：我们也需要水。先看清两条路，再商量。塞娜：可以轮流喝，也可以各守一条。选了，就得守得住答应的事。",
            ),
            Text(
                "Keeper: The ridge king guards water for his own cubs, but he attacks the herds at the northern pass. You step back and listen. First learn how the herd crosses, then choose.",
                "守泉者：赤岩之王守着自己幼崽的水，却在北方谷口袭击迁徙的兽群。你从岸边退开，听她说完。先勘察兽道，把斑马引过河湾，再作决定。",
            ),
        ],
        next: Text(
            "Scout both trails. Find where the zebra can pass.",
            "勘察泉边两条兽道，再把斑马引到河湾。",
        ),
    },
    StoryScene {
        chapter: 21,
        id: 7,
        illustration: 7,
        title: Text("The herd's last passage", "别让兽群再消失"),
        lines: &[
            Text(
                "The scout takes the two meals for the neighboring cubs. Once, you watched every scrap until it was eaten. You watch the scout leave, then turn to Tavi.",
                "探路的同伴接过给邻群幼崽的两份肉。以前，你总盯着每一口肉，直到它被吃掉。你目送同伴离开，转身看向塔维。",
            ),
            Text(
                "Tavi: The king is at the narrow pass. The herd has nowhere else to turn. You: Stay behind me. He looks down at the tracks he found, then back at you.",
                "塔维：赤岩之王在窄谷里。兽群没地方转向。你：待在我身后。他低头看了看自己找到的蹄印，又抬头看你。",
            ),
            Text(
                "Tavi: I found the trail. Let me finish showing you. You swallow the order you were about to repeat. You: Show me where they need to pass.",
                "塔维：这条路是我找到的。让我说完。你咽下差点重复的命令。你：好。告诉我，兽群需要从哪里过去。",
            ),
            Text(
                "He points out the crossing. You listen, then face the ridge. You no longer need another lion's stone. You need the herd to reach both banks.",
                "他指出谷口的走向。你听完，才望向山脊。这一次，你没想着在谁的领地石上添一道痕。你要让兽群走到两岸。",
            ),
        ],
        next: Text(
            "Hurt? Eat from the pause menu. Then dodge the king's charge and counter.",
            "受伤可在暂停菜单进食恢复。遇到赤岩之王，闪过冲锋再反击。",
        ),
    },
    StoryScene {
        chapter: 24,
        id: 3,
        illustration: 3,
        title: Text("He knows the way", "他认得回家的路"),
        lines: &[
            Text(
                "Tavi, the cub you rescued in the ravine, has led you home past the acacia. At a bend you nearly called him back. He found the den's scent and waited for you.",
                "塔维，就是你们从沟谷救回的幼狮，带你经过古树回到家。刚才转弯时，你差点喊他回来。他找到了巢的气味，还停下来等了你。",
            ),
            Text(
                "Sena: He took the right path. You: I know. You say it without looking back to check. She presses her shoulder against yours and settles beside you.",
                "塞娜：他走对了。你：我知道。你说完，没有再回头确认。她用肩膀轻轻碰了碰你，在旁边卧下。",
            ),
            Text(
                "Nara has returned with food. She asks about tomorrow's duties. You tell her what the stores need, then ask whether the hunting route is clear.",
                "纳拉带着肉回来了，问明天怎么排班。你先说库存缺多少，再问她，归猎的路好不好走。她开始讲，你认真听着。",
            ),
            Text(
                "Beyond the ridge, the herd keeps moving. You lower your head beside the others. For the first time, you fall asleep before the last hunter does.",
                "山脊那边，兽群还在前行。你在同伴身旁放下头。头一回，最后一个猎手还没睡，你就先闭上了眼睛。",
            ),
        ],
        next: Text(
            "Your pride is home. The wild remains open.",
            "狮群已经有家。你仍可以经营营地，继续探索旷野。",
        ),
    },
];

pub struct Chapter {
    pub title: Text,
    pub description: Text,
    pub hint: Text,
    pub xp: u32,
}
pub const CHAPTERS: [Chapter; 24] = [
    Chapter {
        title: Text("Tracks in dry mud", "干泥上的足迹"),
        description: Text(
            "Follow fresh tracks. Hunt for a first meal.",
            "循着新鲜蹄印，猎取今天的第一只猎物。",
        ),
        hint: Text(
            "L2 stalk · A strike · X collect",
            "L2 潜行 · A 扑击 · X 收集",
        ),
        xp: 45,
    },
    Chapter {
        title: Text("The scent of blood", "血味"),
        description: Text(
            "Eat a meal before looking for the other hunter.",
            "先吃一份食物，再去寻找另一位猎手。",
        ),
        hint: Text("Eat one meal · X", "吃一份食物 · X"),
        xp: 55,
    },
    Chapter {
        title: Text("Under the acacia", "古树下"),
        description: Text(
            "Meet the lioness following the same tracks.",
            "去见那只追踪同一串足迹的雌狮。",
        ),
        hint: Text("Approach Sena and press X", "走近塞娜，按 X 交谈"),
        xp: 65,
    },
    Chapter {
        title: Text("Two ways out", "两端伏击"),
        description: Text("Ambush a zebra with Sena.", "和塞娜一起伏击斑马。"),
        hint: Text(
            "Sena circles ahead. Stalk the zebra and pounce.",
            "塞娜绕到前方，潜行接近斑马后扑击。",
        ),
        xp: 75,
    },
    Chapter {
        title: Text("A den for two", "两只狮子的家"),
        description: Text(
            "Meet Sena at the den and decide how to guard your home.",
            "回营与塞娜会合，商量怎么守住新家。",
        ),
        hint: Text("Meet Sena at the den · X", "回营与塞娜交谈 · X"),
        xp: 85,
    },
    Chapter {
        title: Text("Two sets of claw marks", "两道爪痕"),
        description: Text(
            "Drive off the hyena and mark Sungrass.",
            "赶走拦路的鬣狗，宣示日辉草原。",
        ),
        hint: Text(
            "B sidesteps a strike. Y claims the marked stone",
            "B 闪开来袭攻击，靠近领地石按 Y",
        ),
        xp: 100,
    },
    Chapter {
        title: Text("Where reeds stir", "芦苇在动"),
        description: Text(
            "Follow the reeds and drink at Jade Waterhole.",
            "沿芦苇寻找水源，到碧水潭饮水。",
        ),
        hint: Text("Follow the reed bank · X drinks", "沿芦苇岸前进 · X 饮水"),
        xp: 105,
    },
    Chapter {
        title: Text("Little tracks going upstream", "逆行的小脚印"),
        description: Text(
            "Follow the cub's prints along the east bank.",
            "沿东岸追踪逆行的幼狮脚印。",
        ),
        hint: Text("Follow the ! along the shore", "沿岸跟随感叹号"),
        xp: 110,
    },
    Chapter {
        title: Text("Before the hyenas circle", "把幼狮带回去"),
        description: Text(
            "Drive off the cub's pursuers or sneak past them.",
            "赶走追兵，或从背后潜过去救幼狮。",
        ),
        hint: Text(
            "X rescues when no pursuer sees you",
            "未被追兵发现时，靠近幼狮按 X",
        ),
        xp: 120,
    },
    Chapter {
        title: Text("A hunter across the ford", "对岸的猎手"),
        description: Text(
            "Find Nara and guide her back to the ford.",
            "找到落单的纳拉，接她到渡口。",
        ),
        hint: Text(
            "X greets Nara. Stay near her on the way to the ford",
            "按 X 接应纳拉，去渡口时等她跟上",
        ),
        xp: 130,
    },
    Chapter {
        title: Text("The reed crossing", "渡口"),
        description: Text(
            "Secure the crossing from the Reed pride.",
            "击退芦苇狮群，守住东岸渡口。",
        ),
        hint: Text(
            "Approach from the bank. Dodge, then counter. Y claims",
            "沿岸接近，闪避后反击，靠近领地石按 Y",
        ),
        xp: 180,
    },
    Chapter {
        title: Text("The first return", "第一趟归猎"),
        description: Text(
            "Walk Nara's first supply route home.",
            "沿归猎路线护送纳拉，把肉带回营地。",
        ),
        hint: Text(
            "Follow the ! to the den and press X",
            "跟随感叹号到营地，按 X 接应",
        ),
        xp: 150,
    },
    Chapter {
        title: Text("Water under stone", "岩下水痕"),
        description: Text(
            "Follow the wet marks to Splitrock Spring.",
            "跟随彩绘岩的水痕，找到裂石泉。",
        ),
        hint: Text(
            "Visit the painted stones, then the spring",
            "先看彩绘岩，再循水痕去泉眼",
        ),
        xp: 110,
    },
    Chapter {
        title: Text("Who guards the spring", "守泉者"),
        description: Text(
            "Observe the Ash pride and its cubs from the bank.",
            "从侧坡观察灰烬狮群和它们的幼崽。",
        ),
        hint: Text("Reach the overlook and press X", "走到观察点，按 X 查看"),
        xp: 120,
    },
    Chapter {
        title: Text("Hoofprints divide", "岔开的蹄印"),
        description: Text(
            "Scout the two paths around the spring.",
            "勘察泉眼两侧的兽道。",
        ),
        hint: Text("Visit both marked paths", "依次前往两处兽道标记"),
        xp: 130,
    },
    Chapter {
        title: Text("The herd turns", "第一群过河者"),
        description: Text(
            "Guide the marked zebra toward the bend.",
            "从后方把标记斑马引向河湾。",
        ),
        hint: Text(
            "Move behind the zebra to guide it. Don't attack",
            "从斑马身后接近来引路，不要攻击",
        ),
        xp: 145,
    },
    Chapter {
        title: Text("Two banks", "两岸"),
        description: Text(
            "Share the spring or mark a separate water path.",
            "让两群分时共饮，或各守一条水道。",
        ),
        hint: Text(
            "Spring X: share · East trail Y: separate",
            "泉边按 X 共饮 · 东侧支道按 Y 分守",
        ),
        xp: 115,
    },
    Chapter {
        title: Text("Two springs, one home", "双泉"),
        description: Text(
            "Secure the ridge stone and link both springs.",
            "守住南坡领地石，连通两处泉眼。",
        ),
        hint: Text(
            "Keep Sena close. Roar at the ridge stone",
            "等塞娜跟上，靠近南坡领地石按 Y",
        ),
        xp: 155,
    },
    Chapter {
        title: Text("Fresh tracks", "北岭的新蹄印"),
        description: Text(
            "Tavi marked fresh hoofprints on the northern ridge. Find out where the herd is going.",
            "塔维在北岭标出了一串新蹄印。去看看兽群往哪儿走了。",
        ),
        hint: Text("Inspect the hoofprints · X", "查看新蹄印 · X"),
        xp: 160,
    },
    Chapter {
        title: Text("Migration at dusk", "暮色迁徙"),
        description: Text(
            "Follow the herd's tracks to find a crossing away from the cubs' den.",
            "沿蹄印找一条绕开幼狮巢穴的兽道。",
        ),
        hint: Text(
            "Follow the hoofprints along the ridge",
            "沿山脊上的蹄印前进",
        ),
        xp: 140,
    },
    Chapter {
        title: Text("Enough to share", "分享食物"),
        description: Text(
            "Meet the scout on the ridge and send two meals to the cubs.",
            "到山脊上与探路的同伴会合，捎两份肉给邻群的幼崽。",
        ),
        hint: Text(
            "Meet the scout and share two meals · X",
            "到山脊会合，按 X 分享两份食物",
        ),
        xp: 155,
    },
    Chapter {
        title: Text("Footsteps at night", "夜里的脚步"),
        description: Text(
            "Intercept the ridge king before he reaches the herd.",
            "挡住赤岩之王，守住迁徙兽群。",
        ),
        hint: Text(
            "B sidesteps his charge; strike while he recovers",
            "用 B 侧闪冲锋，趁他收招反击",
        ),
        xp: 175,
    },
    Chapter {
        title: Text("An echo on the horizon", "回声"),
        description: Text(
            "Meet the young lion on the horizon trail.",
            "到天际兽道，迎接第一次带路的幼狮。",
        ),
        hint: Text("Press X to let the cub lead", "按 X，让幼狮走到队伍前面"),
        xp: 150,
    },
    Chapter {
        title: Text("The same acacia", "同一棵古树"),
        description: Text(
            "Follow the cub past the old acacia and back home.",
            "跟随幼狮经过古树，一起回家。",
        ),
        hint: Text(
            "Stay close to the young lion along the way",
            "沿途跟紧带路的幼狮",
        ),
        xp: 220,
    },
];

pub const REGION_NAMES: [Text; 3] = [
    Text("Sungrass Plains", "日辉草原"),
    Text("Jade Waterhole", "碧水潭"),
    Text("Ember Ridge", "赤岩岭"),
];
pub const CAMP: V2 = V2::new(0., 8.);
pub const LOOKOUT: V2 = V2::new(-24., -5.);
pub const WATER: V2 = V2::new(48., -12.);
pub const SPRING: V2 = V2::new(-10., -46.);
pub const PAINTED_STONES: V2 = V2::new(4., -38.);
pub const SPRING_BANK: V2 = V2::new(SPRING.x + 1.5, SPRING.z + 6.);
pub const NACRE_FORD: V2 = V2::new(42., 20.);
pub const NARA: V2 = V2::new(63., 3.);
pub const CUB_TRACK: V2 = V2::new(55., -21.);
pub const OVERLOOK: V2 = V2::new(-7., -39.);
pub const SIDE_SPRING: V2 = V2::new(3., -46.);
pub const HERD_BEND: V2 = V2::new(-3., -52.);
pub const NORTH_TRAIL_START: V2 = V2::new(-21., -48.);
pub const HERD_TRACKS: [V2; 2] = [V2::new(-24., -62.), V2::new(-31., -72.)];
pub const RIDGE_RENDEZVOUS: V2 = V2::new(-38., -70.);
pub const CUB: V2 = V2::new(65., -30.);
pub const BOSS: V2 = V2::new(-48., -67.);
pub const STONES: [V2; 3] = [V2::new(-18., 28.), V2::new(57., 26.), V2::new(-26., -48.)];
pub const DISCOVERIES: [(V2, Text); 6] = [
    (V2::new(-24., -5.), Text("Old acacia", "古金合欢树")),
    (V2::new(48., -12.), Text("Jade spring", "碧玉泉")),
    (V2::new(-62., 32.), Text("Elephant bones", "巨兽遗骨")),
    (V2::new(30., 58.), Text("Firefly meadow", "萤火草甸")),
    (PAINTED_STONES, Text("Painted stones", "彩绘岩")),
    (V2::new(-9., -73.), Text("The far horizon", "远方天际")),
];
pub const SKILLS: [(Text, Text); 3] = [
    (
        Text("Hunter", "猎手"),
        Text("+5 attack; stronger pounces", "+5攻击，强化扑击"),
    ),
    (
        Text("Wanderer", "远行者"),
        Text("+18 stamina; quieter stalking", "+18体力，潜行更隐蔽"),
    ),
    (
        Text("Guardian", "守护者"),
        Text("+22 health; stronger companions", "+22生命，强化同伴"),
    ),
];
pub const ACHIEVEMENTS: [(Text, Text); 10] = [
    (
        Text("First light", "初生晨光"),
        Text("Complete your first hunt", "完成首次狩猎"),
    ),
    (
        Text("Full pantry", "储备充足"),
        Text("Collect 20 meals", "累计收集20份食物"),
    ),
    (
        Text("A pride of two", "并肩同行"),
        Text("Recruit Sena", "结识塞娜"),
    ),
    (
        Text("Small footsteps", "小小足迹"),
        Text("Rescue the cub", "救出幼狮"),
    ),
    (
        Text("Wayfinder", "寻路者"),
        Text("Discover all 6 landmarks", "发现全部6处地标"),
    ),
    (
        Text("Sentinel", "守望者"),
        Text("Claim 3 territories", "拥有3处领地"),
    ),
    (
        Text("Ridge sovereign", "赤岩之王"),
        Text("Defeat the ridge king", "击败赤岩之王"),
    ),
    (
        Text("Provider", "狩猎能手"),
        Text("Complete 25 hunts", "完成25次狩猎"),
    ),
    (
        Text("Growing strong", "茁壮成长"),
        Text("Reach 18 cub growth points", "幼狮成长达到18点"),
    ),
    (
        Text("Heart of the wild", "旷野之心"),
        Text("Finish the journey", "完成全部旅程"),
    ),
];

pub fn region(p: V2) -> usize {
    if p.z < -35. {
        2
    } else if p.x > 28. {
        1
    } else {
        0
    }
}
