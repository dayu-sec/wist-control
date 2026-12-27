// @jumo generated
use super::RolloutPhase;

#[derive(
    Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize, ::jumo_derive::Jumo,
)]
#[jumo(kind = "struct", domain = "Control", module = "Control.Rollout")]
pub struct RolloutPlan {
    pub plan_id: String,
    pub action: String,
    pub spec: String,
    pub deadline_at: crate::DateTime,
    pub timeout_seconds: i64,
    pub phases: Vec<RolloutPhase>,
    pub batch_size: i64,
    pub current_phase: i64,
    pub status: String,
    pub created_by: String,
    pub created_at: crate::DateTime,
    pub approved_by: Option<String>,
    pub approved_at: Option<crate::DateTime>,
}

// NOTE(hand-added): 计划动作（`RolloutPlan.action` / `GatewayUpgradePlan.action`）的**值**。
// 中心与 `wist-gwlinkd` 共用这一份，避免两处字面量漂移（漂移会把 `push-agent-package`
// 静默当 `upgrade`）。见设计 `wist-design/doc/design/edge/agent-package-push-to-gateways.md`。

/// 升级安装：中心推下去安装（宿主侧 gops / tool-copy）。
pub const ACTION_UPGRADE: &str = "upgrade";
/// Agent 包下发：中心把 `wist-agentd` 包交给网关包管理，**升不升由网关决定**（发布 ②）。
pub const ACTION_PUSH_AGENT_PACKAGE: &str = "push-agent-package";
/// 知识库包下发：中心把 `wist-knowledge` 包交给网关的知识库管理（录入可可选激活）。
///
/// 与 agent 包的差别：知识库是**内容**，不重建网关、不涉及升级；`activate` 决定录入后
/// 是否立刻切生效指针（缺省 false —— 录入 ≠ 生效）。见设计
/// `edge/knowledge-package-push-to-gateways.md`。
pub const ACTION_PUSH_KNOWLEDGE_PACKAGE: &str = "push-knowledge-package";
/// 审批终端包下发：中心把 `wist-approve` 的三个平台包交给网关的「审批终端安装包」管理。
///
/// 与 Agent 包下发同构：网关只托管、不决定安装；审批人从网关取件。见设计
/// `edge/approver-package-push-to-gateways.md`。
pub const ACTION_PUSH_APPROVER_PACKAGE: &str = "push-approver-package";
/// 弱口令字典下发：中心把独立字典库 `wist-weak-passwords` 的制品交给网关，
/// 成为 `weak-passwords` 调查使用的当前生效字典（见 `wist-gateway` 的
/// `POST /api/v1/gateway/weak-password-dictionary`）。
pub const ACTION_PUSH_WEAK_PASSWORD_DICTIONARY: &str = "push-weak-password-dictionary";
/// 证书下发：中心把**公开证书**（CA 根）交给网关宿主侧身份目录（gwlinkd 落盘），
/// 不含私钥 / 不含按节点签发的 intermediate。
/// `spec.targets[].component` 是证书类型（见 `CERTIFICATE_KIND_*`）。
pub const ACTION_PUSH_CERTIFICATE: &str = "push-certificate";
/// 证书类型：中心 CA-G 根（`gateway-client-ca.pem`，共享灯塔验 agent 证书链的信任锚）。
pub const CERTIFICATE_KIND_CENTER_CA_G: &str = "center-ca-g";
/// 「证书下发」可用的证书类型闭集。
///
/// **不含中心服务端 CA（CA-S / `control-center.pem`）**：中心 TLS 的信任锚是接入
/// （link / onboard）时建立的现场事实，不是可由中心在「已由这把 CA 认证的通道」上
/// 二次改写/分发的内容 —— 用旧锚认证的通道去轮换中心自己的根会形成信任自举环。
/// CA-S 随接入流程写入；需要换 CA-S 时走重新接入，而不是 `push-certificate`。
pub const CERTIFICATE_KINDS: [&str; 1] = [CERTIFICATE_KIND_CENTER_CA_G];
