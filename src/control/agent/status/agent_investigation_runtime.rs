// @jumo generated

#[derive(Debug, Clone, ::serde::Serialize, ::serde::Deserialize, ::jumo_derive::Jumo)]
#[jumo(kind = "struct", domain = "Control", module = "Control.Agent.Status")]
pub struct AgentInvestigationRuntime {
    /// 队列头（已认领则在执行，未认领则等待 agentd 取走）；`None` = 当前没有未终态调查。
    pub in_flight: Option<super::AgentInvestigationTask>,
    /// 等待队列容量（不含在飞那条；网关固定 3）。
    pub queue_depth: i64,
    /// 当前等待条数（不含在飞那条）。
    pub queued: i64,
    /// 配额快照（与网关 202/409/429 响应的 `quota` 同口径）。
    pub quota: super::AgentInvestigationQuota,
}
