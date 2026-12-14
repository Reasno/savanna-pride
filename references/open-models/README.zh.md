# 《狮群：旷野之心》动物与植物开放模型参考

`savanna-reference.blend` 按模型分组保存 CC0 网格，保留来源尺度，统一为灰模材质。`animals.png` 和 `plants.png` 是这些网格在 Blender 中渲染的侧面、正面和俯视图。同一行的三张图使用相同尺度；不同行为看清小模型采用独立取景。尺寸为对齐后模型在 Blender 中的宽 × 深 × 高。

在 Blender 中展开 `Savanna | CC0 reference geometry`，选择目标网格并按小键盘 `.` 聚焦。`Reference cameras and lights` 中每个模型有独立三视相机。`sources.json` 记录源文件地址、许可、版本、三角面数和 SHA-256。此库用于灰模比对，独立于游戏运行资产。

`source/grab3d-lion-light.glb` 是雄狮雕刻与绑定的源网格，许可见同目录的 `Grab3D-Lion-CC0.txt`。原 GLB 用于 Blender 制作，游戏包内使用适合运行时的三档网格和采样后的动作。

## 动物

| 游戏对象 | 开放模型 | 灰模与拓扑观察点 |
| --- | --- | --- |
| 雄狮、赤岩之王 | [Grab3D Low Poly Lion](https://grab3d.com/models/animals/low-poly-lion/)；[3DAssets.dev Male Lion](https://3dassets.dev/assets/savanna-wildlife-lion-male-standing-e2078874)；[Grab3D 高细节版](https://grab3d.com/models/animals/lion/)可在线放大对照 | 正面看眉眼、鼻梁和宽吻，侧面看厚实前肢和肘部转折，俯视看头颈至肩后的连续鬃毛。Grab3D 低模的 2,998 面是轮廓取舍样本。鬃毛按连续体量处理，发绺向下覆盖颊、胸和肩后。 |
| 雌狮 | [3DAssets.dev Lioness](https://3dassets.dev/assets/savanna-wildlife-lioness-a4576733) | 无鬃状态下检查肩胛和前胸如何接进前肢，比较背线、腹线、胯宽和尾根。 |
| 幼狮 | [3DAssets.dev Lion Cub](https://3dassets.dev/assets/savanna-wildlife-lion-cub-c825e39f) | 独立检查头身比、短吻、圆耳、掌宽和腿长。 |
| 瞪羚 | [3DAssets.dev Thomson’s Gazelle](https://3dassets.dev/assets/savanna-wildlife-thomsons-gazelle-93889d0d) | 狭胸、细长下肢、分趾蹄、后弯角及细颈。 |
| 斑马 | [Grab3D Zebra](https://grab3d.com/models/animals/zebra/)；[3DAssets.dev Plains Zebra](https://3dassets.dev/assets/savanna-wildlife-plains-zebra-6fd05a16) | 长吻、立鬃、蹄掌和肩胯比例；看 Grab3D 原材质的躯干条纹与腿部条纹走向。 |
| 疣猪 | [3DAssets.dev Common Warthog](https://3dassets.dev/assets/savanna-wildlife-warthog-683fe3be) | 扁吻、颊疣、上翘獠牙、背鬃和竖尾。 |
| 非洲水牛 | [3DAssets.dev Cape Buffalo](https://3dassets.dev/assets/savanna-wildlife-cape-buffalo-b920bae8) | 额前角座、向外伸展再上弯的双角、宽鼻和厚肩。Grab3D 的 [Buffalo](https://grab3d.com/models/animals/buffalo/)是美洲野牛，角型和肩峰不作为非洲水牛依据。 |
| 斑鬣狗 | [3DAssets.dev Spotted Hyena](https://3dassets.dev/assets/savanna-wildlife-spotted-hyena-767ec4a0) | 高肩低臀形成斜背，重点看颈肩体量、前后腿比例、圆耳和头宽。 |
| 长颈鹿 | [Grab3D Giraffe](https://grab3d.com/models/animals/giraffe/)；[3DAssets.dev Reticulated Giraffe](https://3dassets.dev/assets/savanna-wildlife-reticulated-giraffe-9d85623f) | 颈根从胸前抬起，检查肩高、前后腿长、蹄、头顶角突与耳朵。 |
| 非洲象 | [Grab3D Low Poly Elephant](https://grab3d.com/models/animals/low-poly-elephant/)；[3DAssets.dev African Bush Elephant](https://3dassets.dev/assets/savanna-wildlife-african-elephant-bull-3c1c133e) | 额头过渡到象鼻的连续形体，耳廓展开角度、四肢着地面和柱状负重。 |

雄狮软组织以实拍为准。后肢骨骼可交叉核对 [Onwuama 等：非洲狮后肢大体解剖](https://jvra.org.in/public/uploads/archivepdf/4975JVRA_Vol_03_Dec-2021_02.pdf)，重点是髋、膝、跗和趾的相对位置。3DAssets.dev 的雌狮和幼狮网格适合比较物种与年龄特征，其躯干和肢体连接较简化；准确比例和承重姿态以实拍与解剖资料为准。

## 植物

| 游戏对象 | 开放模型 | 观察点 |
| --- | --- | --- |
| 伞冠金合欢 | [3DAssets.dev Umbrella Acacia](https://3dassets.dev/assets/savanna-wildlife-umbrella-acacia-bd1adeec)；[Grab3D Olive Tree](https://grab3d.com/models/nature/olive-tree/)；[Grab3D Dead Tree](https://grab3d.com/models/nature/dead-tree/) | 以金合欢确定冠幅、冠高和伞面；另两款只参考枝干如何分叉、树冠如何分簇。可在线交叉查看 [rileyb3d 的 CC0 Umbrella Thorn](https://rileyb3d.com/library/umbrella-thorn-01)。 |
| 灌木 | [Grab3D Bush](https://grab3d.com/models/nature/bush/) | 矮而横向铺展的叶团、枝条从地面露出的位置、叶团间的负空间。 |
| 草丛 | [Grab3D Grass Clump](https://grab3d.com/models/nature/grass-clump/)；[3DAssets.dev Dry Grass Tussock](https://3dassets.dev/assets/savanna-wildlife-dry-grass-tussock-0dc184e8) | 对照从根簇向外弯的叶片和干草色层。远处保留草丛体量，细叶参考放在近景。 |
| 野花 | [Grab3D Daisy Patch](https://grab3d.com/models/nature/daisy-patch/) | 看花头高度错落、细茎弧线和花瓣与叶片的疏密。 |
| 水边草本 | [Grab3D Reed](https://grab3d.com/models/nature/reed/)；[Grab3D Cattail](https://grab3d.com/models/nature/cattail/) | 对照竖直茎、狭长叶、穗部剪影与成簇分布。 |

## 动作参考

`motion/` 中是 [Gobkit Free Animal Pack Vol.4](https://gobkit.com/freebies) 的狮子、斑马、大象原始 GLB。三个文件均有蒙皮和 `idle`、`attack`、`dead`、`walk` 四条动作。可在 Blender 导入 GLB，检查动作切换、关节串联和脚离地顺序。它们是风格化示例，不提供自然跑跳的物理证据。

[Quaternius Ultimate Animated Animal Pack](https://quaternius.com/packs/ultimateanimatedanimals.html)（CC0）提供疾驰和跳跃的绑定与动作示例；[kenchoo 的 Baby Lion](https://sketchfab.com/3d-models/baby-lion-c9599625dc474262aab754d7b63841f5)（CC BY 4.0，改编自 hendrikReyneke 的 *Baby-Lion*）可在线对照幼狮动作。两者都不在本地参考库内。

## 许可与来源

本地网格和三视图来自 [Grab3D CC0](https://grab3d.com/license/) 与 [3DAssets.dev CC0](https://3dassets.dev/license/)；动作文件来自 Gobkit。Grab3D 的对应许可文件、后两者的公开素材清单和实际下载地址见 `sources.json`。Grab3D 和 3DAssets.dev 对部分或全部模型披露了 AI 参与；本文以出版方披露为准。
