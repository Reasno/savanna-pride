# 狮群：旷野之心 1.1.4 本地验证

## 珍珠浅滩与灰烬猎场

珍珠浅滩统一覆盖北侧积水处与南侧渡口，两端触发同一个地标发现。灰烬猎场位于裂石泉东北方，守卫、战斗目标、纳拉引导、领地石与宣示判定使用同一地点。西坡领地石守住营地西侧，文案为「西坡守着营地西面的边界，陌生雄狮气味会沿这片坡顶的上风口压下来。」

229 项逻辑测试、23 项原生应用测试通过，覆盖二十四章分支、完整狮身的猎场通路、地标记录与守卫伤势的存档恢复。19 项中英文浏览器检查通过，覆盖浅滩两端发现、共饮与独占目标、灰烬狮群守卫位置和读档引导。41 项西坡手柄浏览器检查通过，覆盖两条本能分支、Y 宣示、X 查看边界、读档和章节插画。

掌机包 98 个文件、浏览器包 102 个文件通过清单、内部校验和、ARM64 ELF／WASM 格式、素材、凭据与本机路径审计；校验和见 [SHA256SUMS.txt](dist/SHA256SUMS.txt)。商店资料检查为 0 错误、0 警告。本轮未执行本地全量浏览器回归，R36S 实机验收尚未完成。

## 西坡与裂石泉

西坡领地石位于营地以西，与裂石泉相距 51.9 米。视线测试从领地石、彩绘岩与树下安抚点的地面以上 5 米分别望向泉心与水面两侧，均由地形遮挡；到达泉岸时，地面以上 1.65 米可见泉心。角色按兽迹步行的通行检查、两条本能路线的西坡宣示、读档与章节演出均通过。大小地图在亲自发现泉眼后显示水源位置。

640×480 浏览器实景：[西坡领地石](previews/sheltered-spring-west.png)、[彩绘岩](previews/sheltered-spring-rocks.png)、[泉岸](previews/sheltered-spring-bank.png)。227 项逻辑测试、23 项原生应用测试和 41 项西坡手柄检查通过。R36S 实机画面尚未复核。

## 旷野地图测试版 1.1.4-dev.121501

地图外缘按碰撞边界多边形计算为 44,754 平方米。226 项逻辑测试与 23 项原生应用测试通过；覆盖二十四章和两种本能、两种猎物、两种用水选择。六段主线通路按每步不超过 0.25 米检查完整狮身的碰撞范围，包括浅滩至群猎点、群猎点至北岭、观察处经彩绘岩至裂石泉、离岸调查和树下安抚。读入第十五章既有存档时，已出现的姐妹保留位置和伤势，随后走向当前彩绘岩；已用最终浏览器包验证。

浏览器手柄测试中，两种本能选择均可在彩绘岩旁安抚纳拉并读档继续，36 项中英文检查通过。[地图](previews/range-atlas.png)、[草原](previews/range-grassland.png)与[泉边兽迹](previews/range-spring-tracks.png)为 640×480 浏览器实景。掌机包 98 个文件、浏览器包 102 个文件通过包内校验和、运行格式、素材与敏感信息审计。[双端包校验和](dist/range-test/SHA256SUMS.txt)。手柄输入回归通过独立页面与沙箱播放器两种模式，地貌、季节和地图的 36 项浏览器检查通过。直接解包交付的浏览器包，640×480、1024×768 和 1280×720 的全部画面回归通过。商店资料检查为 0 错误、0 警告。R36S 帧率、远景闪烁与实机操作尚未验收。

## 当前内容

平地按 B 最高离地约 0.87 米，腾空约 0.32 秒，横向移动 2.4 米；
腾空与落地动作随实际运动推进。从营地岩顶跃下时沿连续轨迹下降，空中存档保留高度和速度。

二十四章主线包含十七处图文演出，每处四页，中英文任务、正文、对白与提示同步切换。
第七、十二、十八章在图文最后一页分别确认本能、猎物和用水抉择；
摇杆或方向键选择，A 确认。B 可跳到选择页，日志回看显示已选结果。

第七章还支持 X 收敛利爪、Y 杀死幼崽。杀死幼崽后播放扑击、倒地与纳拉反应的短演出，
停止该幼崽同行和食物消耗。
纳拉随塞娜留在狮群，继续狩猎、供食与参与主线；第二十三、二十四章由主角自行辨认归途。
共饮、独占两条路线都有金色路口标记，同伴跟在主角身后。
重逢、姊妹会合、归途、回营的叙述、插画和营地反应按本能选择呈现。

第三章由塞娜在珍珠浅滩与主角相识，第四章结伴；塞娜没有幼崽。
纳拉在第八章完成安全护送，第九章通过收低身体、轻吼与让出进食位置安心留下，
完成交互后正式加入并安排驻猎。安抚前不计入成年成员、不提供猎手产出；
中途读档保留安抚进度，幼崽按本能抉择同行。
北岭勘察确认赤岩之王占据北路后，主角与同伴退回山脊前寻找水源。
纳拉辨认避开雄狮气味的蹄印与雌狮爪印，发现裂石泉方向和退往干涸浅滩的姊妹；
先接回姊妹、回彩绘岩与全群会合，再一起前往裂石泉饮水。
第十六章《大旱来临》中，五头成年狮沿地形走到裂石泉集体饮水。
已有幼狮随母狮同行，没有幼狮时只展示成年狮群。
清除堵岸鬣狗后按 X，等全群到齐并饮水三秒，再离开近岸。
离岸后先读完饮水插画，再进入食物储备目标。随后依次勘察泉岸、选择用水路线、泉边合猎、营地防卫与北岭会合。
第二十章在裂石泉近岸等赤岩之王先吼，再按 Y 隔水回吼。回吼完成进入插画，结束阅读后回营防卫。
第二十一章在北岭等同行狮群到齐，第二十二章在首领倒下后留出片刻，再转入归途。

珍珠浅滩是河湾中由兽群踩出的天然过河处。第十一章起东岸水面干涸，
湖底与行走地形吻合，玩家与猎物无法在该处饮水；结局雨季恢复水面与饮水。
裂石泉位于西北坡 `(-52, -40)`，距营地约 71 米，距彩绘岩约 56 米（直线距离）。
裂石泉在旱季仍有水。水况由章节进度决定，读档保留当前状态。
第十一章《浅滩争夺》围绕守卫战与河床找水展开。
第十四章的兽迹从北岭经过彩绘岩，通向裂石泉。第十五章《彩绘岩重逢》中，两姐妹循同一串蹄印找水，在岩下暂歇。主角与塞娜、纳拉迎战她们；任一姐妹退让时停手，塞娜隔开双方，旧日同伴相认。
杀死幼崽的分支中，纳拉与主角保持距离。

第十二章可狩猎大象或长颈鹿，分别提供八份、六份食物。
读档保留选择、目标伤势和猎获；满库存仍可按 X 确认完成，不增加储备。

最后一章在回营相聚后沿营地石块侧坡登顶，站稳才完成主线并播放归家插画；
相聚进度随存档保留，任务标记依次指向坡脚、坡顶与石顶。
结局正文从石顶俯瞰营地、水源与猎场，以“旱季和流浪，都结束了”收束。
随后草原与草叶返绿，
珍珠浅滩水面恢复、裂石泉水位上涨，水岸沿地形展开；雨季水面模型分别增加 0.12、0.10 米。
增加三只瞪羚、两只斑马、一只水牛，从画面外沿通路进入猎场，数量与状态随存档保留。

主线穿插 5／10／20 份储备目标，现有食物计入，完成不扣除。
西坡领地石按 Y 宣示、按 X 确认边界后直接播放剧情；休整由第四页叙述呈现。
狮群页面提供猎手排班和逐日食物账本。普通猎物错峰往返水源并低头饮水；
三处敌对巢穴使用贴合地形的草甸、河石与裂纹石板地面。
生命、体力位于左下角，任务信息位于右侧；Start 打开游戏菜单，FN 打开系统菜单。

参与打猎的同伴共享猎物目标，潜行时沿地形绕到两侧伏位；
主角扑咬、吼叫或猎物警觉后合围攻击。侧翼在猎手改派任务后保持稳定，
驻猎、守卫与重伤成员保留自己的安排；主线斑马由主角完成最后一击。
Y 吼叫使 16 米内猎物在 6 秒内受到的伤害翻倍，覆盖主角与同伴攻击；
潜行时在猎物 8 米内按 Y，参与打猎的成员加速从两侧合围同一目标。
猎物血条下显示增伤倍数与剩余秒数，吼叫消耗 20 体力、冷却 7 秒。

## 验证

| 范围 | 结果 |
| --- | --- |
| 裂石泉岸线 | 水面位于泉池内，近岸步道沿地形连续铺设。已复核 640×480 的[旱季画面](previews/splitrock-northwest.png)和[雨季画面](previews/splitrock-rainy-shore.png)。36 项浏览器景观检查通过，覆盖季节水位、近岸饮水与 WebGL；224 项逻辑测试及 23 项原生应用测试通过。1.1.4 双端包通过审计，R36S 实机画面待验收。 |
| 第 19–20 章：泉边对峙 | 赤岩之王走到裂石泉对岸先吼，玩家在近岸按 Y 回吼后进入四页插画。离开插画后触发回营防卫，防卫计时在玩家接近营地后开始。13 项手柄浏览器检查覆盖行进时读档、无首领伤害、回吼入画、插画读档与回营防卫。见[检查记录](previews/spring-standoff-checks.json)和[插画画面](previews/spring-standoff-illustration.png)。R36S 实机验收待完成。 |
| 第 16 章：饮水与食物储备 | 中英文手柄检查确认，饮水完成后先显示四页插画，读完后进入「为全群准备食物」目标。见[检查记录](previews/story-food-handoff-checks.json)。 |
| 北岭蹄印 | 《查清北岭的威胁》与随后的循迹章节显示贴合地形的成对蹄印，查看标记位于同一线索处。17 项中英文浏览器检查通过，覆盖地面蹄印像素、X 查看、读档保留进度、Y 留下气味与进入循迹章节；记录为 [hoofprints-checks.json](previews/hoofprints-checks.json)，画面为 [查看蹄印](previews/ridge-hoofprints-zh.png) 与 [继续循迹](previews/ridge-hoofprints-follow-zh.png)。217 项逻辑测试、24 项原生应用测试通过。1.1.3 双端包文件清单、内部校验和、ARM64 ELF／WASM 文件头及凭据和本机路径扫描通过；校验和见 [SHA256SUMS.txt](dist/SHA256SUMS.txt)。R36S 部署与实机画面验收待完成。 |
| 北岭到彩绘岩重逢 | 两姐妹沿同一串蹄印找水，在彩绘岩暂歇；蹄印继续通向裂石泉。战斗中塞娜和纳拉协助主角，任一姐妹被逼退便进入相认过场。逻辑验证覆盖两名同伴命中、致命伤害转入停战和章节推进；中英文及两条本能路线的浏览器回归覆盖蹄印线索、旧交互不可跳过战斗、无击杀收束和重聚后读档。见[检查记录](previews/ridge-story-checks.json)、[遭遇战](previews/painted-stones-encounter.png)和[相认过场](previews/ridge-painted-stones-reunion.png)。双端包校验和见 [SHA256SUMS.txt](dist/painted-stones-encounter/SHA256SUMS.txt)。R36S 实机验收待完成。 |
| 珍珠浅滩与季节水面 | 11 组浏览器场景通过，覆盖第十一、十五章双语 HUD、《浅滩重逢》四页叙述、世界冻结、已读状态，以及第十章、第十一章、第十五章、终章进行中与结局后的水面和 X 饮水判定、湖底行走与读档；无浏览器错误。Blender 导出验证湖底全部朝上并与碰撞地形吻合。记录为 [shallows-checks.json](previews/shallows-checks.json)，画面为 [旱季与雨季对照](previews/shallows-water-seasons.png) 和 [浅滩重逢](previews/shallows-reunion-zh.png)。12 项猎物饮水、受惊、狩猎与收集浏览器检查通过，记录为 [seasonal-prey-drinking-checks.json](previews/seasonal-prey-drinking-checks.json)。双端包分别审计 98／102 个文件，商店资料检查 0 错误、0 警告。 |
| 纳拉安心留下与入群 | 212 项逻辑测试、24 项原生应用测试通过；八种主线组合全部走完二十四章。36 项手柄浏览器检查覆盖中英文和两条本能分支：安全护送完成后未入群，安抚前按 X 无法入群，收低身体与轻吼保留进度，最后交互正式加入并安排驻猎，中途和入群后读档均保持正确状态。记录为 [nara-timing-checks.json](previews/nara-timing-checks.json)。双端包位于 [dist/nara-timing](dist/nara-timing)，文件清单、内部校验和、ARM64 ELF／WASM 文件头及凭据和本机路径扫描通过，外部校验和见 [SHA256SUMS.txt](dist/nara-timing/SHA256SUMS.txt)。未部署到 R36S。 |
| 西坡领地石 | 41 项手柄浏览器检查通过，覆盖中英文、两条本能分支、Y 宣示、X 确认、宣示后读档、原地即时播放四页剧情、演出冻结和已读存档。逻辑 210 项、原生应用 24 项通过；已确认边界的存档可直接完成，八种主线组合全部走完二十四章。记录为 [south-slope-checks.json](previews/south-slope-checks.json)，画面为 [边界确认提示](previews/south-slope-inspection.png) 与 [休整剧情](previews/south-slope-rest.png)。食物任务、猎物饮水、群体饮水关系、营地、生命周期、播放器集成和多尺寸画面共 132 项检查通过，记录为 [south-slope-regression.json](previews/south-slope-regression.json)。双端包位于 [dist/south-slope-review](dist/south-slope-review)，98／102 个文件通过清单、内部校验和、ARM64 ELF／WASM 文件头、凭据和本机路径扫描，外部校验和见 [SHA256SUMS.txt](dist/SHA256SUMS.txt)。尚未部署至 R36S。 |
| 跳跃高度 | 8 组确定性模拟覆盖 20／30／60／120 Hz 的空杆与方向跳跃，最高离地 0.867～0.870 米，位移均为 2.4 米，平地腾空 0.32 秒，落地缓冲 0.18 秒。9 项手柄浏览器检查通过，核对高度、位移、单次触发、落地、动作推进与无浏览器错误。记录为 [jump-checks.json](previews/jump-checks.json) 与 [jump-balance-checks.json](previews/jump-balance-checks.json)，画面为 [腾空](previews/jump-airborne.png) 与 [落地](previews/jump-landing.png)。22 项岩石跃下浏览器检查通过，覆盖两侧离场、连续下降、镜头与碰撞。整体浏览器回归结果尚未确认，跳跃包尚未部署至 R36S。 |
| 大旱集体饮水 | 67 项中英文浏览器检查通过，覆盖四头雌狮连续步行、已有幼狮同行、没有幼狮时不出场、X 集体饮水、等全群到齐、饮水结束后离岸、四页群体剧情与后续泉岸勘察。记录为 [drought-water-checks.json](previews/drought-water-checks.json)，画面为 [有幼狮](previews/drought-pride-cub.png)、[成年狮群](previews/drought-pride-adults.png) 与 [大旱剧情](previews/drought-pride-story.png)。 |
| 终章登顶 | 19 项手柄浏览器检查通过，覆盖共饮与分守、本能两条分支、中英文、X 相聚、读档继续、沿侧坡步行、坡顶未完成、石顶完成、结局正文和完成后读档。逻辑 208 项、原生应用 24 项通过；登顶前必须相聚，空中与侧坡不能完成，站稳石顶才解锁结局，八种主线组合全部完成二十四章。记录为 [summit-checks.json](previews/summit-checks.json)，画面为 [登顶引导](previews/summit-ascent.png)、[石顶归家](previews/summit-home.png) 与 [结局正文](previews/summit-ending.png)。 |
| 难度切换与首领伤势 | 三档互相切换的 36 组血量检查通过，覆盖满血、半血、四分之一血与低血量；首领上限按当前难度调整，剩余比例保留，重复同步不改变伤势。三组跨档存档连续两次加载均保持正确上限与半血比例，已击败首领保持死亡。11 项浏览器检查通过，设置菜单直接切换时同步血量与狂暴阶段，读档保留难度与伤势。逻辑 208 项、原生应用 24 项通过，通用浏览器回归按模块通过。记录为 [difficulty-fix-checks.json](previews/difficulty-fix-checks.json)。 |
| 吼叫增伤与合围 | 9 项手柄浏览器检查通过：潜行接近不攻击，Y 触发增伤与合围提示，两名猎手从两侧出手使水牛生命从 180 降至 136，驻猎与守卫不参战，增伤到期，读档保留剩余增伤时间，英文反馈正确，无浏览器错误。记录为 [roar-checks.json](previews/roar-checks.json)，画面为 [增伤提示](previews/roar-exposure.png) 与 [合围攻击](previews/roar-surround.png)。4 项增伤规则测试覆盖六类猎物、主角与同伴伤害、不叠加、到期、范围、敌对动物、存档与主线最后一击；8 项包抄测试覆盖伏位、锁定目标、职责、近距召集、绕岩与离场。 |
| 狩猎收益模拟 | 18 组同条件确定性模拟覆盖水牛、长颈鹿、大象及 0／1／4 名猎手，有无 Y；9 组未按 Y 的结果保持一致。四名猎手配合一次 Y，水牛耗时 2.45 秒，长颈鹿 6.15 秒，大象 7.67 秒，三组主角均保持 100 生命；长颈鹿与大象前 6 秒分别受到 492、648 点伤害。协议与测量见 [roar-balance-checks.json](previews/roar-balance-checks.json)。 |
| 合猎斑马追踪与返回 | 16 项浏览器检查通过，覆盖第五、十九章受惊后直接标记动物、远处存档目标返回、手柄追击扑咬、收集与章节完成；存档中距猎场约 48 米的目标在约 8 秒内返回 18 米范围。逻辑模拟八个方向各连续驱赶 30 秒，两章最远距离均为 14.1 米；伤势、同伴参猎标记与任务进度保留。记录为 [zebra-recovery-checks.json](previews/zebra-recovery-checks.json)，画面为 [返回追踪](previews/zebra-recovery.png) 与 [斑马头顶标记](previews/zebra-head-marker.png)。 |
| 水域饮水交互 | 珍珠浅滩积水处饮水范围为距中心 18 米以内，裂石泉为 11 米以内；提示与 X 动作共用判定。28 项手柄浏览器检查通过，覆盖两处水域的四个岸边方向、饮水恢复体力、满体力进食、附近猎物优先拾取、远离水域不饮水和读档记录。记录为 [water-interaction-checks.json](previews/water-interaction-checks.json)。逻辑 187 项、原生应用 23 项通过。 |
| 第十九章合猎提示 | 4 项浏览器检查通过，核对第五、十九章的中英文任务提示与目标标签；第十九章显示「L2 沿标记接近 · Y 驱向同伴伏击位」。记录为 [chapter18-guidance-checks.json](previews/chapter18-guidance-checks.json)，画面为 [chapter18-guidance.png](previews/chapter18-guidance.png)。逻辑 184 项、原生应用 23 项通过。 |
| 姊妹重逢演出 | 24 项浏览器检查通过，覆盖中英文、两条本能分支的四页演出、世界冻结、返回游戏与读档保留已读状态；640×480 正文显示完整。记录为 [ford-reunion-checks.json](previews/ford-reunion-checks.json)。 |
| 剧情角色出场 | 塞娜第三章、纳拉与她的幼狮第七章、伊玛妮与科拉第十五章出场。二十四章逻辑检查核对显示角色与存档位置。第一章在浅滩骸骨旁不显示姊妹，第十五章显示相认角色。 |
| 幼狮身份与站位 | 塞娜没有幼崽；纳拉的幼狮在营地西侧休息，狮群页面标明「纳拉的幼狮」。第十六章已有幼狮随母狮到水边，没有幼狮时不出场。 |
| 猎物营地避让 | 六种猎物整具身体保持在营地 18 米区域之外；游荡、逃跑、迁徙、饮水往返、击退和挤推共用避让边界。旧存档中的活体连续走出，尸体位置与食物保留。5 项确定性测试覆盖 30／60／120 Hz、绕行到达、初始位置和敌对动物规则；6 项手柄浏览器检查通过，核对旧存档离营、停止营地饮水、朝内击退、离营后保持外围及生命不变。记录为 [camp-avoidance-checks.json](previews/camp-avoidance-checks.json)，640×480 画面为 [camp-avoidance.png](previews/camp-avoidance.png)。 |
| 逻辑与模型 | 224 项通过。覆盖东岸水源干涸与结局恢复、饮水交互与读档、泉岸守卫存档恢复、猎物结束干涸水源行程并恢复饮水、猎物营地避让、绕行迁徙、主线食物目标、战斗、经营、碰撞、北岭等待受伤同伴、长期模拟，以及本能、猎物与用水八种组合完成二十四章并逐章读档。 |
| 原生应用 | 24 项通过。覆盖全部图文节点与回看、保存、菜单、对白冻结、镜头、跳跃、幼崽倒地渲染、模型与音频解码，并验证任务投影的左右方向、镜头后方、抬高缩近、宽屏及头部旋转和饮水动画。 |
| 任务感叹号 | 36 项浏览器检查通过，覆盖 640×480、1024×768、1280×720 的左右方向、转镜头、移动目标、画面后方与侧边、俯视角度、大象、长颈鹿和地点任务。目标动物使用头部动画定位，画面外提示沿镜头投影方向贴边；名称、血条与标记分开显示。记录为 [objective-marker-checks.json](previews/objective-marker-checks.json)，画面为 [objective-markers.png](previews/objective-markers.png)。 |
| 裂石泉 | 69 项水边剧情与手柄检查通过，覆盖沿蹄印从彩绘岩抵达泉岸、中英文集体饮水、幼狮随行与退离泉岸。地形专项核对早期、旱季和雨季的水面与饮水判定。共饮与独占的北岭归途均沿泉边通路通过实际地形导航检查。640×480 画面见 [西北坡裂石泉](previews/splitrock-northwest.png)。 |
| 完整浏览器回归 | 合并运行在食物任务场景加载时超时，未完成。食物任务模块单独运行通过 20 项检查，含第 16 章中英文插画与储备目标衔接。 |
| 插图内选择浏览器 | 12 组通过，覆盖第七、十二、十八章的三处抉择 × 两项选择 × 中英文。手柄验证逐页阅读、B 跳至选择页、确认、存档恢复与两种猎物满库存完成；未确认时世界保持冻结。记录为 [drought-choice-checks.json](previews/drought-choice-checks.json)。 |
| 任务与经营浏览器 | 50 项通过，包含 20 项双语任务说明与日志恢复、18 项食物储备任务及 12 项猎物饮水和岸边收集。记录为 [cutscene-gameplay-checks.json](previews/cutscene-gameplay-checks.json)。 |
| 群猎操作浏览器 | 37 项通过，覆盖真实攻击、重踏侧闪、兽群行走与存档恢复、满库存猎获和任务完成。站定生命由 122 降至 74，侧闪保持 122。记录为 [cutscene-hunt-checks.json](previews/cutscene-hunt-checks.json)。 |
| 稀有猎物浏览器 | 大象、长颈鹿的独自狩猎与带队狩猎四组检查通过，无浏览器错误。带队时两组主角均保持满血，同伴参与伤害结算。记录为 [roar-rare-wildlife-checks.json](previews/roar-rare-wildlife-checks.json)。 |
| 浏览器宿主集成 | 16 项通过。独立页面与沙箱播放器均验证移动、暂停、日志、存档恢复、损坏存档备份恢复及后台通知；沙箱另验证不透明来源与自定义按键映射。记录为 [cutscene-integration-checks.json](previews/cutscene-integration-checks.json)。 |
| 浏览器生命周期 | 10 项通过。覆盖独立页面与宿主的镜头恢复、备用存档、停止渲染时保存、暂停摇杆归中、设置保留及预览存档隔离。记录为 [cutscene-lifecycle-checks.json](previews/cutscene-lifecycle-checks.json)。 |
| 多尺寸画面 | 1024×768 七个场景、640×480 中文剧情与战斗经营页面、1280×720 宽屏检查通过，无 WebGL 或浏览器错误。记录为 [cutscene-rendering-checks.json](previews/cutscene-rendering-checks.json)。 |
| 分支与结局浏览器 | 21 项通过。真实手柄输入验证第七章 X／Y、两种猎物、两种用水选择及保存恢复，检查双语分支图文、两条自行归途、草原返绿与水位上涨。记录为 [instinct-checks.json](previews/instinct-checks.json)。 |
| 双语剧情浏览器 | 十七处图文的中文与英文版均完成四页浏览、世界冻结、续接目标及已读标记检查。 |
| 猎物饮水浏览器 | 12 项通过。覆盖四种猎物往返、饮水存档恢复、手柄潜行接近与逃跑、岸边追猎和收集。记录为 [instinct-drinking-checks.json](previews/instinct-drinking-checks.json)。 |
| 中文字库 | 字体子集包含 1055 个字符，当前 Rust 文本、中文剧本与构建文本均有字形，缺字数为 0，字体加载清单包含分支与剧情选择全文。 |
| 商店资料 | 项目检查通过，0 错误、0 警告。 |
| ARM64 包 | 98 个文件通过文件清单、内部校验和、ARM64 ELF、模型、插画和音乐嵌入、凭据及本机路径检查。 |
| WebAssembly 包 | 102 个文件通过文件清单、内部校验和、WASM、模型、插画和音乐嵌入、凭据及本机路径检查。 |

主线回放以确定性伤害结算战斗目标，用于验证流程与存档，不能代替全程手柄试玩。
浏览器检查使用 640×480 实际渲染画面和按键输入。

## 画面与交付

- [结局草原与水源画面](previews/ending-season-sheet.png)：上排为珍珠浅滩积水处，下排为裂石泉；左列为结局前，右列为结局后。
- [三处插图内剧情选择](previews/cutscene-choices.png)
- [沟谷演出](previews/instinct-ravine.png)
- [重逢叙述](previews/instinct-reunion.png)
- [自行归途](previews/instinct-own-way.png)
- [结局叙述](previews/instinct-ending.png)

剧情正文见 [SCREENPLAY.zh.md](SCREENPLAY.zh.md)、[SCREENPLAY.en.md](SCREENPLAY.en.md)，
本能分支见 [SCREENPLAY-INSTINCT.zh.md](SCREENPLAY-INSTINCT.zh.md)，
素材来源见 [ASSETS.md](ASSETS.md) 与 [剧情插画说明](assets/screenplay/README.md)。
使用方法见 [README.md](README.md)。

| 本地包 | SHA-256 |
| --- | --- |
| [营地避让掌机包](dist/camp-avoidance/com.reasno.savanna-pride-1.1.3-aarch64-unknown-linux-gnu-lite.gzl) | `80f70a33f6d3700890ad4c2d41f4e7bc759c6bc78661e8d84cc500e3e3a1bc75` |
| [营地避让浏览器包](dist/camp-avoidance/com.reasno.savanna-pride-1.1.3-wasm32-unknown-emscripten-full.gzl) | `162d126d3c492eec5ba48fb9c33094e5b4280211bef41bf676255792b7d7f341` |
| [西坡领地石掌机包](dist/south-slope-review/com.reasno.savanna-pride-1.1.3-aarch64-unknown-linux-gnu-lite.gzl) | `4fdc195264def93657e40a52bc38aab14318226d576cf3680aa5a7e783a76070` |
| [西坡领地石浏览器包](dist/south-slope-review/com.reasno.savanna-pride-1.1.3-wasm32-unknown-emscripten-full.gzl) | `38b86cb9717ceb8b17957a1b22e8cbdbf50d224354f06ea5cf8c7b3053c9ddbd` |
| [掌机 ARM64](dist/chapter-performance/com.reasno.savanna-pride-1.1.4-aarch64-unknown-linux-gnu-lite.gzl) | `27bb897ef75555edf3a5e580e86aec9dc56fafa8a4eab002470e84dc0f7e7679` |
| [浏览器 WebAssembly](dist/chapter-performance/com.reasno.savanna-pride-1.1.4-wasm32-unknown-emscripten-full.gzl) | `98b79f89f56d6bc98c326e80c70a631c6a4e1c31da43bd4f5dcb4490b70e8914` |

外部校验和见 `dist/SHA256SUMS.txt`。

## 实机与分发边界

掌机配置为 640×480、均衡画质、32 帧循环上限。
本次构建未部署至 R36S，帧率、屏幕稳定性、碰撞与主观操作体验尚需实机验收。
商店分发由仓库的 GitHub 工作流构建并发布双端包；
`main` 推送发布开发版，版本标签发布正式版。
