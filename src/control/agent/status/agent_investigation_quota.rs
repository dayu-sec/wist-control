// @jumo generated

#[derive(Debug, Clone, ::serde::Serialize, ::serde::Deserialize, ::jumo_derive::Jumo)]
#[jumo(kind = "struct", domain = "Control", module = "Control.Agent.Status")]
pub struct AgentInvestigationQuota {
    /// 每小时上限；`0` = 不限。
    pub limit: i64,
    /// 剩余可受理次数；`limit = 0`（不限）时为 `None`。
    pub remaining: Option<i64>,
    /// 最早一条滑出 1 小时窗口的时刻；窗口内无记录时为 `None`。
    pub reset_at: Option<crate::control::types::DateTime>,
}
