<p align="center">
  <img src="docs/images/logo.svg" width="96" alt="HyperConnect Cyanmod">
</p>

<h1 align="center">HyperConnect Cyanmod</h1>

<p align="center">
  <b>深青色的互传工作台。The hyper-local desktop workspace for your Xiaomi devices.</b>
</p>

> [!IMPORTANT]
> **v2.4.0-cyanmod.1 · 首个界面重构预览**。从 [Aurum807/mi-hyperconnect-lite](https://github.com/Aurum807/mi-hyperconnect-lite) v2.3.1 分出的独立、非官方的社区改版：保留原项目的文件互传、剪贴板同步与原生 Rust 协议栈，重做桌面界面与视觉标识。**不隶属于小米，也不代表原项目作者的背书。**

<p align="center">
  <a href="https://github.com/upcyan/hyperconnect_cyanmod">GitHub 仓库</a> ·
  <a href="#界面预览">界面预览</a> ·
  <a href="#重构内容">重构内容</a> ·
  <a href="#通知与验证码能力调研">通知与验证码调研</a> ·
  <a href="#编译与运行">编译与运行</a> ·
  <a href="CHANGELOG.md">变更日志</a>
</p>

---

## 界面预览

以下图片由 Cyanmod 的 egui 界面在离屏软件光栅器中渲染，使用演示账号、演示设备和示例文件名，**不读取或展示真实用户的账号、文件或剪贴板**。离屏渲染用于检查布局，不等同于在桌面会话中对真实窗口、托盘或原生弹窗的验收。

| 登录 | 偏好设置 / 工作台 | 启动确认 |
| :---: | :---: | :---: |
| ![登录界面](docs/images/cyanmod/01-login.png) | ![偏好设置](docs/images/cyanmod/02-preferences.png) | ![启动确认](docs/images/cyanmod/03-launch.png) |

| 诊断弹层 | 发送文件 | 右键紧凑发送 |
| :---: | :---: | :---: |
| ![诊断弹层](docs/images/cyanmod/04-diagnostics.png) | ![发送文件](docs/images/cyanmod/05-send.png) | ![紧凑发送](docs/images/cyanmod/06-send-context.png) |

设置页和工作台使用两种文案与布局状态：首次设置可在完成偏好后进入启动确认；已完成后可从侧栏切换。列表可滚动，底部保留主要内容按钮。

---

## 重构内容

- **全新视觉系统**：以 `#08232D` 深海墨色导航栏、`#F4F8F9` 雾青画布、`#1EC8DA` 信号青为强调色；配套自绘 `logo.svg`、托盘图标与多分辨率 Windows 图标。
- **统一信息架构**：左侧固定导航，右侧为「页标题 + 状态 + 操作区」。登录页把账号与连接状态并排；偏好页把目录选择、五项互传开关和系统驻留分成清晰的卡片；启动页汇总设置并启动服务。
- **发送与弹层**：发送页重做文件队列、提示、可用状态与点击设备发送；设备发现、日志、脱敏诊断改用统一前景弹层。保留右键紧凑模式、发送后自动切换到完整模式的流程。
- **原生卡片同步换色**：传输进度、剪贴板提示与来文件确认沿用当前原生绘制机制，但换为相同的深青/信号青/绿色/洋红语义色。
- **模块化重构**：`crates/app/src/ui.rs` 重构为 `crates/app/src/ui/mod.rs` + `cyanmod/{theme,widgets,login,settings,launch,send,modals}.rs`；界面状态、传输队列与后台事件处理仍集中在原应用层，协议栈与 IPC 的职责保持不变。
- **改名边界**：Cargo 包名为 `hyperconnect_cyanmod`，可执行目标保留 `mi-hyperconnect` 兼容名，以便继承的 CI 工作流和原命令可用；窗口、菜单、托盘、安装脚本、安装标识与目录均为独立的 Cyanmod。应用数据目录为 `%LOCALAPPDATA%/upcyan/hyperconnect-cyanmod/`，配置目录为 `%APPDATA%/upcyan/hyperconnect-cyanmod/`。**不自动读取或迁移原项目的账号、私钥、配置与日志**；原项目数据如需继续使用，请先另行备份再手动迁移，不要删除或覆盖原安装。

---

## 通知与验证码能力调研

> **结论先行**：现有纯 Rust 客户端没有直接可用的安卓通知流转或短信验证码提取实现。只修改 Windows 界面无法让手机通知主动到达电脑。

| 目标能力 | 调研结论 |
| :--- | :--- |
| **小米手机通知主动显示在电脑** | 当前的 `NotificationTrans` 仅是网络设备声明中的空服务名，协议模型没有通知负载与订阅实现。一个现实可行的 MVP 是**另建安卓伴侣 App**，经用户明确授权使用 `NotificationListenerService` 读取指定应用通知，再由自建局域网加密通道送达 Windows 托盘守护进程。它**不等同于复用或破解小米 HyperConnect 的私有通知通道**。 |
| **短信验证码弹窗与一键复制** | 可作为上述伴侣 App 的一个最小功能：手机侧在授权应用的通知中识别候选验证码，电脑侧用非抢焦点的卡片显示并由用户显式点击「复制」。是否能拿到正文取决于目标 HyperOS/Android 版本的通知权限、折叠字段、锁屏策略和后台保活，须真机核验，不能承诺全覆盖。 |

完整证据、可行性边界、事件模型、权限与验收清单见 **[通知与验证码能力调研](docs/research/notifications.md)**（2026-12-23，131 行）。本次交付不包括安卓伴侣 APK、局域网通知中继或 Windows 验证码卡片；现有剪贴板提示不得等同于安卓通知同步。

---

## 核心能力与继承边界

以下能力继承自上游 v2.3.1 的 Rust 协议栈；本轮没有在实机上重新测试传输速率或内存数字：

- **多设备局域网会话**：基于 mDNS 发现，同一网络下的小米手机与平板可同时与电脑在线。
- **双向文件互传**：MiShare / MiExpress 发送与接收，支持通过资源管理器右键、发送到、独立发送窗口和拖拽发起。
- **跨设备剪贴板**：Universal Clipboard 文本与图片同步，原生桌面卡片显示内容摘要。
- **本地账号模式**：扫码登录小米账号，凭证、会话与设备身份保存在本机私有目录；不依赖小米官方 PC 程序。
- **诊断与脱敏**：内置日志解析，支持复制自动脱敏后的反馈；公开分享前仍需人工复核。
- **许可与来源**：协议层源自 [ZeroFormStudio/HyperClix](https://github.com/ZeroFormStudio/HyperClix)（MIT）；内置 `skywind3000/kcp`（MIT）；其余许可与修改说明见 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。

> 上游历史性能表中的 `50–60 MB/s`、`~22 MB` 等数字是原作者在特定环境下的记录，不是 Cyanmod 界面的性能承诺；本轮未对峰值吞吐或常驻内存重新采样。上游仍适用其非官方、非商业与局域网隐私说明。

---

## 编译与运行

### 源码构建

需要 Rust ≥ 1.92（`rust-version = "1.92"`，edition 2024）、`protoc`（Protobuf 编译器）以及可用的 C 编译器（编译 `crates/core/vendor/kcp/ikcp.c`）。当前开发构建使用 Rust 1.100.1 / Windows x64 MSVC 验证。

```powershell
git clone https://github.com/upcyan/hyperconnect_cyanmod.git
cd hyperconnect_cyanmod
cargo test --workspace
cargo build --release
.\target\release\mi-hyperconnect.exe --version
```

Linux 构建还需要 GTK3/X11 开发包、`pkg-config` 与开发文档常见依赖；本轮只在 Windows 主机上执行了编译、单元测试与离屏渲染检查，没有声称重新验证 Linux 链接或桌面行为。

### 运行参数与发布

- `mi-hyperconnect`：启动设置并连接后台服务；
- `mi-hyperconnect --daemon`：后台驻留、托盘与原生通知卡片；
- `mi-hyperconnect --settings` / `--send-ui [文件或文件夹...]`：直接打开设置 / 发送；
- `mi-hyperconnect --status` / `--send <文件...>`：查看状态 / 无界面发送；
- `mi-hyperconnect --preview-step 1|2|3|4|5|6`：用合成数据打开对应界面预览（需要图形后端）。

发布脚本在 `scripts/package-release.ps1`，当前包名为 `HyperConnect-Cyanmod-v2.4.0-cyanmod.1-win64`。**本轮只完成本地构建与验证，未推送版本标签、未生成 GitHub Release，也未执行原项目的自动发布流水线。** 发布后若向用户分发，请核对 `SHA256SUMS.txt` 并保留上游与第三方许可。

---

## 应用数据与卸载

1. 在 Cyanmod 设置底部选择「退出程序」，或结束 `mi-hyperconnect.exe` 进程。
2. 卸载时请先审阅脚本对自启、右键菜单与「发送到」入口的清理范围，再按需执行；不要删除不属于 Cyanmod 的原项目数据或原项目安装。
3. Cyanmod 自身使用的本地目录为：`%LOCALAPPDATA%/upcyan/hyperconnect-cyanmod/` 与 `%APPDATA%/upcyan/hyperconnect-cyanmod/`。如需清除本地账号凭证或配置，请先备份、确认路径，再手动清理；不要误删下载目录中的其他文件。

---

## 常见问题与已知限制

- **与新界面的旧说明不同**：本 README 已按 Cyanmod 可执行文件、数据目录与界面更新。历史 CHANGELOG 中保留的原项目名称和命令属于上游记录，不代表 Cyanmod 当前入口。
- **手机/平板发现不到电脑或连接超时**：优先确认处于同一局域网、无 AP 隔离、Windows 网络配置为专用网络，并确认手机与电脑登录同一小米账号。原项目日志诊断可辅助定位 36018、防火墙或虚拟网卡问题，但诊断提示是排障线索，不是本轮实测结论。
- **原有配置是否沿用**：不沿用。因路径与安装标识已独立，旧凭证应手动迁移并复核目录权限。
- **本轮验证范围**：Rust 格式检查、严格 Clippy、工作区测试与 Windows debug 构建在本机执行；桌面界面以离屏光栅截图检查布局。未执行真机文件互传、系统托盘或原生悬浮窗交互、Linux 实际构建或真实手机通知验证。

---

## 免责声明与许可

- Cyanmod 是个人学习与审美改版，非商业、非官方，与 Xiaomi Technology Co., Ltd. 无从属或授权关系。
- “小米”“HyperOS”“小米互联”等名称是各自权利人的商标；本项目不包含原厂二进制、DLL、SDK 或官方商标 Logo。
- 协议互操作部分的版权与许可属于原项目及 HyperClix/KCP 等贡献者；Cyanmod 的界面重构、图标与新增文档在本仓库同等 MIT 许可下提供，见 [LICENSE](LICENSE) 和 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)。
- 上游原作者：Aurum807；Cyanmod fork 维护账号：upcyan。请到 [upcyan/hyperconnect_cyanmod](https://github.com/upcyan/hyperconnect_cyanmod/issues) 提交 Cyanmod 相关问题，不要将本改版的行为误归因于上游。

