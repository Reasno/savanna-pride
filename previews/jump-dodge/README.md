# 狮子跳跃与闪避

- 朝狮头前方移动（含斜前方）时按 B：沿输入方向跳跃。
- 朝侧后方移动时按 B：沿输入方向闪避。
- 单按 B：后撤闪避。
- 其余按键及镜头操作使用既定映射。

跳跃包含屈腿蓄力、后腿蹬地、腾空收腿、前爪着地与后腿落地。
闪避保持低重心，身体向移动方向倾斜，脚掌错开支撑和制动。
跳跃与闪避分别记录动作状态，跳跃不提供闪避保护。

[跳跃原速视频](jump.mp4) · [后撤原速视频](dodge-back.mp4) ·
[左侧闪](dodge-left.gif) · [右侧闪](dodge-right.gif)

GIF 适度放慢，便于观察关节动作。MP4 使用游戏中的动作时长。

[跳跃动作对照图](jump-comparison.jpg) · [闪避动作对照图](dodge-comparison.jpg) ·
[生成视频参考](../../references/motion/README.md) ·
[确定性测量](motion-measurements.json)

掌机与浏览器安装包位于 [dist/jump-dodge](../../dist/jump-dodge/)，
校验和见 [SHA256SUMS.txt](../../dist/jump-dodge/SHA256SUMS.txt)。
R36S 网络不可达，本次尚未完成真机安装与手感验收。

验证：329 项逻辑与模型测试、36 项原生测试通过，完整浏览器回归为
19 组、540 项检查。见[验证记录](../../VALIDATION.md)。
