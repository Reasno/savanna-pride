# 狮群：旷野之心 1.1.4 发布验证

正式版 `v1.1.4` 已发布到 GitHub 与 Gizlet 商店。
GitHub 将其标记为 Latest；商店状态为 `ready`、可见性为 `listed`，
默认稳定频道指向 `v1.1.4`，掌机与浏览器安装包的 SHA-256 均与商店记录一致。
源码提交为 `9523e7d2ea554987f8ecf18d5d13d934972968f4`。

新成员加入后随行打猎。独猎成员探索已开放区域、追击并击杀实际猎物，
收获按容量存入共享食物，剩余食物留在猎物身上。
排班页显示实际独猎收获和预计日耗，账本记录实际收支。
营地守卫在附近巡逻，攻击入侵的鬣狗与敌对狮子，目标离开范围后返回营地。
玩家远离时继续模拟。食物为零时独猎与守卫回营卧下，
保留排班；补回食物后恢复工作。
剧情带路、合猎与集体饮水优先按任务要求行动。
纳拉的幼狮在营地使用纳拉的休息位置。

243 项逻辑测试、23 项原生测试通过，覆盖二十四章的两种本能与两种用水抉择、
独猎读档、容量余量、四位守卫的远程战斗、范围外折返与缺食恢复。
完整浏览器回归的 434 项检查通过，覆盖手柄、剧情、同伴、音乐、
食物任务、集体饮水、存档恢复、沙箱运行与多尺寸画面。
专项检查通过：章节插画 10 项、泉边对峙 16 项、地理路线 22 项、
北岭剧情 64 项、护送 20 项；稀有猎物模拟与浏览器检查通过。
独猎与守卫的 3 项操作检查通过，包含远程击杀、实际收获与缺食回营。
640×480 调度、回营卧姿、守卫巡逻与集体饮水画面已复核。

掌机包 100 个文件、浏览器包 104 个文件通过清单、校验和、
ARM64 ELF／WASM、内嵌素材、字体、凭据与本机路径审计。
正式包的 ARM64 与 WASM 程序与已通过回归的程序逐字节一致。
安装包及校验和位于 `dist/1.1.4/`。

[GitHub 正式版](https://github.com/Reasno/savanna-pride/releases/tag/v1.1.4) ·
[Gizlet 商店](https://gizlet.io/github.com/reasno/savanna-pride) ·
[发布工作流](https://github.com/Reasno/savanna-pride/actions/runs/49475018185) ·
[完整回归](previews/1.1.4/ci/report.json) ·
[护送检查](previews/1.1.4/ci/escort-checks.json) ·
[北岭剧情](previews/1.1.4/ci/ridge-story-checks.json) ·
[猎手检查](previews/1.1.4/worker-ai/worker-ai-checks.json) ·
[狮群调度](previews/1.1.4/worker-ai/management.png) ·
[守卫巡逻](previews/1.1.4/ci/camp-guard-return-640.png) ·
[集体饮水](previews/1.1.4/ci/drought-pride-cub.png) ·
[包体审计](dist/1.1.4/release-audit.json) ·
[校验和](dist/1.1.4/SHA256SUMS.txt) ·
[程序比对](dist/1.1.4/executable-comparison.json)

R36S 实机验收未完成。
