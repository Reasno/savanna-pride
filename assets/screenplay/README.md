# 剧情插画

主线有十七处图文演出，每处配四页叙述。`0.png` 至 `14.png` 为其中十五幅插画。
第十二章的猎物抉择采用 `5.png`，呈现三头狮子在猎场休整的场景。
插画通过 `GenerateImage` 生图能力生成，采用统一的电影感动物绘本风格：
真实猫科形态、手绘油画笔触、赭金草原与青灰阴影。
角色、地点及动物数量按照 `SCREENPLAY.zh.md` 的对应剧情构图。
画面不含文字、界面或边框，叙述由游戏阅读页显示。

`generated/` 保留 2560×1440 原图；游戏使用 1280×720 PNG，
以控制单幅纹理解码内存。`generated/manifest.json` 记录章节映射、来源和校验和。
运行时逐幅加载，切换场景后释放上一幅纹理。
十五幅合图为 `previews/screenplay-generated-illustrations.jpg`。

`bereaved-reunion.png` 为纳拉在岩壁下暂歇时的近景；
`own-way.png` 为主角独自辨认归途的近景。
`bereaved-home.png` 为主角与成年同伴回营的近景。
三图由 `scripts/instinct-art.py` 裁切上述已生成的插画，
分别使用 `4.png`、`13.png` 与 `14.png`。

第三章的 `1.png` 呈现主角与独自饮水的塞娜；第十六章的 `11.png` 呈现大旱中五头成年狮在裂石泉集体饮水。现场已有幼狮随母狮同行，没有幼狮时只显示成年狮群。原图为 `generated/sena-water.jpg` 和 `generated/pride-drought-water-adults.jpg`，运行时采用 1280×720 PNG。

第十五章的 `7.png` 呈现四头成年雌狮在彩绘岩下重逢，雄狮站在外侧，
背景为带彩绘纹样的赭色岩石与旱季草场。原图 `generated/painted-stones-drought-reunion.jpg`
由 `GenerateImage` 生成，运行时采用 1280×720 PNG。

第二十章的 `splitrock-standoff.png` 呈现两头雄狮隔着裂石泉对吼。
原图为 `generated/splitrock-standoff.jpg`，运行时采用 1280×720 PNG。

第十章使用专用插画 `west-boundary.png`：西坡领地石旁的雄狮休整，
塞娜与纳拉在迎风草坡守望。第十八章使用专用插画 `thorn-boundary.png`：
雄狮站在泉岸南侧的领地石上，四头雌狮沿荆棘兽道守候。
两幅由 `GenerateImage` 生成，运行时采用 1280×720 PNG；
原图及校验和记录在 `generated/manifest.json`。
