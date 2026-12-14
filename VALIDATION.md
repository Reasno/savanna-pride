# 狮群：旷野之心 1.1.3 本地验证

## 当前内容

二十四章主线包含十六处图文演出，每处四页，中英文任务、正文、对白与提示同步切换。
第七、十二、十七章在图文最后一页分别确认本能、猎物和用水抉择；
摇杆或方向键选择，A 确认。B 可跳到选择页，日志回看显示已选结果。

第七章还支持 X 收敛利爪、Y 杀死幼崽。杀死幼崽后播放扑击、倒地与纳拉反应的短演出，
停止该幼崽同行和食物消耗，守泉者的两只幼崽仍按剧情出现。
纳拉随塞娜留在狮群，继续狩猎、供食与参与主线；第二十三、二十四章由主角自行辨认归途。
共饮、独占两条路线都有金色路口标记，同伴跟在主角身后。
重逢、姊妹会合、归途、回营的叙述、插画和营地反应按本能选择呈现。

第十二章可狩猎大象或长颈鹿，分别提供八份、六份食物。
读档保留选择、目标伤势和猎获；满库存仍可按 X 确认完成，不增加储备。

结局以“旱季和流浪，都结束了”收束。随后草原与草叶返绿，
碧水潭、裂石泉水位上涨，水岸沿地形展开；雨季水面模型分别增加 0.12、0.10 米。
增加三只瞪羚、两只斑马、一只水牛，从画面外沿通路进入猎场，数量与状态随存档保留。

主线穿插 5／10／20 份储备目标，现有食物计入，完成不扣除。
狮群页面提供猎手排班和逐日食物账本。普通猎物错峰往返水源并低头饮水；
三处敌对巢穴使用贴合地形的草甸、河石与裂纹石板地面。
生命、体力位于左下角，任务信息位于右侧；Start 打开游戏菜单，FN 打开系统菜单。

## 验证

| 范围 | 结果 |
| --- | --- |
| 逻辑与模型 | 182 项通过。覆盖本能、猎物与用水的八种组合完成二十四章并逐章读档、幼崽死亡与演出恢复、两条自行归途、营地反应、雨季水位与六只猎物、饮水、经营、主线食物目标、碰撞、战斗和长期模拟。 |
| 原生应用 | 21 项通过。覆盖全部图文节点与回看、保存、菜单、对白冻结、镜头、跳跃、幼崽倒地渲染、模型与音频解码。 |
| 完整浏览器回归 | 269 项通过，覆盖手柄与沙箱宿主、十六场剧情、同伴狩猎、对白、地貌、音乐、现场演出、任务说明、经营、饮水、生命周期、存档和多尺寸画面。记录为 [release-browser-checks.json](previews/release-browser-checks.json)。 |
| 完整浏览器回归 | 269 项通过。覆盖独立／沙箱手柄、十六场图文、同伴合猎、现场对白与角色、地形、音乐、行动缘由、主线食物任务、饮水、保存生命周期、宿主集成和多尺寸渲染。记录为 [instinct-full-regression.json](previews/instinct-full-regression.json)。 |
| 插图内选择浏览器 | 12 组通过，覆盖三处抉择 × 两项选择 × 中英文。手柄验证逐页阅读、B 跳至选择页、确认、存档恢复与两种猎物满库存完成；未确认时世界保持冻结。记录为 [cutscene-choice-checks.json](previews/cutscene-choice-checks.json)。 |
| 任务与经营浏览器 | 50 项通过，包含 20 项双语任务说明与日志恢复、18 项储粮任务及 12 项猎物饮水和岸边收集。记录为 [cutscene-gameplay-checks.json](previews/cutscene-gameplay-checks.json)。 |
| 群猎操作浏览器 | 37 项通过，覆盖真实攻击、重踏侧闪、兽群行走与存档恢复、满库存猎获和任务完成。站定生命由 122 降至 74，侧闪保持 122。记录为 [cutscene-hunt-checks.json](previews/cutscene-hunt-checks.json)。 |
| 稀有猎物浏览器 | 大象、长颈鹿的独自狩猎与带队狩猎四组检查通过，无浏览器错误。带队时两组主角均保持满血，同伴参与伤害结算。记录为 [release-rare-wildlife-checks.json](previews/release-rare-wildlife-checks.json)。 |
| 浏览器宿主集成 | 16 项通过。独立页面与沙箱播放器均验证移动、暂停、日志、存档恢复、损坏存档备份恢复及后台通知；沙箱另验证不透明来源与自定义按键映射。记录为 [cutscene-integration-checks.json](previews/cutscene-integration-checks.json)。 |
| 浏览器生命周期 | 10 项通过。覆盖独立页面与宿主的镜头恢复、备用存档、停止渲染时保存、暂停摇杆归中、设置保留及预览存档隔离。记录为 [cutscene-lifecycle-checks.json](previews/cutscene-lifecycle-checks.json)。 |
| 多尺寸画面 | 1024×768 七个场景、640×480 中文剧情与战斗经营页面、1280×720 宽屏检查通过，无 WebGL 或浏览器错误。记录为 [cutscene-rendering-checks.json](previews/cutscene-rendering-checks.json)。 |
| 分支与结局浏览器 | 21 项通过。真实手柄输入验证第七章 X／Y、两种猎物、两种用水选择及保存恢复，检查双语分支图文、两条自行归途、草原返绿与水位上涨。记录为 [instinct-checks.json](previews/instinct-checks.json)。 |
| 双语剧情浏览器 | 48 项通过。覆盖二十四章任务表、十六场共六十四页图文、模拟冻结、读档标记和本能分支重逢。记录为 [instinct-localization-checks.json](previews/instinct-localization-checks.json)。 |
| 猎物饮水浏览器 | 12 项通过。覆盖四种猎物往返、饮水存档恢复、手柄潜行接近与逃跑、岸边追猎和收集。记录为 [instinct-drinking-checks.json](previews/instinct-drinking-checks.json)。 |
| 中文字库 | 嵌入字体覆盖 1037 个字符；当前 Rust 文本、中文剧本与构建文本的汉字缺字数为 0，字体加载清单包含分支与剧情选择全文。 |
| 商店资料 | 项目检查通过，0 错误、0 警告。 |
| ARM64 包 | 98 个文件通过文件清单、内部校验和、ARM64 ELF、模型、插画和音乐嵌入、凭据及本机路径检查。 |
| WebAssembly 包 | 102 个文件通过文件清单、内部校验和、WASM、模型、插画和音乐嵌入、凭据及本机路径检查。 |

主线回放以确定性伤害结算战斗目标，用于验证流程与存档，不能代替全程手柄试玩。
浏览器检查使用 640×480 实际渲染画面和按键输入。

## 画面与交付

- [结局草原与水源画面](previews/ending-season-sheet.png)：上排为碧水潭，下排为裂石泉；左列为结局前，右列为结局后。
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
| [掌机 ARM64](dist/com.reasno.savanna-pride-1.1.3-aarch64-unknown-linux-gnu-lite.gzl) | `b048ed38e82e69c2e466cb1bfeb04869da7f497e755c6f342edf3ca9da63f584` |
| [浏览器 WebAssembly](dist/com.reasno.savanna-pride-1.1.3-wasm32-unknown-emscripten-full.gzl) | `8921f306647e6aad615499c659125720eeed36b11ff415a1dfd22df9a57fbb6c` |

外部校验和见 `dist/SHA256SUMS.txt`。

## 实机与分发边界

掌机配置为 640×480、均衡画质、32 帧循环上限。
本次构建未部署至 R36S，帧率、屏幕稳定性、碰撞与主观操作体验尚需实机验收。
商店分发由仓库的 GitHub 工作流构建并发布双端包；
`main` 推送发布开发版，版本标签发布正式版。
