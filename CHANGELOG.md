# 更新日志

本文件记录 `wist-control` 的所有重要变更。格式遵循 [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)，
版本号遵循[语义化版本](https://semver.org/lang/zh-CN/)。

## [0.29.1] - 2026-12-30

### 新增

- `ReportGatewayStatus` 与 `GatewayRuntimeStatus` 新增可选字段 `deployment_mode`
  （`platform` / `self`）：网关随状态上报带出部署模式，中心据此在发布 infra 时匹配
  目标网关。字段可选，老网关 / 老报文不携带时可正常解析。

## [0.29.0] - 2026-12-27

### 变更

- 「证书下发」不再支持中心服务端 CA（`center-ca-s`）：移除常量 `CERTIFICATE_KIND_CENTER_CA_S`，
  `CERTIFICATE_KINDS` 闭集只剩 `center-ca-g`（中心 CA-G 根）。中心 TLS 信任锚是接入时建立的
  现场事实（改它应走重新接入），不由中心在已建立的通道上二次分发。

### 兼容性

- **破坏性**（0.x 次版本）：引用 `CERTIFICATE_KIND_CENTER_CA_S` 或依赖 `CERTIFICATE_KINDS` 含两项
  的消费方需同步移除；`push-certificate` 传 `center-ca-s` 会被判为非法证书类型。

## [0.28.2] - 2026-12-27

### 新增

- 计划动作常量 `ACTION_PUSH_CERTIFICATE = "push-certificate"` 与证书类型常量
  `CERTIFICATE_KIND_CENTER_CA_G = "center-ca-g"` / `CERTIFICATE_KIND_CENTER_CA_S = "center-ca-s"`
  （闭集 `CERTIFICATE_KINDS`）：中心把公开证书下发给网关宿主侧身份目录。
- `GatewayUpgradePlan.certificate_pem`（可选，缺省省略）：`push-certificate` 的证书载荷，
  配合 `to_version`（证书指纹）供 gwlinkd 落盘前核对。

## [0.28.1] - 2026-12-26

### 新增

- 计划动作常量 `ACTION_PUSH_WEAK_PASSWORD_DICTIONARY = "push-weak-password-dictionary"`：
  中心把独立字典库 `wist-weak-passwords` 的制品下发给网关。

## [0.28.0] - 2026-12-20

### 变更

- `AgentCollectionEntry` 删除旧兼容字段 `collection_status` / `collection_detail` 与 `legacy_collection_status` 模块；
  实测侧以 `collection_prerequisites` / `collection_result` / `collection_reasons` / `collection_targets` 为准（D10）。

### 兼容性

- **破坏性**（0.x 次版本）：旧报文里的 `collection_status` / `collection_detail` 反序列化时忽略；
  构造 `AgentCollectionEntry` 的消费方需同步去掉这两个字段。

## [0.27.0] - 2026-12-19

### 新增

- **采集数据清单逐目标结果**：`AgentCollectionEntry.collection_targets` 与
  `AgentCollectionTarget`（`target_ref` / `resource_ref` / `status` / `last_error`）；
  旧报文不带该字段时解码为 `null`。
- **采集状态闭集与校验**：`entry_status` / `legacy_collection_status` /
  `collection_prerequisites` / `collection_result` / `target_status` 常量，
  以及 `AgentCollectionEntry::validate()` / `AgentCollectionTarget::validate()`，
  调用方可在上报或入库前拒绝未知状态值。

### 兼容

- 加性改动；旧数据清单不报 `collection_targets` 时仍可正常解码。
- 直接构造 `AgentCollectionEntry` 的消费方需补齐 `collection_targets` 字段。

## [0.26.0] - 2026-12-16

### 新增

- 新增调查运行态与配额契约：`AgentInvestigationRuntime`（在飞调查、等待队列容量/排队数、配额快照）
  与 `AgentInvestigationQuota`（每小时上限、剩余次数、最早重置时间）。
- `AgentRuntimeStatus` 增加可选字段 `investigation_runtime`：中心与开放面可以事前看到每台 Agent
  当前在飞哪条调查、队列还剩多少容量、配额还剩几次；旧生产者不报时保持为空。

### 兼容

- 纯加式改动；消费方使用 `wist-control = "0.26"` 即可自动取到新版。

## [0.25.1] - 2026-12-06

### 新增

- 新增计划动作常量 `ACTION_PUSH_APPROVER_PACKAGE = "push-approver-package"`：
  中心把 `wist-approve` 的三平台包交给网关的「审批终端安装包」管理，
  由审批人从网关下载；与 `push-agent-package` 同构。

### 兼容

- 纯加式改动；消费方使用 `wist-control = "0.25"` 即可自动取到新版。

## [0.25.0] - 2026-12-02

### 变更（网关实例生命周期状态）

- `GatewayInstanceLifecycleState` **移除 `Failed`**：该值自始至终没有任何写入方，留在契约里
  只会让消费方为一个永不出现的状态写分支（见 `wist-center` 的
  `docs/design/gateway-instance-states.md` G1）。
- `Running` **改名 `Linked`**：它的真实语义是「已接入并在上报」（首次状态上报时置位、永不
  回退），旧名容易被读成「正在运行」。线上名随之变为 `Linked`。

### 兼容

- 中心读取旧库值 `Running` 时按 `Linked` 处理，下一次状态上报即改写；旧值 `Failed` 归一到
  `Provisioned`。
- 消费方若按字符串分支，需要同时接受 `Running`（≤0.24）与 `Linked`（≥0.25）。

## [0.24.0] - 2026-11-15

### 新增（网关绑定的 wparse 实例段）

- `AdminBindGatewayCustomer` / `GatewayCustomerBinding` 增加 `wp_ins_id`：
  wparse 事件号 `wp_event_id` 的 10 bit 实例段（`100..=1123`）。
- 新增 `AdminReleaseGatewayWpInsId`：显式释放已归档网关的实例号；
  `GatewayCustomerBinding` 增加 `wp_ins_id_released_at` / `wp_ins_id_released_by`
  （两个字段都为空 = 仍占用）。
- `GatewayInitialConfig` / `DesiredBusinessIdentity` 增加可选 `wp_ins_id`：
  首次接入与状态回执补偿都会带出，旧网关忽略。
- 新增 `WP_INS_ID_MIN` / `WP_INS_ID_MAX` / `WP_INS_ID_DEFAULT` 与
  `is_valid_wp_ins_id()`，中心与网关共用同一取值口径。

### 为什么

- `wp_event_id` 的布局是 `秒 | 实例 | 每秒计数器`，实例段由 `WP_INS_ID` 决定。
  多站点把数据汇到同一个中心时，实例号相同会在同一秒发生产重复 ID；中心是唯一知道
  「有哪些站点」的地方，绑定客户时一并分配车道最不容易漏。

### 兼容性

- `AdminBindGatewayCustomer.wp_ins_id` **必填**：直接构造该消息的下游需要补字段；
  HTTP 面由 `wist-center` 的请求体校验兜底。
- `GatewayCustomerBinding.wp_ins_id` 带 `serde(default)`（`100`），旧数据可反序列化。
- `GatewayCustomerBinding.wp_ins_id_released_at` / `wp_ins_id_released_by` 为 `Option`，
  旧数据反序列化为 `None`（视为仍占用）。
- `GatewayInitialConfig` / `DesiredBusinessIdentity` 的 `wp_ins_id` 为 `Option`：
  旧消费方忽略；旧生产方不填时网关不动现场已有的实例号。

## [0.23.0] - 2026-11-12

### 新增（调查授权 / 能力上报）

- `AgentDataManifest` 增加两个**加性**字段，随 Agent 状态心跳由网关上报：
  - `investigation_granted: Option<Vec<String>>` —— 这台机器**实际开**的调查面
    （网关上界 ∩ 本机 grant）；`None` = 旧网关未上报，`Some([])` = 确实一个面都没开。
  - `investigation_capabilities: Option<Vec<String>>` —— agentd 自报的能力面
    （`InvestigationCapabilities.surfaces`）；`None` = agent 还没上报，不等于「一个都不会」。

### 为什么

- 中心开放面要回答「这台主机开了哪些调查授权」，必须把「没上报」和「全关」分开；
  用空的 `Vec` 表达前者会让第三方误判成「平台不支持」。

### 兼容性

- 两个字段都是 `Option` + `#[serde(default)]`：旧消费方忽略，旧生产方不报时中心
  返回 `grant_reported=false`。用结构体字面量构造 `AgentDataManifest` 的下游
  （`wist-gateway` 与测试）需要补字段。

## [0.22.0] - 2026-11-10

### 新增（采集状态多字段）

- `AgentCollectionEntry` 新增 `collection_prerequisites` / `collection_result` /
  `collection_reasons`（`Vec<AgentCollectionReason>`），与 `wist-contracts 0.11.0`
  的 `AgentLocalCollection` 一一对应；网关透传、管理面展示同一套语义。
- 新增 `AgentCollectionReason { kind, subject, detail }`。
- `collection_status` / `collection_detail` 标记为**兼容字段**：网关仍填旧值，
  消费方以 `collection_result` 为准。

### 为什么

- 单一 `status` 分不清「不满足前置条件」与「采失败」，页面只能把缺 `smartctl`
  这种待就绪情况显示成红色失败。

### 兼容性

- 新字段均可选，旧消费方忽略；用结构体字面量构造 `AgentCollectionEntry` 的下游
  （`wist-gateway`、`wist-center`）需要补字段，升级本版本即可。

## [0.21.0] - 2026-11-09

### 新增

- **`AgentRuntimeStatus` 增加 `investigations`（调查任务状态）**：网关可以随 Agent 状态
  一起上报「最近几条调查命令跑到哪了」——`command_id` / `topic` / 请求、接单、回执时刻 /
  `outcome` / 一行 `detail`，最多 3 条、7 天内，新 → 旧。正文不在这里（在证据库，
  按 `command_id` 取）。

### 为什么与 `data_manifest.investigations` 分开

- `AgentInvestigationEntry` 答「这台机器有什么报告」（网关读本机报告目录的兜底视图）；
  本字段答「这条命令跑到哪了」——在飞的任务还没有报告，但状态已经有了。
  两者的生命周期、保留期与数据源都不同，合在一起会互相污染。

### 兼容性

- `investigations` 缺省为空表：旧网关 / 旧 gwlinkd 不报即为空，旧中心忽略未知字段。
- **用结构体字面量构造 `AgentRuntimeStatus` 的下游需要补字段**（升级本版本即可）：
  `wist-gateway`、`wist-center`、`wist-gwlinkd`。

## [0.20.0] - 2026-11-09

### 新增

- **`AgentRuntimeStatus` 增加 `data_manifest`（Agent 数据清单）**：网关可以随 Agent 状态
  一起上报「采集授权 + 调查数据」。采集段是网关自己的授权台账（面 / 版本 / 来源），
  实测段是 agentd 既有状态心跳里的采集结论，调查段是网关报告目录里的报告摘要
  （最多 20 条，不含正文）。

### 兼容性

- `data_manifest` 可空：旧网关 / 旧 gwlinkd 不报时为 `null`；旧中心忽略未知字段，不拒收。
- **用结构体字面量构造 `AgentRuntimeStatus` 的下游需要补字段**（升级本版本即可）：
  `wist-gateway`、`wist-center`、`wist-gwlinkd`。

## [0.19.0] - 2026-10-31

### 新增

- **`AgentRuntimeStatus` 扩机器身份三字段**：`node_id` / `hostname` / `ip_addresses`（均可选）。
  中心「网关详情 → Agent 状态」要能回答“这是哪台机器”。数据源是网关注册表的机器画像，
  **不需要 agentd 配合**；旧生产者不报时为 `null`。

### 兼容性

- 三个字段全部可选（`Option`）：旧网关 / 旧 gwlinkd 上报、旧中心落库都不受影响。
- **用结构体字面量构造 `AgentRuntimeStatus` 的下游需要补字段**（升级本版本即可）：
  `wist-gateway`（读投影）、`wist-center`（落库读出）。

## [0.18.0] - 2026-10-25

### 新增

- **网关业务身份（租户）绑定契约**：网关可以被绑定到一个客户/租户，并把该身份带到数据面。
  - `GatewayInitialConfig` / `ReportGatewayStatus` 增 `tenant_id` / `binding_revision`（可选），
    首次接入即可带上身份，后续心跳持续回显。
  - `GatewayStatusAccepted` 增 `desired_business_identity`（新增 `DesiredBusinessIdentity` 类型）：
    中心在回执里告诉网关**应该**是什么身份 —— 命令丢失、网关离线或重启后都能自行补齐。
  - `GatewayCustomerBinding` 增 `revision` / `applied_revision` / `applied_at` / `last_error`，
    能区分「已下发」与「已生效」，并记录失败原因。
- **换绑审计**：新增 `AdminGetGatewayBindingHistory` 与 `GatewayBindingAuditEvent`，
  记录谁在什么时候把网关绑到哪个客户（换绑保留旧值）。

### 兼容性

- 新增字段均可选（`serde(default)`），旧网关/旧中心互不影响。
- **`GatewayStatusAccepted` 多了一个公开字段**：用结构体字面量构造它的下游需要补字段（升级本版本即可）。

## [0.17.0] - 2026-10-21

### 新增

- **`GatewayRuntimeStatus` / `ReportGatewayStatus` 增 `gwlinkd_version`**：网关**宿主侧常驻**
  `wist-gwlinkd` 自身的版本。与同结构里的 `version` 分开：那个是网关（容器）的版本。
  可选字段，老 gwlinkd 不带（`serde(default)` 兜底），中心落库后管理面能把「网关版本 / gwlinkd 版本 /
  gops / gx」放在一起看 —— 以前只有 gops / gx，gwlinkd 自己的版本在中心侧不可见。

### 兼容性

- 追加字段：旧中心反序列化新上报时忽略未知键；新中心读旧上报时为 `None`。

## [0.16.2] - 2026-10-20

### 新增

- **`ReportGatewayUpgradeResult.task_id`**：本次任务 ID（网关 `tasks/<kind>-<task_id>-<ts>/`
  里的那个）。同一份计划重试会换 task_id，用它才能把日志与**那一次**执行对上；
  光有 `log_dir` 得从路径里反解，重试后容易看串。

## [0.16.1] - 2026-10-20

### 新增

- **`ReportGatewayUpgradeResult` 带任务执行记录**（两个可选字段，老网关不带也能解）：
  - `log_dir`：网关本机的任务日志目录（`tasks/<kind>-<id>-<ts>`）；
  - `log_excerpt`：有界摘要（事件尾 + 输出尾，写入时已脱敏；失败回执才带）。

  中心落库后，管理面可在计划条目上直接展开看现场，不必 SSH 到网关捞文件。
  老网关只把 `日志: <dir>` 拼在 `detail` 里，中心继续按那个兜底解析目录。

## [0.16.0] - 2026-10-18

### 新增

- **`GatewayRuntimeStatus` / `ReportGatewayStatus` 增 `gops_version` / `gx_version`**：
  网关宿主侧依赖工具（装在 `$HOME/bin`，由 `wist-gwlinkd` 探测）的版本。均可选，
  老网关 / 老 gwlinkd 不带这两个键（`serde(default)` 兜底）；中心落库并出 Prometheus
  `gateway_gops_info` / `gateway_gx_info`。

### 兼容性

- 追加字段：旧中心反序列化新上报时忽略未知键；新中心读旧上报时为 `None`。

## [0.15.0] - 2026-10-18

### 新增

- **`ACTION_PUSH_KNOWLEDGE_PACKAGE`（`push-knowledge-package`）**：中心把 `wist-knowledge` 包
  交给网关知识库管理的新计划动作（与 `push-agent-package` 同一份常量，避免中心 / gwlinkd 字面量漂移）。
- **`GatewayUpgradePlan` 增 `activate`**：知识库包录入后是否立即激活（缺省 `None` = 不激活；
  与模型 `Control.Gateway.Supervision.GatewayUpgradePlan.activate: Bool?` 对齐）。

### 兼容性

- 两个变更均为**追加**：老中心不填 `activate` / 老 gwlinkd 忽略未知字段，行为不变。

## [0.14.0] - 2026-10-09

### 变更（不兼容）

- **对齐 `wist-shared` 0.2**：依赖由 `0.1` 升到 `0.2`（0.2 仅新增 `protocol` 模块，其余 API 未变）。
  本 crate 在公开 API 里 `pub use wist_shared::{Bool, DateTime, Float, Int, Secret}`，**消费方需同样
  升到 `wist-shared` 0.2**，否则依赖图里两版 `wist_shared`、跨边界类型对不上。

## [0.13.0] - 2026-10-09

### 新增

- **`GatewayUpgradePlan` 增 `artifacts`（多平台制品清单）**：`Control.Gateway.Supervision` 加
  `artifacts: List<GatewayUpgradeArtifact>`（新结构 `GatewayUpgradeArtifact { platform, artifact_url,
  artifact_sha256 }`；空清单序列化时省略）。「agent 包下发」（发布 ②）要网关替 **Agent 机队**托管各平台的
  `wist-agentd` 包（机队平台可能 ≠ 网关自己主机的平台），单值 `artifact_url` 无法描述；① 升级仍用单值
  （网关本机就一个平台）。见设计 `edge/agent-package-push-to-gateways.md`。

## [0.12.0] - 2026-10-09

### 新增

- **升级目标可带计划动作与制品摘要**：`GatewayUpgradePlan` 增可选字段 **`action`**（`upgrade` /
  `push-agent-package`，缺省 = 老中心按 `upgrade` 处理）与 **`artifact_sha256`**（`artifact_url` 的期望
  摘要；**仅**「agent 包下发」带它，① 升级路径为空）。gwlinkd 据此分派执行器：升级走 gops，包下发环回写
  网关包管理。见设计 `edge/agent-package-push-to-gateways.md`（发布 ②）。
- **计划动作常量** `ACTION_UPGRADE` / `ACTION_PUSH_AGENT_PACKAGE`（`Control.Rollout`）：中心与
  `wist-gwlinkd` **共用一份**动作字面量，避免两处漂移。

## [0.11.0] - 2026-10-08

### 变更（不兼容）

- **`AgentBootstrapBundle` 改为按平台托管安装包**：以单值 `install_script_url` / `agent_package_url` /
  `agent_package_sha256` 无法描述多平台 `wist-agentd`（macOS-ARM + Linux x86_64/ARM64 三平台），
  一个网关只能给出一个平台的包。现改为 `platforms: List<AgentPlatformPackage>`，每个平台一份
  （`platform` = target-triple + `install_script_url` / `agent_package_url` / `agent_package_sha256`）。
  新增结构 `Control.Agent.Enrollment.AgentPlatformPackage`。

## [0.10.0] - 2026-10-07

### 新增

- **灰度发布计划的管理入参收进共享模块** `Control.RolloutApp.AdminInterface`：`CreateRolloutPlan` /
  `ListRolloutPlans` / `ApproveRolloutPlan` / `AdvanceRolloutPlan` / `ViewRolloutPlan` —— **中心与网关
  共用同一份**（各 app 的入口用 `input` 绑过去，入参形状只定义一次）。计划本体是 `Control.Rollout`
  （`RolloutPlan` / `RolloutPhase` / `RolloutPlanEntry` / `RolloutPlanView`）。

### 变更（不兼容）

- 删除无模型对应的死骨架 `Control.InsightCenter.PlatformRelease.ApproveUpgradePlan` /
  `AdvanceUpgradePlan`（批准/推进已由 `Control.ApproveRolloutPlan` / `Control.AdvanceRolloutPlan` 取代）。

## [0.9.0] - 2026-10-06

### 变更

- **网关「对外域名」进入接入报文**（`Control.Gateway.Supervision`）：`RegisterGateway` /
  `ReportGatewayStatus` / `GatewayRuntimeStatus` 各增可选字段 **`public_base_url`**
  （管理面「对外地址」优先，未设回落本机 `[server] public_base_url`）。
  注册与周期状态上报都带上它，中心据此知道「这个网关对外是哪个域名」。
- **升级目标可带中心派生的制品地址**：`GatewayUpgradePlan` 增可选字段 **`artifact_url`** —— 由中心反查
  已发布的 release 记录派生（`/api/v1/releases/artifact/...`）。执行器用它取件（`gops --to <url>`），
  不让运维手输远端 / 本机路径。见设计 `edge/gateway-upgrade-and-releases.md`。

### 说明

- 三个字段均可选、`#[serde(default)]`：**线上 JSON 向后兼容**（老 `wist-gwlinkd` / 老网关不带该键，
  中心侧兑底为 `None`）；但 **构造点需补字段**（Rust 结构体字面量），故本版为 **minor**。

## [0.8.0] - 2026-10-06

与 `wist-design/jumo` 模型对齐：网关面「注册 / 凭据」报文体**从 `wist-contracts::gateway_control` 手写副本
收回本 crate 按模型生成**（消除第二份定义；`center` / `gwlinkd` 改用同一类型）。**新增**，无破坏。

### 新增（`Control.Gateway.Security`）

- `GatewayCredentialBundle`、`GatewayClientCertificate`、`GatewayClientCertificateStatus`、
  `GatewayCredentialVerificationResult`。

### 新增（`Control.Gateway.Supervision`）

- `RegisterGateway`、`RenewGatewayCredential`、`VerifyGatewayCredential`、`GatewayEnrollmentResult`。

### 说明

- `GatewayEnrollmentResult` 带回 `credential_bundle: GatewayCredentialBundle`（注册即签发长期凭据）；
  `RenewGatewayCredential` 含 `requested_at`。二者原属「模型落后于代码」的漂移，已在模型侧补齐后生成。
- 时间戳字段为 `crate::DateTime`（线上仍是 RFC3339 串）；生成类型**默认容忍未知字段**
  （原手写副本为 `deny_unknown_fields`）。
- 同时保留了 `Control.GatewayApp.FacingInterface` 的 `ReportAgentStatus` / `AgentStatusAcceptedReturned`（0.7.0）。

## [0.7.0] - 2026-10-06

与 `wist-design/jumo` 模型对齐：网关面的 **agent 状态上报报文体收口进模型**（原为 `wist-center`
本地定义，现由本仓生成），并清理死骨架。

### 新增

- `ReportAgentStatus`（command）：`POST /api/v1/gateway/agents/status` 的报文体
  （`gateway_id` + `agents: List<AgentRuntimeStatus>`）。
- `AgentStatusAcceptedReturned`（response）：该入口的 200 回执（`gateway_id` + `agents_accepted`）。
  接收端 `wist-center` 改用它，**不再本地定义** `AgentStatusReportRequest` / `AgentStatusEntry`，
  消除发送/接收两侧的 drift。

### 移除

- **破坏性**：删除 `SubmitEnrollmentRequest` 生成骨架 —— 无模型对应、无调用方
  （agent 侧报名报文已由 `wist-api::enrollment` 承载）。

### 说明

- `WarpGatewayInstance` / `GatewayUpgradeResultAccepted` / `PublishWarpGateway` / `WarpGatewayRelease`
  去除 `#[jumo]` 注解（分别为无模型对应、或注解 `kind` 与模型不符）；仅注解层，不影响 wire。

## [0.6.1] - 2026-10-05

与 `wist-design/jumo` 模型对齐：网关状态上报/视图**富化**（机队 / 存储 / 数据面 / 主机资源）。**新增可选字段**，向前兼容
（老网关不带这些键，中心侧 `serde(default)` 兜底）。

### 新增

- `ReportGatewayStatus`：`uptime_seconds`、`agent_count` / `online_agents` / `offline_agents` / `last_seen_lag_seconds`、
  `store_bytes`、`ingest_accepted_total` / `ingest_rejected_total` / `last_ingest_at`、`memory_total_bytes`、
  `load_1m` / `load_5m` / `load_15m`、`disk_usage_percent` / `disk_total_bytes` / `disk_available_bytes`。
- `GatewayRuntimeStatus`：同上一组（供中心视图展示）。

### 说明

- `status` 取值约定为 `online` / `offline`（中心按 `== "online"` 计数与展示；勿再发 `running`）。

## [0.6.0] - 2026-10-04

与 `wist-design/jumo` 模型对齐：补充网关面「升级取指令 + 回执」契约（CR-002 C2）。**新增**，无破坏。

### 新增

- `GetGatewayUpgradePlan`（query）与 `GatewayUpgradePlan`：该网关应升到的目标（来自覆盖它的已批准升级计划）；
  无计划时 `has_plan = false`。
- `ReportGatewayUpgradeResult`（command，字段对齐 `upgrade.json`）与 `GatewayUpgradeResultAccepted`：升级结果回执。

## [0.5.0] - 2026-10-04

与 `wist-design/jumo` 模型对齐：网关「链接上级」入口由 `initial-config` 更名为 `link-upstream`。
**破坏性**变更（请求类型改名、旧路由移除）。

### 变更

- 请求类型 `GetGatewayInitialConfig` → `LinkUpstream`（字段不变：`gateway_id`、`requested_at`）。
- 网关面路由 `GET /api/v1/gateway/initial-config` → `GET /api/v1/gateway/link-upstream`（旧路径**移除**，
  不留别名；消费方请同步升级）。

## [0.4.0] - 2026-10-04

与 `wist-design/jumo` 模型对齐（身份统一）：网关面 / 初始配置的查询键统一为 `gateway_id`，
`instance_id` 只保留给置备域，不再承载 gateway_id。**破坏性**变更。

### 变更

- `QueryGatewayInitializationStatus`：`instance_id: Option<String>` → `gateway_id: String`。
- `GetGatewayInitialConfig`：`instance_id: String` → `gateway_id: String`。

对应 HTTP 查询参数由 `?instance_id=` 改为 `?gateway_id=`（`wist-center` 已同步，升级本组件后请同步升级依赖方）。

## [0.3.0] - 2026-09-29

### 移除

- **破坏性**：移除 `AdminPauseAgent`、`AdminUpgradeAgent` 两个管理员命令及其回执类型 `DispatchReceipt`。
  agent 的暂停 / 升级改由 `DispatchAgentFleetCommand`（按 `command_kind` 区分动作）统一承载，调用方请改用
  该入口及其回执 `AgentFleetDispatchReceipt`。

## [0.2.0]

与 `warp-insight/jumo/model` 对齐（`jumo-code diff` 差异分类归零）。改名与删除均为**破坏性**变更。

### 变更

- `GateWay`（生成期错拼）统一为 `Gateway`：`GateWayIdentity`、`GateWayIdentityStatus`、`GateWayControlConfig`、
  `GateWayHealth`、`GateWayOverviewView`、`ViewGateWayManagementState`、`WarpGateWayInstance`、
  `WarpGateWayRelease`、`PublishWarpGateWay` 只改拼写；`GateWayManagementStateView` → `GatewayManagementState`。
- 去掉 `Agent` 前缀：`AgentHostProfile` → `HostProfile`，`AgentCredentialBundle` → `CredentialBundle`。
- **HTTP 响应体少一层包装**，直接返回 `binding.mju` 中 `status` 指定的领域类型：

  | 入口 | 原外壳类型 | 现响应类型 |
  |---|---|---|
  | `AdminBindGatewayCustomer` | `AdminGatewayCustomerBindingReturned` | `GatewayCustomerBinding` |
  | `RegisterGateway` | `GatewayEnrollmentResultReturned` | `GatewayEnrollmentResult` |
  | `ReportGatewayStatus` | `GatewayStatusAcceptedReturned` | `GatewayStatusAccepted` |
  | `AdminGetGatewayInitialConfig` | `GatewayInitialConfigReturned` | `GatewayInitialConfig` |
  | `AdminGetAgentInstallCode` | `AdminAgentInstallCodeReturned` | `AgentInstallCode` |
  | `AdminShowAgentRuntimeStatus` | `AdminAgentRuntimeStatusReturned` | `AgentRuntimeStatus` |
  | `AdminPauseAgent` / `AdminUpgradeAgent` | `AdminPauseAgentDispatchReturned` / `AdminUpgradeAgentDispatchReturned` | `DispatchReceipt` |

- 纯注解层面的修正（不影响 API）：`AgentFleetDispatchReceipt` 归属 `Control.Agent.Command`、
  `ViewGatewayList` 归属 `Control.InsightCenterApp.WistCenter`、读投影 `GatewayOverviewView` 不再挂 `jumo` 注解。

### 移除

- 3 个无调用方的响应类型：`AdminGatewayInstanceReturned`、`AdminGlobalPolicyDispatchReturned`、
  `AgentEnrollmentResultReturned`。
- `DispatchGlobalPolicy`：与已有的 `AdminDispatchGlobalPolicy` 完全重复，管理员入口统一用后者。

## [0.1.2] - 2026-09-14

- 本仓首个发布：`Control` 域模型、CI（build / test / clippy）与全模型 serde 往返测试。
