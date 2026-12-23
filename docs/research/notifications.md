# 安卓通知实时显示与短信验证码一键复制：可行性研究

> 调查日期：**2026-12-23**。
> 范围：本地只读源码、公开上游源码与官方文档。未编译/运行客户端、未连接手机、未进行实机或抓包测试，未修改业务代码。

## 1. 结论与推荐路线

| 需求 | 可行性结论 | 成立条件与边界 |
| --- | --- | --- |
| 安卓/小米手机通知主动实时显示在 Windows | 现有纯 Rust 客户端**没有可用的通知业务实现**，仅改 UI 不够。新增安卓配套 APK 后可自建通道实现，但不等同于复用 HyperConnect。 | 用户安装授权 Android `NotificationListenerService`；系统向监听器投递通知，APK 后台送达已配对电脑。需额外移动端组件，不能保证永不漏发。 |
| 短信验证码自动弹出并一键复制 | 在上述自建通道上，可作为最小功能实现；不是现有 Universal Clipboard、小米账号或小米验证码服务的现成调用。 | 短信以系统通知送达监听器时可实时尝试识别；通知折叠/更新、锁屏、后台冻结、识别误报及延迟有待实测，不保证覆盖全部短信或格式。 |

**推荐 MVP**：安卓伴侣 APK 只读用户选定应用的通知 → 本地提取验证码 → 自建局域网 TLS/配对通道 → Windows 守护进程仅发窄化事件 → 非抢焦点卡片显示代码及明确“复制”按钮。

不自动填写、不自动上云、不接管或替换默认短信应用，也不在后台静默改写系统剪贴板来模拟复制。通用通知显示与 OTP 提取设为独立开关；敏感代码默认只在安卓端解析，电脑不拿整条短信。

### 建议实施顺序与研究尺度

1. **先做本地数据面与威胁模型**：确认要显示的应用白名单、是否只要短信 OTP、锁屏及保留策略；先定事件 TTL、撤回、复制的用户反馈，再谈识别规则。无需先逆向厂商闭源客户端。
2. **再做最小安卓采集与提取**：仅通知使用权，针对许可应用做撤回/修订监听和结构化 OTP 候选；用合成或明确许可的脱敏样本建立金标。此时不实现空泛的“全应用全历史同步”。
3. **做配对与本地传输**：电脑只收已配对设备事件，验证错误配对、断连、证书替换和旧消息；只收 OTP 的版本优先窄事件，不将无关通知内容写盘作调试的默认路径。
4. **最后在 Windows 接入独立 UI/IPC**：先只显示“可能”状态再逐步开通复制，核对锁定、过期、剪贴板与日志泄漏；验收通过前不承诺“实时”、精度或安全等级。
5. **可选补充独立评审**：确认纯通知在目标 HyperOS 上确实漏收/残缺且用户确有需求，才评估 `RECEIVE_SMS` 或 `READ_SMS` 的权限披露、分发政策和专门测试；不要因调研可写便默认纳入首版。

**证据分级速查**：

- **已证实**：本地仓库没有通知业务实现，通知仅是空服务声明；上游 HyperClix 同理；官方有跨设备通知产品且手机间验证码能力有版本/设备门槛；Android 通知监听用户授权与 Android 15+ 屏蔽有官方文字依据。
- **可推断**：额外 APK 加独立监控、窄字段、已配对 TLS 可实现限定范围 MVP；确定性抽取和显式复制可在用户授权/验证后工作；纯通知不能覆盖全部短信。
- **未知**：具体 HyperOS/短信应用在锁屏、后台、合并通知下实际交付何字段及延迟；官方 Windows AI 同步是否包含 OTP 提取/复制；第三方私有通知通道可否与独立 Windows 实现互操作；未有目标机实测及可宣称的准确率、漏发率或安全认证。

## 2. 仓库一手证据

本地根 `E:\Project Files\hyperconnect_cyanmod` 无 `.git`。与 Aurum807/mi-hyperconnect-lite 的 `v2.3.1` 标签（peel 后提交 `43fe935e9e6fecab446bf5a5f20d8ad1639f1974`）比较：`Cargo.toml` 版本 2.3.1，下列关键源码字节一致（SHA-256）：`crates/core/src/session/device.rs`、`crates/core/src/session/mod.rs`、`crates/core/src/features/mod.rs`、`crates/proto/proto/lyra.proto`、`crates/proto/proto/features.proto`、`crates/app/src/daemon.rs`、README。

此结论只覆盖比对文件，不宣称整个工作区与上游完全相同。`THIRD_PARTY_NOTICES.md:5–13` 将协议及核心互操作归于 HyperClix；后者权属及第三方许可以其原仓库为准。

| 本地位置 | 直接证据 | 含义 |
| --- | --- | --- |
| [device.rs:58–94](../../crates/core/src/session/device.rs#L58-L94)、[session/mod.rs:59–80](../../crates/core/src/session/mod.rs#L59-L80) | `publish_notifications: true` 默认值；向 `NetworkDevice.services` 添加 `app="com.milink.service", name="NotificationTrans", data=[]`，注释称为供手机设备信息过滤。 | **已证实**：有通知服务“牌子”，不是通知抓取、接收、解码或显示。字符串不足以证明已打通 HyperConnect 通知流转。 |
| [features/mod.rs:1–4](../../crates/core/src/features/mod.rs#L1-L4)、[core/src/lib.rs:1–9](../../crates/core/src/lib.rs#L1-L9) | 功能只有 `clipboard`、`files`、`mishare`，说明为文件传输及 Universal Clipboard。 | 现成核心没有通知、电话、短信或验证码模块。 |
| [features.proto:46–125](../../crates/proto/proto/features.proto#L46-L125)、[lyra.proto:13–78](../../crates/proto/proto/lyra.proto#L13-L78)、[messages/mod.rs:6–18](../../crates/proto/src/messages/mod.rs#L6-L18) | 服务用 `DeviceService` 声明；类型化内容有剪贴板文本/文件/历史、相机、文件传输和 Lyra 控制，无通知/短信定义；`NotificationTrans` 只以字符串出现。 | **已证实**：仓库没有可直接引用的通知线上 schema。未搜索到实现，不等于证明官方绝无该能力。 |
| [logical.rs:55–79](../../crates/proto/src/messages/lyra/logical.rs#L55-L79)、[lyra.proto:163–207](../../crates/proto/proto/lyra.proto#L163-L207)、[policy.rs:10–84](../../crates/core/src/session/policy.rs#L10-L84) | 通用逻辑帧为 ServiceRequest/Response、Ack、Close、Sync、Auth、Upgrade；`DeviceService` 是声明。策略对 MiShare 要求 LAN/直连，其余默认 `Any`。 | 通用控制帧没有给通知业务负载格式；扩 Rust 信道不意味着手机愿意推送；LAN 策略更不是通知能力证据。 |
| [session/mod.rs:33–42](../../crates/core/src/session/mod.rs#L33-L42)、[handle.rs:386–438](../../crates/core/src/session/handle.rs#L386-L438)、[receive/logical.rs:172–200](../../crates/core/src/session/actor/receive/logical.rs#L172-L200)、[actor/logical.rs:163–181](../../crates/core/src/session/actor/logical.rs#L163-L181) | 可打开指定服务并接收回复。入站白名单 `INCOMING` 含相机、MiShare、本地剪贴板等，无通知；未知服务在握手分支忽略或记录。 | **已证实**：开源侧可建立逻辑信道，不等于已有认证后的通知订阅；仅加名字或放行不会自动出现数据。 |
| [clipboard/mod.rs:1–2](../../crates/core/src/features/clipboard/mod.rs#L1-L2)、[clipboard/mod.rs:296–327](../../crates/core/src/features/clipboard/mod.rs#L296-L327)、[clipboard/mod.rs:360–434](../../crates/core/src/features/clipboard/mod.rs#L360-L434) | 剪贴板走单独的 `pcmanager:universalClipboard`、手机剪贴板服务、MessageCenter topic 和 SDK 通道，要检查手机能力位；内容由 `ClipboardContent`、`send_text` 等驱动。 | 剪贴板是显式复制同步，不捕获通知。**推断**：把通知正文塞进现有 `send_text` 不能声称实现监听或自动同步。 |
| [daemon.rs:31–85](../../crates/app/src/daemon.rs#L31-L85)、[daemon.rs:281–325](../../crates/app/src/daemon.rs#L281-L325)、[popup_win32.rs:1–4](../../crates/app/src/popup_win32.rs#L1-L4)、[popup_win32.rs:43–64](../../crates/app/src/popup_win32.rs#L43-L64) | 守护进程编排登录、互传、剪贴板；会话选项用默认值（启用通知声明）。`DaemonEvent` 没有通知流；`ClipboardToast` 属剪贴板；Win32 弹窗更新只有传输、剪贴板、确认接收等。 | 已有弹窗是**本机事件提示**，不是 Android 通知监听器；只可借鉴非抢焦点、不占任务栏的思路，需另设通知事件与交互。 |

## 3. 上游与官方能力：事实和边界

### 3.1 HyperClix 与同类开源实现

- **HyperClix 没有已证实的通知业务实现。** 只读 `gh api` 查 `main`：HEAD `94b9a26b1e259dbabd934d2bbdb98b9ced27fae0`（2026-12-20，release v1.0.0）。其 `crates/hyperclix-core/src/features/mod.rs` 为 `apps/calling/camera/clipboard/desktop/mishare/relay`；`features.proto` 未见通知/短信消息；`session/device.rs` 同样只向 `NetworkDevice` 添加空 `NotificationTrans`（另有相机 P2P）。
- `crates/hyperclixd/src/notify.rs` 开头明确为 Freedesktop `notify-rust` 本机桌面通知，供接收文件等使用；README 的 Calling 也只明确来电通知。**不能把 HyperClix 写成“已有手机通知/验证码同步”。** 这不是对全部分支、历史提交、官方二进制的穷尽审计；私有扩展仍未知。
- **HyperConnectToolkit：第三方私有层证据，不是官方 API。** Apache-2.0 的 [silverpoetry/HyperConnectToolkit](https://github.com/silverpoetry/HyperConnectToolkit) 的 [README_EN](https://github.com/silverpoetry/HyperConnectToolkit/blob/main/README_EN.md) 说明其为 HyperOS **平板**的 Modern LSPosed 兼容模块（Android 14+、LSPosed API 101+），只修正本地发现前提，仍依赖小米账号、设备信任、原生认证；不保证手机/其他版本。
- [ARCHITECTURE §4](https://github.com/silverpoetry/HyperConnectToolkit/blob/main/ARCHITECTURE.md) 记载 MiLink 检查 `NotificationTrans`、`MiuiSynergySdk.launchAppFromPendingIntentSink`、`NotifTransClient.handleNotification`、`PIN_APP` 与主/被动流转通道，并处理平板形态门控、两通道竞争。**这证明私有订阅/点击涉及厂商类和状态机，不能用服务名替代。** 调研未运行模块、未审计全部 hook、未证明其与 Windows 开源端可互操作，也未找到其提供验证码提取的证据或可直接采纳的完整公开帧规格。本报告不把 hook 原厂闭源进程当成 MVP。

### 3.2 小米官方说明（产品功能，不等于开放协议）

- **跨设备通知有官方产品，但验证码场景写的是另一台手机。** [ab0004](https://hyperos.mi.com/continuity/abilities/ab0004) ：“在另一台手机上显示电话/短信/应用通知”包含“跨端接听电话、识别短信验证码”，需另一台为手机、**HyperOS 4 及以上**；同账号、同局域网、打开跨设备通知等。页面还分列电视/车，未宣称 PC 有独立验证码弹窗或一键复制，也无公开 API。
- **Windows 方向单独限定。** [ab0019 小米 Windows 互联](https://hyperos.mi.com/continuity/abilities/ab0019) 列同局域网、开启设备互联、电脑安装打开“小米互联服务”，以及 HyperOS 3 Beta+/HyperOS 4+ 等支持版本。其中“在 AI 对话框里使用同步手机通知”列为 AI 跨设备能力，需 HyperOS 4+、Windows 10 64 位 1903+、小米互联服务 2.0.x+；**这是官方产品/版本声明，不是独立通知或 SMS 协议文档**。未实测该 AI 路径能否读到短信验证码、是否可一键复制或导出。
- [能力总览](https://hyperos.mi.com/continuity/abilities) 对跨设备通知的短述为电视、车、另一手机。[ab0016](https://hyperos.mi.com/continuity/abilities/ab0016) 的通知同步指 iPhone↔小米手机或 Apple Watch 等，不能拼成 Windows 能力。若要求严格贴合官方手机形态，**已证实**的是上述产品场景与前提；**可推断**仅官方参与时可用其已发布能力，不能推出第三方 Rust 客户端可无授权复用之。无需也不建议为学习本项目功能安装闭源官方程序作隐藏依赖。

## 4. 推荐方案 A：Android 采集与自有局域网通道

**架构边界**：新增可独立安装、卸载的安卓伴侣 APK（尚待实现）。Windows 侧在 `mi-core` 加独立通知功能模块，`mi-app` 守护进程负责监听、配对、认证、IPC，UI 只消费授权后的事件。它不注册为 Lyra/MiLink 服务，不冒充原厂 PC，不改写小米会话，也不应强制用户登录小米账号。APK 的签名、分发与许可是项目决策，本调研未实现任何 APK。

### 4.1 安卓授权与采集

- **首选纯通知读取。** 实现 Android [`NotificationListenerService`](https://developer.android.com/reference/android/service/notification/NotificationListenerService)，由用户在系统通知使用权界面显式授权；配套页面说明用途、范围、撤销。回调读取 `StatusBarNotification` 的包名、key/ID（去重与更新）、发布时间、标题/正文/分类等；实现 `onNotificationRemoved` 处理撤回/清除，避免复制过期码。只读投递到通知栏的内容，不绕过应用隐私；并非所有应用都保证发出可读通知。
- **后台、重建与系统隐私。** 用符合 Android 规则的通知监听绑定/必要的前台服务及状态通知，不依赖 Activity 常驻；进程重建后 `onListenerConnected` 的已有通知作为基线，不把旧短信再当新验证码。官方 Android 15 [行为变更原文](https://developer.android.com/about/versions/15/behavior-changes-all) 本次直连超时；[官方转载镜像](https://android-docs.cn/about/versions/15/behavior-changes-all)（检索结果为官方内容转载，未作独立权威）记载对不可信 `NotificationListenerService` 的 OTP 通知未屏蔽内容读取限制及受信任例外。[Telephony.Sms](https://developer.android.com/reference/android/provider/Telephony.Sms) 还记载含 SMS Retriever 签名哈希短信的 `READ_SMS` 访问延迟 3 小时及特定豁免。**推断**：Android 15+/HyperOS 上纯通知 OTP 可能被屏蔽，开发前应复核官方原文并在目标机测试；MVP 只能作为可降级信号，不承诺绕过。
- **纯通知的缺口。** 典型短信“【某银行】验证码 123456，5 分钟内有效…”可能通过系统短信通知读到候选，但合并通知、折叠/截断、未发通知、聊天应用隐私处理都可能使正文不全或缺失。没有候选时应中性显示“可能有验证码”，绝不由通知标题猜；纯通知也不保证拿到全部历史或可靠发件人。只识别 4–10 位之类的假设不成立，覆盖面靠金标衡量。
- **可选短信补充（另一次明确审批）。** 可声明运行时 `RECEIVE_SMS` 接收短信到达广播（配置 `SMS_RECEIVED_ACTION` intent），或声明/运行时申请 `READ_SMS` 用 [`Telephony.Sms`](https://developer.android.com/reference/android/provider/Telephony.Sms) 查询收件箱必要字段（发件人、接收时间、正文）并关联去重；不是系统通知授权自动附带。均为需运行时保护/检查的高敏权限，商店分发受政策约束，侧载可能触发 Play Protect；不要承诺可上架。仅在用户知情启用后作漏通知/正文不全的补偿，不因拒绝授权而擅自读取其他渠道，流程还有独立授权页、权限检查、最小投影和卸载删除说明。
- **不要混用 Google Play 短信 API。** [SMS Retriever](https://developer.android.com/identity/sms-retriever?hl=zh-cn) / [SMS User Consent](https://developers.google.com/identity/sms-retriever/user-consent/request) 面向正在验证的 **App 自己签发的短信**：[服务端格式](https://developers.google.com/identity/sms-retriever/verify) 要求 ≤140 字节并提供该 App 的 11 字符签名哈希；User Consent 另有逐次同意及触发条件。**推断**：银行/网站等第三方发给用户的普通短信没有本 APK 的哈希，这些 API 不能成为任意验证码转发器。KDE Connect 等是另一套独立集成，不是本仓库现有能力。

### 4.2 最小事件、Windows 显示与复制

| 建议事件（新设计，非现有 wire 格式） | 字段与行为 | 限制 |
| --- | --- | --- |
| `notification.v1` | `event_id`、配对设备 ID、来源应用包名/显示名、通知 key/修订号、`posted/updated/removed`、接收时间，正文仅对许可应用筛选。 | 先不做全量历史、图像/图标、RemoteInput、actions、PendingIntent 或联系人；不默认包含金融/健康等敏感通知。 |
| `otp.v1` | 关联 `event_id`、纯数字/字母数字候选、掩码来源、规则版本/置信线索、有效期；默认不带整条短信。 | 在安卓侧抽取；多候选/低置信不排第一，不输出猜测为可复制码，更不把整条原始通知放日志或发第三方。 |
| `revoked/expired`、`heartbeat` | 撤回或到期禁用电脑复制按钮；状态可见，断线显示暂停，重连不把旧 OTP 当新码重弹。 | 防止旧码消费；让用户知道“实时”是否正常，不承诺无感可靠后台。 |

- **Windows 接入边界**：现有 `DaemonEvent::ClipboardToast`、arboard 系统剪贴板、Win32 弹窗和本机 IPC 属已有能力，但不能把新事件伪装成剪贴板同步。新增独立事件与受限 IPC 通道；可复用非抢焦点置顶卡片样式思路，让事件带 TTL、过期禁用、用户关闭/清空和脱敏状态。锁屏/会话不可交互时不向锁屏泄露，可通过 Windows 会话状态事件控制展示。
- **“一键复制”是用户触发披露**：显示已过期/被撤回的码不可复制；成功只执行 `CF_UNICODETEXT`（或已验证的 arboard 纯文本写入），不模拟粘贴、不自动提交到网页、不打开短信链接。Windows 剪贴板可由其他进程读取，复制后需明确反馈、按策略缩短保留或清除，并提供仅显示模式。短期加密缓存可用 DPAPI/OS 密钥库保护、TTL 后清理；是否写盘优先无落盘，若实现须避免崩溃恢复弹旧码及日志、崩溃转储、IPC 抓取泄漏。本调研未验证现有所有 IPC/弹窗路径的隐私属性，不宣称已经加固。

## 5. 自有通道、配对与隐私设计

- **首选局域网 TLS + 互信配对设备，不是明文 TCP。** Windows 守护进程单独监听 TCP（不要附到现有 Lyra/KCP 端口上制造能力假象）。首次由用户扫码或输入高熵一次性配对码，双方确认设备身份、交换登记长期公钥；配对窗口有时限/次数/速率限制，撤销后立即断链且移出白名单。手机私钥放系统密钥库，Windows 使用 DPAPI/原生密钥存储；证书/密钥私有权限与吊销。单向 TLS 验证电脑加安卓端应用层设备签名/已配对令牌是 MVP 候选；若双向 mTLS，必须验证登记过的对端身份、证书用途/有效期与配对关系，并避免首次任意自签即信任。以上均为设计，不称已实现或经过渗透测试。
- **不超范围组网。** 仅绑定选定局域网/私有接口，拒绝公网、UPnP、自动隧道；不要开放整个系统防火墙或盲从任意 Wi-Fi。应只开放本工具必要端口并提示网络隔离/热点/NAT 限制。自建通道不能继承小米的账号/信任或设备证书，也不要让伴侣 APK 使用小米账号/密钥。配对设备若已失陷，TLS 无法保护已被窃取的 OTP，这是端侧风险。
- **最小化数据与授权。** 默认关闭全部应用通知；在安卓选择器按应用 opt-in，先许可短信，再按需开放其他应用；忽略锁屏公共版本不应被当作明文可读。不要传 PendingIntent（可能含特权 token）、头像/附件、完整联系人列表、无关手机号。日志只记长度、规则版本、结果类别、建链/延迟等，不写通知正文、SMS、OTP、剪贴板、密钥；关闭云备份/跨设备备份、分析、第三方崩溃上报中的敏感正文，并在设置提供一键清除缓存/解除配对。不要请求无障碍、通讯录、定位、相机、麦克风等无关权限。通用通知如果包含敏感聊天，明确告知会显示在 PC 并允许应用黑名单、立即关闭及锁屏策略；不能宣称识别所有敏感内容。
- **其他路线取舍。** KDE Connect 等通知共享可作为已有用户部署的替代集成或减少采集端自研成本；仍需额外软件、授权、配对与 Windows 侧适配，不能保证 HyperOS 后台或 OTP 抽取，本调研未实机选择。HyperConnectToolkit/LSPosed 仅用于证明私有协议复杂度和版本依赖，不作普通用户的 MVP；不承诺绕过厂商认证、订阅检查或设备形态门控。

## 6. 验证码识别与测试策略

1. **分层信号**：先看 Android 通知是否已有可靠 OTP/类别提示（有则用，无则降级），再结合短信来源、通知正文锚点。来自消息 App 的普通文本、快递码、优惠码不该直接自动升级为登录 OTP。对短码/字母数字码/中英文标记都保留支持，不靠“全部数字”判断。
2. **确定性先做基线与评分（可推断）**：对正文做 Unicode NFKC/空白规整，保留位置；按“验证码/校验码/动态码/verification code/OTP/one-time code”等锚点、与锚点的距离、短信来源、token 边界及上下文打分。候选可为独立 ASCII 数字或字母数字 token，不能固定只有 6 位或仅数字；多位候选同分则不确定，优先显示用户选择而不是自动取第一个。至少一个数字的建议只作初始规则，通过金标验证，不硬切断真实业务。
3. **排除与边界**：标注过期时间、过滤旧消息；排除年份、金额、长订单/卡号、客服电话、域名/IP 中的数字、网页链接；对“优惠码”等折扣字眼降分或排除。不要仅凭正则可被“验证码”伪装的广告绕过；未知来源默认不自动给高置信。识别不到要失败关闭，提示人工看手机，不调用云 LLM 或第三方 OCR/解析服务。若后续用本地学习模型，须先有用户许可的代表性样本、误报评估及版本可回溯，不把用户短信发去训练。
4. **失败/时延定义**：一条短信可含多码、换行被通知截断、新码更新旧通知、若干应用替换通知正文；按通知 key/修订号去重并撤回对应事件。短信到达 ≠ 通知到达 ≠ Windows 展示，三个时间点分开记录（本地只记相对耗时/事件类型，不记正文），用可控短信或用户授权的合成测试衡量。当前没有样本统计、召回率或准确率，不提供未验证数字。
5. **最低测试式样**：中文/繁体/英文、4–8 位及更长、字母数字混合、带空格或连字符、多候选同分、验证码与客服号同句、银行金额/年份、过期/撤回通知、重连回放、通知标题只有“新消息”而没有正文、无目标应用通知/无网络。每个高置信抽取需经标注样本认可，优先减少误报；默认小范围应用，不承诺支持图片/语音消息或端到端加密不可读正文。

## 7. 风险与验收（以下实机项本次均未执行）

| 风险/未知 | 缓解与证据边界 |
| --- | --- |
| 没有额外手机组件或未授权 | 无法主动抓取通知；Windows 单独改 UI/协议不会产生数据。未取得额外权限前，现有剪贴板仍只处理用户已复制文本。 |
| 系统/ROM 差异、后台冻结、锁屏内容折叠 | 不承诺所有短信必弹；显示权限/连接状态、可重新授权、提供失败降级。Android 15+ 屏蔽与 HyperOS 优化需目标实机核验，未测。 |
| OTP 泄露、重放、广告误报 | 短时高价值数据；互相认证加密、TTL/撤回、默认不带上下文、最小权限、不记日志、显式复制；规则版本可更新，规则只用合成/授权样本评审。 |
| 私有 HyperConnect 逆向 | 未公开协议、混淆及版本门控、原生认证依赖、通道冲突、许可风险；MVP 不依赖伪装客户端或 hook 私有进程。 |
| 独立替代方案（如 KDE Connect） | 可能降低采集自研成本，但仍要集成、兼容测试、授权/隐私评估；本次没有安装或验证其 HyperOS 行为，不能当作已选定现成 OTP 方案。 |

**建议验收清单**（后续实现/测试工作中的门槛，本次没有通过项）：

- [ ] **功能隔离**：通知显示、OTP 抽取消分别开关；未授权、关闭、解绑时零推送/零弹窗；已有登录/Lyra、剪贴板、文件传输回归不受影响。
- [ ] **实机矩阵**：至少 Android 15+ 与目标 HyperOS 手机多例，亮屏/锁屏、前台/后台/省电、重启、权限撤销、断网/重连、通知更新/合并/清除；记录机型、ROM、权限与通知渠道设置，仅对实际覆盖版本宣称支持。
- [ ] **实时与漏发**：可控短信/通知实测到电脑的端到端时延分布、漏收率、重连表现；不以局域网理论延迟或文件传输性能作为证据。无法从通知读到时不猜，可选短信补充单独记成败和权限。
- [ ] **复制流程**：以后经用户授权测试目标流程，点击后 `Ctrl+V` 得完全一致的代码，成功/TTL/撤回/清空可验证；锁屏不显示私有令牌，不自动发送、不自动提交；无系统剪贴板历史、日志或崩溃文件意外残留。此研究没有执行该测试。
- [ ] **抽取质量**：标注脱敏/合成样本覆盖 §6，统计高置信误报与漏报，低置信不得自动选中；发布前说明支持范围、规则版本、广告排除和待测边界，不拿未验证准确率宣传。
- [ ] **安全与隐私**：未配对/错码/过期配对、重放、证书替换、超长/畸形/高频事件、重连旧事件、本机他用户/代理/抓包/日志泄漏均应有测试；依赖与许可审计、签名更新和撤销配对。`RECEIVE_SMS/READ_SMS` 或可选 `READ_SMS` 单独评审、核对商店/侧载政策，禁止以关闭系统安全校验换便利。

## 8. 证据表（均查看于 2026-12-23）

| 一手来源/查看位置 | 可支持的结论与限制 |
| --- | --- |
| 本地仓库 `crates/proto/proto/features.proto:46–125`、`crates/proto/src/messages/lyra/logical.rs:55–79`；[Aurum807 v2.3.1](https://github.com/Aurum807/mi-hyperconnect-lite/tree/v2.3.1) | 已核对 schema 为剪贴板/相机/文件等，通用服务帧不是通知规格；本地关键文件与标签哈希一致。 |
| [HyperConnectToolkit README_EN](https://github.com/silverpoetry/HyperConnectToolkit/blob/main/README_EN.md)、[ARCHITECTURE](https://github.com/silverpoetry/HyperConnectToolkit/blob/main/ARCHITECTURE.md) | 第三方 LSPosed 模块依赖 HyperOS/原生认证；§4 记 NotifTransClient/MiuiSynergySdk，非公开 API；未运行/未采用，也未验证 OTP 功能。 |
| [HyperClix 提交 94b9a26b](https://github.com/ZeroFormStudio/HyperClix/tree/94b9a26b1e259dbabd934d2bbdb98b9ced27fae0)：`README.md`、`crates/hyperclix-core/src/features/mod.rs`、`session/device.rs`、`crates/hyperclixd/src/notify.rs` | 上游只声明空通知服务，未见通知业务；本机 Freedesktop 通知或来电提醒不等于手机通知流转。 |
| [小米 Windows 互联 ab0019](https://hyperos.mi.com/continuity/abilities/ab0019)、[跨设备通知 ab0004](https://hyperos.mi.com/continuity/abilities/ab0004)、[苹果互联 ab0016](https://hyperos.mi.com/continuity/abilities/ab0016)、[能力总览](https://hyperos.mi.com/continuity/abilities) | 官方文字限定 PC、其他手机/电视/车和苹果生态。另一手机识别短信码需 HyperOS 4+；PC 独立验证码能力未知，未给公开协议。 |
| [Android NotificationListenerService](https://developer.android.com/reference/android/service/notification/NotificationListenerService)、[Android 15 行为变更原文](https://developer.android.com/about/versions/15/behavior-changes-all)、[官方内容转载镜像](https://android-docs.cn/about/versions/15/behavior-changes-all) | 通知监听须用户授权；Android 15+ OTP 屏蔽信息取自官方转载镜像，原文本次超时，正式开发前应复核。 |
| [Telephony.Sms](https://developer.android.com/reference/android/provider/Telephony.Sms)、[Google Play Protect 警示指引](https://developers.google.com/android/play-protect/warning-guidance?hl=zh-cn) | `RECEIVE_SMS/READ_SMS` 等属敏感权限；Protect 指引列 READ_SMS/NOTIFICATION_LISTENER 等被滥用风险及最小权限原则。补充读短信单独立项，不作为默认。 |
| [SMS Retriever](https://developer.android.com/identity/sms-retriever?hl=zh-cn)、[User Consent](https://developers.google.com/identity/sms-retriever/user-consent/request)、[服务端验证格式](https://developers.google.com/identity/sms-retriever/verify) | 面向正在验证的自有 App、签名哈希及用户同意/时限，不能作任意 OTP 入口。 |

**剩余不确定性/阻塞**：没有目标真机、APK 或可运行原型，因此无通知时延/漏发/识别精度或任何安全实测结果；官方 PC AI 通知与验证码 UX 未实测；HyperConnect 私有通知协议/SMS 提取实现未公开或未核实；有没有覆盖目标短信通知的 Android 系统行为未知。上述是实施前需设计验证的未知，不是已证实不可跨越的硬阻塞。本次仅完成仓库与公开资料研究，唯一落盘文件为本报告。
