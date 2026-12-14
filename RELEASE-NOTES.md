# Timoa 1.3.5 · 2026-12-15

- 新增「重复播放提示音」，默认关闭。可在「设置 → 更多设置」中开启，适用于闹钟和倒计时。
- 开启后，每 10 秒重播一次提示音，直到关闭提醒或到达计划结束时间。长音频会等播完再重播。
- 提前 5 分钟提醒、计划结束提醒和整点、半点报时仍只响一次。静音时只弹窗。
- 闹钟编辑器会显示当前的响铃方式。新开关随备份一起保存，导入旧备份时默认关闭。

## Changes

- Enable **Repeat reminder sound** in **Settings → More settings** for alarms and countdowns. It is off by default.
- Sounds repeat every 10 seconds until you dismiss the reminder or the plan ends. Longer sounds finish before they play again.
- Five-minute warnings, end reminders, and hourly and half-hour chimes still play once. Silent reminders only show a popup.
- The alarm editor shows how the sound will play. Backups include the setting. Restoring an older backup leaves it off.

---

# Timoa 1.3.4 · 2026-12-12

- 修复托盘模式或主窗口最小化时，提醒弹窗可能空白或出现在屏幕外的问题。
- 提醒打开后，主窗口最小化也能继续看到提醒。切换主题时，「关于」和确认弹窗仍跟随主窗口。
- 超长的闹钟或倒计时名称会在提醒里省略显示，确保操作按钮可见。
- 闹钟编辑器明确说明，每次提醒只播放一次提示音，可以在计划结束时额外提醒一次。

English: Keep reminders visible in tray mode and when the main window is minimized. Preserve dialog ownership across theme changes, keep actions accessible with long reminder names, and clarify the optional end reminder and one playback per alert.

---

# Timoa 1.3.3 · 2026-11-29

- 闹钟计划新增「结束时提醒」。设置结束时间并开启该选项后，开始和结束各提醒一次，结束时沿用所选提示音。
- 开始后重启 Timoa 仍会保留待触发的结束提醒。已有计划及旧版备份的结束时间继续显示，结束提醒默认关闭。
- 同一计划的开始弹窗仍打开时，结束提醒会接替它。下一项安排和精简悬浮窗会显示即将到来的结束提醒。

English: Optional reminders at the end of an alarm's scheduled time range. End reminders use the selected sound and survive a restart after the start has been processed. Existing plans and older backups keep their displayed end times and have end reminders disabled by default.

---

# Timoa 1.3.2 · 2026-11-22

- 修复部分情况下点击“再来一轮”后，提醒窗口空白、无法正常关闭的问题。
- 调整提醒窗口的创建与释放时机，完善连续提醒的衔接和显示刷新。
- 保留原有界面、主题、字体、计时功能与数据格式，继续提供 x64/x86 便携版及安装包。

English: Fix blank or unresponsive reminders after starting another round. Improve reminder window lifecycle, queued notifications and repaint scheduling while preserving the existing interface, features and data format.

---

# Timoa 1.3.1 · 2026-11-14

- 修复主题颜色按钮的模糊和横向拉伸变形，按按钮实际尺寸与屏幕缩放绘制。
- 固定圆角与选中边框的尺寸和居中关系，去掉模糊光晕，保留原有渐变配色、悬浮及按下反馈。
- 延续 1.3.0 的功能、字体与软件渲染方式，提供 x64/x86 便携版和安装包。

English: Sharper theme buttons at their actual size and display scale, consistent corners and selection outlines, and no blurred halo. Existing colors, gradients, interactions and application features are preserved.

---

# Timoa 1.3.0 · 2026-11-08

- 默认使用软件渲染，减少 GPU 驱动和渲染资源占用，保留读屏支持。
- 重复提醒复用同一个窗口；优化多条提醒的衔接，倒计时与闹钟优先显示，过时的报时提示不再延后弹出。
- 保留六主题、深浅模式、渐变按钮与菜单阴影；中文继续使用更纱黑体的真实常规/加粗字重及 DirectWrite 原生绘制。
- 单 EXE 改用未加壳的原生 PE，安装包采用 LZMA 压缩；便携文件增大，以减少启动解压与专用内存开销。
- 继续提供同一套源码构建的 Windows 7 SP1–11 x64/x86 便携版与安装包，无需额外运行库，数据和备份格式保持兼容。

English: Software rendering by default, retained accessibility and native Windows font coverage, one reusable reminder window with priority scheduling, preserved gradients and menu shadows, ordinary portable PE files and LZMA-compressed installers. Windows 7 SP1–11 x64/x86 builds share the same source and data format.

---

# Timoa 1.2.0 · 2026-10-23

- 新增六套配色主题：默认金、雾蓝、青竹、暮紫、玫瑰、暖橘，每套均适配浅色与深色模式。
- 中文界面采用更纱黑体 Sarasa UI SC 的真实常规与加粗字重，裁切内置字库并保留字形微调信息；未内置的自定义文字由系统字体补齐。
- 新增整点报时、半点报时，提供独立开关与悬浮说明，设置随备份导出和导入。
- 倒计时与闹钟名称支持历史记录、直接选择和独立删除，记录随备份保存。
- 下一轮快捷时长独立展示在更多设置下方，便于直接调整。
- 减少字体数据重复复制，播放结束后释放音频缓冲区，并减少隐藏页面的重复计算。
- 调整主题按钮的圆角、选中标记与居中间距，完善导航按钮的状态切换。
- 继续提供 Windows 7 SP1–11 的 x64、x86 单 EXE 与安装包，无需另装运行库。

---

# Timoa 1.1.5 · 2026-10-17

- Windows 版本统一为 64 位 x64 和 32 位 x86，同一套源码，目标支持 Windows 7 SP1–11；每种架构提供单 EXE 与安装包，无需另装运行库。
- 专注页面支持 1 秒内三次 M 开始、继续或再开一轮，N 暂停。
- 倒计时卡片和精简悬浮窗显示预计结束时间。
- 自动循环倒计时，可用分钟:秒滚轮设置轮次间隔；00:00 按 1 秒处理。
- 三个可自定义的下一轮快捷时长，结束提醒保留“再来一轮”和“我知道了”，布局更紧凑。
- 一周页面增加每日专注时长、完成轮次和小时柱状图；使用 0、30、60 分钟固定刻度，悬浮查看具体时长。
- 更多设置增加易懂的悬浮说明，覆盖深浅色和简体、繁体、英文。
- 新增内置音乐《花火大会》《黄昏之时》，均带 0.8 秒淡入、0.8 秒淡出，可完整试听。
- 新增设置和每日统计随 JSON 备份保存；自定义音频仍不包含在备份中。旧累计值保留，每日明细从支持此功能的版本开始记录。

English: Unified Windows 7 SP1–11 x64/x86 portable EXEs and installers from one source tree, focus keyboard shortcuts, expected finish times, automatic countdown loops, three next-round presets, compact reminders, daily/hourly focus charts with a fixed 60-minute scale, clearer tooltips, and two new built-in music clips with 0.8-second fades. New preferences and statistics are included in JSON backups; custom audio files are not.

感谢 [@malinfossum](https://github.com/malinfossum) 的 [Tidsro](https://github.com/malinfossum/tidsro) 提供最初灵感与六段基础铃声。

Designed By MOTAN

---

# Timoa V1.1.0

- 新增单一专注：设置与倒计时合并到首页卡片，提供进度、暂停、重置与移除。
- 新增正计时：支持暂停、继续、重置和完成本轮；完成后计入总专注时长。
- 正计时与倒计时互斥，开始或继续一项会自动暂停另一项并保留进度。
- 新增精简悬浮窗：显示当前计时和未来 30 分钟内的闹钟，支持置顶、拖动、边缘缩放与关闭到托盘。
- 设置新增“更多设置”，单一专注与正计时默认关闭，兼容已有数据与备份。
- 试听按钮改为圆形播放/暂停图标样式。
- 浅色计时卡片与其他卡片统一背景，页面内图标随主题切换；深色卡片与程序图标保持原样。
- 放大一周页面的日期切换箭头。
- 操作提示在 10 秒后自动消失。
- 新增界面覆盖简体中文、繁体中文、英文和深浅色主题。

## Timoa V1.0.1

音频选项增加独立试听按钮和悬浮反馈；闹钟新建/编辑、删除确认在页面内完成；
空状态主按钮居中；滚动条留出独立空间；统一按钮选中、按下与焦点处理；
新增可保存的深浅色模式、总专注时长；更新金黑色图标；矢量渲染平滑细线和圆角。

自定义提示音可连续添加多段，设置中独立试听和删除；删除声音后相关计划改为静音。
底部移除快捷键和托盘说明，只保留设置页的 Designed By MOTAN。

用户检查后调整：选择控件禁止焦点层拦截第一次点击，选项提交在弹层关闭前完成；
主题与语言合并为并排控件，菜单仅在需要滚动时保留滚动条空间；
累计专注时长居中，声音面板随内容高度收缩，主按钮明确使用微软雅黑 UI 常规字重。

导航按钮使用持续的选中底色，避免按下、悬浮和鼠标焦点在切页时反复切换色值。
底部署名抵消滚动区域左右内边距差，按完整窗口中心对齐。

总专注时长累计每轮自然完成的设定时长，删除完成记录后保留，清除计划或恢复设置不清零。
首次升级补入现存的已完成记录，之前已经删除的记录无法恢复。

针对偶发首启底部透明条增加初始重绘处理，因尚未复现，效果需在实际使用中确认。

发布前从代码与逻辑层面审查 JSON 备份和开机启动，修正导入设置应用、导入写盘错误处理、
启动路径核对、Windows 禁用状态识别与安装器启动项迁移。未实际操作这些功能进行验证。

## 致谢 / Acknowledgements

感谢 [@malinfossum](https://github.com/malinfossum) 的 [Tidsro](https://github.com/malinfossum/tidsro) 项目，提供 Timoa 最初的灵感与内置铃声。

Thank you to @malinfossum and Tidsro for the initial inspiration and the built-in chimes.
