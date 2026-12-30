// @jumo generated
#[derive(
    Debug, Clone, PartialEq, ::serde::Serialize, ::serde::Deserialize, ::jumo_derive::Jumo,
)]
#[jumo(
    kind = "struct",
    domain = "Control",
    module = "Control.Gateway.Supervision"
)]
pub struct GatewayRuntimeStatus {
    pub gateway_id: String,
    pub instance_id: String,
    // NOTE(hand-added): 网关对外基址（对外域名）。来自状态上报；中心据此知道该网关对外域名。
    #[serde(default)]
    pub public_base_url: Option<String>,
    pub version: String,
    // NOTE(hand-added): 网关宿主侧依赖工具版本（gops / gx），由状态上报带来。
    #[serde(default)]
    pub gops_version: Option<String>,
    #[serde(default)]
    pub gx_version: Option<String>,
    // NOTE(hand-added): gwlinkd（宿主侧常驻）**自身**版本 —— 上面那个 `version` 是网关（容器）的。
    #[serde(default)]
    pub gwlinkd_version: Option<String>,
    // NOTE(hand-added): 网关部署模式（`platform` / `self`）；由状态上报带来，老网关不带 → None。
    #[serde(default)]
    pub deployment_mode: Option<String>,
    pub status: String,
    pub health: String,
    pub memory_bytes: Option<i64>,
    pub cpu_percent: Option<f64>,
    pub last_seen_at: crate::DateTime,
    // NOTE(hand-added): 网关状态富化（机队聚合 + 进程运行时长）；见设计 edge/gateway-status-report.md。
    #[serde(default)]
    pub uptime_seconds: Option<i64>,
    #[serde(default)]
    pub agent_count: Option<i64>,
    #[serde(default)]
    pub online_agents: Option<i64>,
    #[serde(default)]
    pub offline_agents: Option<i64>,
    #[serde(default)]
    pub last_seen_lag_seconds: Option<i64>,
    #[serde(default)]
    pub store_bytes: Option<i64>,
    #[serde(default)]
    pub ingest_accepted_total: Option<i64>,
    #[serde(default)]
    pub ingest_rejected_total: Option<i64>,
    #[serde(default)]
    pub last_ingest_at: Option<crate::DateTime>,
    #[serde(default)]
    pub memory_total_bytes: Option<i64>,
    #[serde(default)]
    pub load_1m: Option<f64>,
    #[serde(default)]
    pub load_5m: Option<f64>,
    #[serde(default)]
    pub load_15m: Option<f64>,
    #[serde(default)]
    pub disk_usage_percent: Option<f64>,
    #[serde(default)]
    pub disk_total_bytes: Option<i64>,
    #[serde(default)]
    pub disk_available_bytes: Option<i64>,
}
