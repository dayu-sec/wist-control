// NOTE(hand-added): 数据清单里的**一条采集授权**（一个采集面 = 一份常驻工作）。

use super::AgentDataSource;

/// `AgentCollectionEntry.status` 闭集。
pub mod entry_status {
    pub const ACTIVE: &str = "active";
    pub const PAUSED: &str = "paused";
    pub const ALL: &[&str] = &[ACTIVE, PAUSED];

    pub fn is_valid(value: &str) -> bool {
        ALL.contains(&value.trim())
    }
}

/// 兼容字段 `AgentCollectionEntry.collection_status` 闭集。
pub mod legacy_collection_status {
    pub const OK: &str = "ok";
    pub const DEGRADED: &str = "degraded";
    pub const FAILED: &str = "failed";
    pub const UNKNOWN: &str = "unknown";
    pub const PAUSED: &str = "paused";
    pub const ALL: &[&str] = &[OK, DEGRADED, FAILED, UNKNOWN, PAUSED];

    pub fn is_valid(value: &str) -> bool {
        ALL.contains(&value.trim())
    }
}

/// `AgentCollectionEntry.collection_prerequisites` 闭集。
pub mod collection_prerequisites {
    pub const READY: &str = "ready";
    pub const BLOCKED: &str = "blocked";
    pub const ALL: &[&str] = &[READY, BLOCKED];

    pub fn is_valid(value: &str) -> bool {
        ALL.contains(&value.trim())
    }
}

/// `AgentCollectionEntry.collection_result` 闭集。
pub mod collection_result {
    pub const SUCCESS: &str = "success";
    pub const PARTIAL: &str = "partial";
    pub const FAILURE: &str = "failure";
    pub const CANCELLED: &str = "cancelled";
    pub const PENDING: &str = "pending";
    pub const ALL: &[&str] = &[SUCCESS, PARTIAL, FAILURE, CANCELLED, PENDING];

    pub fn is_valid(value: &str) -> bool {
        ALL.contains(&value.trim())
    }
}

/// `AgentCollectionTarget.status` 闭集。
pub mod target_status {
    pub const SUCCEEDED: &str = "succeeded";
    pub const FAILED: &str = "failed";
    pub const PENDING: &str = "pending";
    pub const ALL: &[&str] = &[SUCCEEDED, FAILED, PENDING];

    pub fn is_valid(value: &str) -> bool {
        ALL.contains(&value.trim())
    }
}
//
// 期望侧（`status` / `plan_version`）来自网关的 `StandingWork`；
// 实测侧（`collection_*`）来自 agentd 上报的 `AgentLocalWork`。
// 两侧都缺时字段为 `null` —— 「没报过」不等于「正常」。
//
// 实测侧是**多字段模型**：`collection_prerequisites`（前置条件）+ `collection_result`
// （执行结果）+ `collection_reasons`（原因）+ `collection_targets`（逐目标结果）。
// 旧 `collection_status` / `collection_detail` 只在对方是旧 agentd 时使用，
// 新消费方以 `collection_result` 为准。
#[derive(Debug, Clone, ::serde::Serialize, ::serde::Deserialize, ::jumo_derive::Jumo)]
#[jumo(kind = "struct", domain = "Control", module = "Control.Agent.Status")]
pub struct AgentCollectionEntry {
    /// 采集面（`CollectionFamily`）。
    pub family: String,
    pub work_id: String,
    /// 授权状态：`active` / `paused`（撤回与取代的历史版本不进清单）。
    pub status: String,
    /// 网关的期望版本。
    pub plan_version: i64,
    /// agentd 回报过的版本；`null` = 还没回报（网关侧看到的就是漂移）。
    pub acknowledged_version: Option<i64>,
    /// **兼容字段**：旧 agentd 的单一状态（`ok` / `degraded` / `failed` / `unknown` / `paused`）。
    /// `null` = 本机还没报过（或新 agentd 只报了新字段）。
    pub collection_status: Option<String>,
    /// **兼容字段**：旧版人话说明。新模型用 `collection_reasons`。
    pub collection_detail: Option<String>,
    /// 前置条件：`ready` / `blocked`；`null` = 旧 agentd 没报。
    pub collection_prerequisites: Option<String>,
    /// 执行结果：`success` / `partial` / `failure` / `cancelled` / `pending`；`null` = 旧 agentd。
    pub collection_result: Option<String>,
    /// 原因列表（结构化）；`null` = 旧 agentd 没报。
    pub collection_reasons: Option<Vec<AgentCollectionReason>>,
    /// 逐目标结果（指标类采集才有）；`null` = 旧 agentd / 本机未报。
    #[serde(default)]
    pub collection_targets: Option<Vec<AgentCollectionTarget>>,
    /// 这份授权实际覆盖的来源（文件路径 / exporter / 指标间隔 …）。
    pub inputs: Vec<AgentDataSource>,
}

impl AgentCollectionEntry {
    /// 校验本条的已知闭集字段（`None` / 空串按旧数据兼容不校验）。
    pub fn validate(&self) -> Result<(), String> {
        if !entry_status::is_valid(&self.status) {
            return Err(format!(
                "AgentCollectionEntry.status {:?} 不在闭集 {:?}",
                self.status,
                entry_status::ALL
            ));
        }
        if let Some(value) = self.collection_status.as_deref()
            && !value.trim().is_empty()
            && !legacy_collection_status::is_valid(value)
        {
            return Err(format!(
                "AgentCollectionEntry.collection_status {:?} 不在闭集 {:?}",
                value,
                legacy_collection_status::ALL
            ));
        }
        if let Some(value) = self.collection_prerequisites.as_deref()
            && !value.trim().is_empty()
            && !collection_prerequisites::is_valid(value)
        {
            return Err(format!(
                "AgentCollectionEntry.collection_prerequisites {:?} 不在闭集 {:?}",
                value,
                collection_prerequisites::ALL
            ));
        }
        if let Some(value) = self.collection_result.as_deref()
            && !value.trim().is_empty()
            && !collection_result::is_valid(value)
        {
            return Err(format!(
                "AgentCollectionEntry.collection_result {:?} 不在闭集 {:?}",
                value,
                collection_result::ALL
            ));
        }
        for target in self.collection_targets.iter().flatten() {
            target.validate()?;
        }
        for reason in self.collection_reasons.iter().flatten() {
            if reason.kind.trim().is_empty() {
                return Err("AgentCollectionReason.kind 不能为空".to_string());
            }
        }
        Ok(())
    }
}

/// 一个采集目标的结果（与 `wist-contracts::local_work::AgentLocalCollectionTarget` 同形）。
#[derive(
    Debug,
    Clone,
    Default,
    PartialEq,
    Eq,
    ::serde::Serialize,
    ::serde::Deserialize,
    ::jumo_derive::Jumo,
)]
#[jumo(kind = "struct", domain = "Control", module = "Control.Agent.Status")]
pub struct AgentCollectionTarget {
    /// 采集器眼里的目标身份：`postgres:127.0.0.1:55432` / `postgres:container-<id>`。
    pub target_ref: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub resource_ref: String,
    /// `succeeded` | `failed` | `pending`（采集器原样给的）。
    pub status: String,
    /// 失败原因；只有失败时通常才有。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

impl AgentCollectionTarget {
    /// 校验目标结果字段。
    pub fn validate(&self) -> Result<(), String> {
        if self.target_ref.trim().is_empty() {
            return Err("AgentCollectionTarget.target_ref 不能为空".to_string());
        }
        if !target_status::is_valid(&self.status) {
            return Err(format!(
                "AgentCollectionTarget.status {:?} 不在闭集 {:?}",
                self.status,
                target_status::ALL
            ));
        }
        Ok(())
    }
}

/// 一条采集原因（与 `wist-contracts` 的同名结构同形，避免 control 依赖 reporting 契约）。
#[derive(Debug, Clone, ::serde::Serialize, ::serde::Deserialize, ::jumo_derive::Jumo)]
#[jumo(kind = "struct", domain = "Control", module = "Control.Agent.Status")]
pub struct AgentCollectionReason {
    pub kind: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub detail: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(targets: Option<Vec<AgentCollectionTarget>>) -> AgentCollectionEntry {
        AgentCollectionEntry {
            family: "DatabaseMetrics".to_string(),
            work_id: "work-1".to_string(),
            status: "active".to_string(),
            plan_version: 2,
            acknowledged_version: Some(2),
            collection_status: Some("ok".to_string()),
            collection_detail: None,
            collection_prerequisites: Some("ready".to_string()),
            collection_result: Some("success".to_string()),
            collection_reasons: None,
            collection_targets: targets,
            inputs: vec![AgentDataSource {
                kind: "MysqlInstance".to_string(),
                target: "auto".to_string(),
            }],
        }
    }

    #[test]
    fn collection_targets_round_trip_and_use_snake_case_wire_names() {
        let value = entry(Some(vec![AgentCollectionTarget {
            target_ref: "mysql:127.0.0.1:3306".to_string(),
            resource_ref: "mysql-3306".to_string(),
            status: "failed".to_string(),
            last_error: Some("connection refused".to_string()),
        }]));
        let json = serde_json::to_string(&value).expect("serialize");
        assert!(json.contains("\"collection_targets\""), "{json}");
        assert!(
            json.contains("\"target_ref\":\"mysql:127.0.0.1:3306\""),
            "{json}"
        );
        assert!(
            json.contains("\"last_error\":\"connection refused\""),
            "{json}"
        );
        let decoded: AgentCollectionEntry = serde_json::from_str(&json).expect("decode");
        assert_eq!(decoded.collection_targets, value.collection_targets);
        let targets = decoded.collection_targets.expect("targets");
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].resource_ref, "mysql-3306");
    }

    #[test]
    fn legacy_entries_without_collection_targets_decode_as_none() {
        let legacy = r#"{"family":"HostMetrics","work_id":"w","status":"active","plan_version":1,"acknowledged_version":null,"collection_status":"ok","collection_detail":null,"collection_prerequisites":null,"collection_result":null,"collection_reasons":null,"inputs":[]}"#;
        let decoded: AgentCollectionEntry = serde_json::from_str(legacy).expect("decode legacy");
        assert!(decoded.collection_targets.is_none());
        assert!(decoded.collection_reasons.is_none());
    }

    #[test]
    fn collection_entry_validate_checks_closed_set_fields() {
        let valid = entry(Some(vec![AgentCollectionTarget {
            target_ref: "mysql:127.0.0.1:3306".to_string(),
            resource_ref: "mysql-3306".to_string(),
            status: target_status::SUCCEEDED.to_string(),
            last_error: None,
        }]));
        assert!(valid.validate().is_ok());

        let mut bad = valid.clone();
        bad.status = "revoked".to_string();
        assert!(bad.validate().is_err());
        let mut bad = valid.clone();
        bad.collection_status = Some("bogus".to_string());
        assert!(bad.validate().is_err());
        let mut bad = valid.clone();
        bad.collection_result = Some("bogus".to_string());
        assert!(bad.validate().is_err());
        let mut bad = valid.clone();
        bad.collection_prerequisites = Some("bogus".to_string());
        assert!(bad.validate().is_err());
        let mut bad = valid.clone();
        bad.collection_targets.as_mut().expect("targets")[0].status = "bogus".to_string();
        assert!(bad.validate().is_err());
        let mut bad = valid;
        bad.collection_targets.as_mut().expect("targets")[0]
            .target_ref
            .clear();
        assert!(bad.validate().is_err());

        // 旧数据兼容：兼容字段为 None / 空串时允许。
        let legacy = entry(None);
        assert!(legacy.validate().is_ok());
    }

    #[test]
    fn target_defaults_match_the_reporting_contract() {
        let target: AgentCollectionTarget = serde_json::from_str(
            r#"{"target_ref":"postgres:127.0.0.1:5432","status":"succeeded"}"#,
        )
        .expect("decode minimal target");
        assert!(target.resource_ref.is_empty());
        assert!(target.last_error.is_none());
        let json = serde_json::to_string(&target).expect("serialize minimal");
        assert!(!json.contains("resource_ref"), "{json}");
        assert!(!json.contains("last_error"), "{json}");
    }
}
