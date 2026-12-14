# 剧情插画

`0.png` 至 `14.png` 为剧本使用的十五幅插画，十六处演出每处配四页叙述。
第十二章的猎物抉择采用 `5.png`，呈现三头狮子在猎场休整的场景。
插画通过 `GenerateImage` 生图能力生成，采用统一的电影感动物绘本风格：
真实猫科形态、手绘油画笔触、赭金草原与青灰阴影。
角色、地点及动物数量按照 `SCREENPLAY.zh.md` 的对应剧情构图。
画面不含文字、界面或边框，叙述由游戏阅读页显示。

`generated/` 保留 2560×1440 原图；游戏使用 1280×720 PNG，
以控制单幅纹理解码内存。`generated/manifest.json` 记录章节映射、来源和校验和。
运行时逐幅加载，切换场景后释放上一幅纹理。
十五幅合图为 `previews/screenplay-generated-illustrations.jpg`。

`bereaved-reunion.png` 为第三头成年狮留下时的近景；
`own-way.png` 为主角独自辨认归途的近景。
`bereaved-home.png` 为主角与成年同伴回营的近景。
三图由 `scripts/instinct-art.py` 裁切上述已生成的插画，
分别使用 `4.png`、`13.png` 与 `14.png`。
