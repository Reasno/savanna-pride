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
    pub lines: [Text; 2],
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
        title: Text("A river gone quiet", "河水走了"),
        lines: [
            Text(
                "For years the herds came to this river. This morning, the mud is dry and the den is empty. You are the last lion still hunting here.",
                "往年，兽群每天都来这条河喝水。今早河床干了，巢里也没有一口肉。你是最后一只还留在这儿的狮子。",
            ),
            Text(
                "One set of hoofprints looks fresh. A gazelle has strayed from the herd. Catch it before hunger saps your strength.",
                "只有一行蹄印还是新的：一只瞪羚落单了。先捉住它，不然你很快连追赶的力气都没有。",
            ),
        ],
        next: Text(
            "Follow the ! and hunt the gazelle.",
            "跟着感叹号，猎取第一餐。",
        ),
    },
    StoryScene {
        chapter: 2,
        id: 4,
        illustration: 4,
        title: Text("Another hunter", "古树旁的狮影"),
        lines: [
            Text(
                "The first meal buys you time. A lioness has been watching the same herd. Her tracks lead to the old acacia.",
                "第一餐只能顶一阵。还有一只雌狮在追这群猎物。她的脚印拐进了古树旁的草地。",
            ),
            Text(
                "Sena: I can cut off their escape if you drive them toward me. We can share the catch. Where do you shelter?",
                "塞娜：我在草里堵住去路，你把猎物赶过来。捕到了就一狮一半。你有地方过夜吗？",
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
        title: Text("The green reeds", "芦苇为什么还绿着"),
        lines: [
            Text(
                "With two hunters, the den finally has food. You and Sena drive the hyena off and claim the grassland, but the riverbed is still dry.",
                "有了两个猎手，巢里终于留得下隔夜的肉。你和塞娜赶走鬣狗，守住了草原，可河床还是干的。",
            ),
            Text(
                "Sena: See the green reeds? Follow the worn path east. It bends away from the hyenas and leads to water.",
                "塞娜：看到东边的绿芦苇了吗？踩着草甸上的小路走，绕开鬣狗的巡猎地，就到水边了。",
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
        lines: [
            Text(
                "Sena leads the cub out of the ravine. By the time you take the path to the ford, he is already asleep beside her at the den.",
                "塞娜带着幼狮离开沟谷。等你踏上去渡口的小路时，他已经挨着塞娜在巢里睡着了。",
            ),
            Text(
                "Sena: He'll wake up hungry. A hunter named Nara knows the east bank. Bring her to the ford so we can make a safe route for the catch.",
                "塞娜：他醒了肯定饿。东岸有个叫纳拉的猎手，熟悉那片水域。先把她接到渡口，我们得打通一条运粮的路。",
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
        title: Text("A route home", "纳拉带肉回来了"),
        lines: [
            Text(
                "The Reed pride no longer holds the ford. Nara brings five meals to the den. From now on the waterhole can feed the pride.",
                "芦苇狮群退过了渡口。纳拉沿你们守下的路叼回五餐肉。以后，即使你远行，营地也有人能打猎。",
            ),
            Text(
                "Nara: I can bring food or guard the den. Tell me what you need in the Pride journal. And look at the painted rocks uphill. Water runs between them.",
                "纳拉：缺粮就派我驻猎，怕粮被抢就让我守营地。你在狮群页安排吧。对了，山上那块彩绘岩，石缝里有水。",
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
        lines: [
            Text(
                "The spring keeper blocks you with her body. When two small faces peek out behind her, you remember the cub you carried out of the reeds.",
                "守泉的雌狮横在路中间。石缝里探出两张小脸，你忽然想起那天躲在芦苇里的幼狮。",
            ),
            Text(
                "Sena: We both need water. Learn where the herd walks. Then we can take turns at the spring, or find a separate path for our pride.",
                "塞娜：她和我们一样，得先喂饱孩子。看清兽群走哪条路，再决定和她们轮流饮水，还是各走一条水道。",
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
        lines: [
            Text(
                "Two springs feed the den now. The meals you share help the neighboring cubs, but the herd is crowding into one narrow pass.",
                "双泉已经能养活整个狮群，你也有余粮分给邻家的幼狮。可迁徙的兽群全挤进了一条窄谷。",
            ),
            Text(
                "Tavi: The ridge king is waiting there. If he scatters the herd, both banks go hungry again. Stop him before they reach the pass.",
                "塔维：赤岩之王就在前头。他要是把兽群冲散，两岸又得挨饿。我们得在兽群进谷之前拦住他。",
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
        lines: [
            Text(
                "The young lion pauses where you first met Sena. You found him in the reeds, too small to outrun a hyena. Now you have to hurry to keep up.",
                "年轻的狮子在你遇见塞娜的古树下停一停。当初你从苇丛里抱起他，他还跑不过鬣狗。如今你得加快脚步才能跟上。",
            ),
            Text(
                "He spots the claw marks you left together and runs toward the den. Nara is back with food. Somewhere beyond the ridge, the herd keeps moving.",
                "他认出你们一起留下的爪痕，朝巢穴跑去。纳拉已经带肉回来了。山脊那边，兽群还在向前走。",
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
            "循着新鲜蹄印，猎取第一餐。",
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
            "先吃一餐，再去寻找另一位猎手。",
        ),
        hint: Text("Eat one meal · X", "吃一餐 · X"),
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
            "Cross the opened trail and drink at Jade Waterhole.",
            "穿过新打开的浅道，到碧水潭饮水。",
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
            "X at the spring: share · Y at the side trail: separate",
            "泉边按 X 共饮 · 支路按 Y 分守",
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
        title: Text("Enough to share", "余粮"),
        description: Text(
            "Meet the scout on the ridge and send two meals to the cubs.",
            "到山脊上与探路的同伴会合，捎两餐肉给邻群的幼崽。",
        ),
        hint: Text(
            "Meet the scout and share two meals · X",
            "到山脊会合，按 X 分享两餐",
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
        Text("Raise your cub with 18 food", "累计喂养幼狮18份食物"),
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
