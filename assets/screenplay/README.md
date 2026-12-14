# 剧情插画

`0.png` 至 `14.png` 对应剧本中的十五处插画演出，每处配四页叙述。
插画通过 `GenerateImage` 生图能力生成，采用统一的电影感动物绘本风格：
真实猫科形态、手绘油画笔触、赭金草原与青灰阴影。
角色、地点及动物数量按照 `SCREENPLAY.zh.md` 的对应剧情构图。
画面不含文字、界面或边框，叙述由游戏阅读页显示。

`generated/` 保留 2560×1440 原图；游戏使用 1280×720 PNG，
以控制单幅纹理解码内存。`generated/manifest.json` 记录章节映射、来源和校验和。
运行时逐幅加载，切换场景后释放上一幅纹理。
十五幅合图为 `previews/screenplay-generated-illustrations.jpg`。
