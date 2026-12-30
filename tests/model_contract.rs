//! 模型契约与边界测试（面向已发布的 `wist-control` 公共 API）。
//!
//! 与 `serde_roundtrip.rs` 的分工：那里只对少量代表类型做冒烟往返；这里
//! **补齐其余全部公开类型的 serde 往返**，并锁定边界与异常输入的行为——
//! 空值/极值、缺字段、`null`、未知字段、未知枚举变体。这些是下游
//! （`wist-center` / `wist-gateway` 等）依赖的线上 JSON 契约，一旦改变即破坏兼容。
//!
//! 约束：本文件只读地使用模型类型，**不改动任何 jumo 生成类型**；4 个手写补充类型
//! （`GatewayListView` 与 3 个 `*Returned` 外壳）的 JSON 形状也在此固化。

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use wist_control::{
    AdminBindGatewayCustomer,
    AdminCreateGatewayInstance,
    AdminDispatchGlobalPolicy,
    AdminGatewayListReturned,
    AdminGatewayStatusListReturned,
    AdminGatewayStatusReturned,
    AdminGetAgentInstallCode,
    AdminListGatewayStatus,
    AdminQueryHostInventory,
    AdminReleaseGatewayWpInsId,
    AdminShowAgentRuntimeStatus,
    AdminShowGatewayStatus,
    AdminViewEffectiveResponsibility,
    AdminViewGatewayList,
    AdminViewHostRuntimeState,
    AdminViewNetworkTopology,
    AdminViewServiceTopology,
    AdminViewSoftwareVulnerabilities,
    AdvanceRolloutPlan,
    AgentBootstrapBundle,
    AgentControlAuthProfile,
    AgentControlCommand,
    AgentControlCommandsReturned,
    AgentCredentialIssued,
    AgentCredentialRejected,
    AgentCredentialRevoked,
    AgentCredentialVerificationResult,
    // 枚举
    AgentCredentialVerificationStatus,
    AgentCredentialVerified,
    AgentDownstreamMessageType,
    AgentEnrollmentResult,
    AgentEnrollmentResultStatus,
    AgentEnrollmentToken,
    AgentEnrollmentTokenStatus,
    AgentEnrollmentTokenValidation,
    AgentEnrollmentTokenValidationStatus,
    AgentFleetDispatchReceipt,
    AgentIdentity,
    AgentIdentityStatus,
    AgentInitialConfig,
    AgentInstallCode,
    AgentPolicyBinding,
    AgentRuntimeStatus,
    AgentUpstreamMessageType,
    ApproveRolloutPlan,
    ControlCenterTrustBundle,
    CreateRolloutPlan,
    CredentialBundle,
    DesiredBusinessIdentity,
    DispatchAgentFleetCommand,
    DuplicateRegistrationDetected,
    GatewayClientCertificate,
    GatewayClientCertificateStatus,
    GatewayControlConfig,
    GatewayCredentialBundle,
    GatewayCredentialVerificationResult,
    GatewayCustomerBinding,
    GatewayEnrollmentResult,
    GatewayHealth,
    GatewayIdentity,
    GatewayIdentityStatus,
    GatewayInitialConfig,
    GatewayInitializationStatus,
    GatewayInstance,
    GatewayInstanceLifecycleState,
    GatewayListView,
    GatewayManagementState,
    GatewayOverviewView,
    GatewayRuntimeStatus,
    GatewayStatusAccepted,
    GatewayUpgradePlan,
    GlobalPolicyDispatch,
    HostProfile,
    InitializeGatewayViaUrl,
    LinkUpstream,
    ListRolloutPlans,
    ManagementEndpointTrustBundle,
    PollControlCommands,
    PublishWarpGateway,
    PublishWistAgentd,
    QueryGatewayInitializationStatus,
    RegisterGateway,
    RenewGatewayCredential,
    ReportGatewayStatus,
    RolloutPhase,
    RolloutPlan,
    RolloutPlanEntry,
    RolloutPlanView,
    VerifyGatewayCredential,
    ViewGatewayList,
    ViewGatewayManagementState,
    ViewRolloutPlan,
    WarpGatewayInstance,
    WarpGatewayRelease,
    WistAgentdRelease,
};

const TS: &str = "2026-09-27T12:00:00Z";

/// 往返并断言序列化稳定（再序列化结果与首次一致）。
fn rt<T: Serialize + DeserializeOwned>(value: Value) -> Value {
    let decoded: T = serde_json::from_value(value).expect("deserialize");
    let first = serde_json::to_value(&decoded).expect("serialize");
    let redecoded: T = serde_json::from_value(first.clone()).expect("re-deserialize");
    let second = serde_json::to_value(&redecoded).expect("re-serialize");
    assert_eq!(first, second, "serde round-trip should be stable");
    first
}

fn rt_ok<T: Serialize + DeserializeOwned>(value: Value) {
    rt::<T>(value);
}

// ── 可复用的取样片段 ──────────────────────────────────────────────

fn gw_runtime_status() -> Value {
    json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.3.0",
        "status": "online",
        "health": "healthy",
        "memory_bytes": 536_870_912,
        "cpu_percent": 12.5,
        "last_seen_at": TS,
    })
}

fn host_profile() -> Value {
    json!({
        "cloud_instance_id": "i-abc",
        "node_id": "node-1",
        "hostname": "host-1",
        "os": "linux",
        "machine_id": "mid-1",
        "arch": "x86_64",
        "k8s_node_uid": "uid-1",
        "ip_addresses": ["10.0.0.1", "10.0.0.2"],
    })
}

fn agent_identity() -> Value {
    json!({
        "tenant_id": "t-1",
        "expires_at": TS,
        "status": "Active",
        "instance_id": "inst-1",
        "environment_id": "env-1",
        "agent_id": "agent-1",
        "issued_at": TS,
        "node_id": "node-1",
    })
}

// ── 1. 手写补充类型（非生成）的 JSON 形状 ─────────────────────────

#[test]
fn hand_written_view_types_round_trip() {
    rt_ok::<GatewayListView>(json!({
        "gateway_count": 6,
        "online_count": 4,
        "degraded_count": 1,
        "offline_count": 2,
        "updated_at": TS,
    }));

    rt_ok::<AdminGatewayListReturned>(json!({
        "list": {
            "gateway_count": 6,
            "online_count": 4,
            "degraded_count": 1,
            "offline_count": 2,
            "updated_at": TS,
        },
    }));

    rt_ok::<AdminGatewayStatusReturned>(json!({ "status": gw_runtime_status() }));

    rt_ok::<AdminGatewayStatusListReturned>(json!({
        "statuses": [gw_runtime_status()],
    }));
}

// ── 2. 网关域生成类型的往返 ──────────────────────────────────────

#[test]
fn gateway_domain_types_round_trip() {
    rt_ok::<GatewayIdentity>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "tenant_id": "t-1",
        "environment_id": "env-1",
        "node_id": "node-1",
        "issued_at": TS,
        "expires_at": TS,
        "status": "Active",
    }));

    rt_ok::<WarpGatewayInstance>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "boot_id": "boot-1",
        "version": "0.3.0",
        "started_at": TS,
        "last_seen_at": TS,
    }));

    rt_ok::<GatewayControlConfig>(json!({
        "config_id": "cfg-1",
        "gateway_id": "gw-1",
        "advertise_url": "https://gw.example",
        "enrollment_url": "https://gw.example/enroll",
        "gateway_url": "https://gw.example",
        "telemetry_url": "https://gw.example/telemetry",
        "updated_at": TS,
    }));

    let health = json!({ "gateway_id": "gw-1", "status": "healthy", "reported_at": TS });
    rt_ok::<GatewayHealth>(health.clone());

    rt_ok::<GatewayManagementState>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.3.0",
        "status": "online",
        "config": {
            "config_id": "cfg-1",
            "gateway_id": "gw-1",
            "advertise_url": "https://gw.example",
            "enrollment_url": "https://gw.example/enroll",
            "gateway_url": "https://gw.example",
            "telemetry_url": "https://gw.example/telemetry",
            "updated_at": TS,
        },
        "health": health,
        "last_seen_at": TS,
    }));

    rt_ok::<GatewayOverviewView>(json!({
        "gateway_id": "gw-1",
        "agent_total": 10,
        "agent_online": 8,
        "agent_unhealthy": 1,
        "status": "online",
        "updated_at": TS,
    }));

    rt_ok::<ViewGatewayManagementState>(json!({ "requested_by": "admin-1" }));

    rt_ok::<ControlCenterTrustBundle>(json!({
        "trust_bundle_id": "trust-1",
        "control_endpoint": "https://center.example",
        "ca_bundle": "control-center.pem",
        "server_name": "center.example",
        "expected_san": "center.example",
        "issued_at": TS,
        "expires_at": TS,
    }));

    rt_ok::<GatewayInitialConfig>(json!({
        "gateway_id": "gw-1",
        "control_center_endpoint": "https://center.example",
        "trust_bundle": {
            "trust_bundle_id": "trust-1",
            "control_endpoint": "https://center.example",
            "ca_bundle": "control-center.pem",
            "server_name": "center.example",
            "expected_san": "center.example",
            "issued_at": TS,
            "expires_at": TS,
        },
        "server_tls_required": true,
        "protocol_version": "v1",
        "enrollment_token_id": "tok-1",
    }));

    let instance = json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "lifecycle_state": "Linked",
        "created_at": TS,
        "initialized_at": TS,
    });
    rt_ok::<GatewayInstance>(instance.clone());
    // initialized_at 允许缺省（尚未初始化）。
    rt_ok::<GatewayInstance>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "lifecycle_state": "Provisioned",
        "created_at": TS,
    }));

    rt_ok::<GlobalPolicyDispatch>(json!({
        "dispatch_id": "disp-1",
        "policy_version": "v1",
        "target_count": 3,
        "status": "accepted",
        "dispatched_at": TS,
    }));

    rt_ok::<GatewayStatusAccepted>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "accepted_at": TS,
    }));

    // 状态回执带**中心期望的业务身份**（命令丢失 / 离线补偿，设计 §11.1）。
    rt_ok::<DesiredBusinessIdentity>(json!({
        "tenant_id": "tenant-acme",
        "revision": 2,
        "wp_ins_id": 100,
    }));
    rt_ok::<GatewayStatusAccepted>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "accepted_at": TS,
        "desired_business_identity": { "tenant_id": "tenant-acme", "revision": 2 },
    }));

    rt_ok::<GatewayCustomerBinding>(json!({
        "gateway_id": "gw-1",
        "customer_id": "cust-1",
        "status": "active",
        "bound_at": TS,
        "wp_ins_id": 107,
    }));
    // 已释放：两个新键可缺省（旧数据），带上时原样往返。
    rt_ok::<GatewayCustomerBinding>(json!({
        "gateway_id": "gw-1",
        "customer_id": "cust-1",
        "status": "released",
        "bound_at": TS,
        "wp_ins_id": 107,
        "wp_ins_id_released_at": TS,
        "wp_ins_id_released_by": "admin-1",
    }));

    rt_ok::<LinkUpstream>(json!({ "gateway_id": "gw-1", "requested_at": TS }));
    rt_ok::<InitializeGatewayViaUrl>(json!({ "init_url": "https://init", "requested_at": TS }));
    rt_ok::<ReportGatewayStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.3.0",
        "status": "online",
        "health": "healthy",
        "memory_bytes": 1024,
        "cpu_percent": 1.5,
        "reported_at": TS,
    }));
}

// ── 2b. 网关接入 seam 报文体（模型生成，`wist-control`）──────────────

/// `POST /api/v1/gateway/{register,credentials:renew,credentials/verify}` 的报文体：
/// 以前手写在 `wist-contracts::gateway_control`，现由模型生成到 `Control.Gateway.{Security,Supervision}`。
/// 下游（`wist-center` / `wist-gwlinkd`）两侧共用同一类型，这里固化其线上 JSON 形状。
#[test]
fn gateway_onboarding_seam_types_round_trip() {
    rt_ok::<RegisterGateway>(json!({
        "enrollment_token": "enroll-1",
        "instance_id": "inst-1",
        "certificate_signing_request": "-----BEGIN CERTIFICATE REQUEST-----\nA\n",
        "requested_at": TS,
    }));

    rt_ok::<RenewGatewayCredential>(json!({
        "gateway_id": "gw-1",
        "current_certificate_serial": "01",
        "certificate_signing_request": "CSR",
        "requested_at": TS,
    }));

    rt_ok::<VerifyGatewayCredential>(json!({
        "gateway_id": "gw-1",
        "certificate_serial": "01",
    }));

    let bundle = json!({
        "credential_id": "cred-1",
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "certificate": "-----BEGIN CERTIFICATE-----\nA\n-----END CERTIFICATE-----\n",
        "ca_bundle": null,
        "issued_at": TS,
        "not_before": TS,
        "not_after": TS,
    });
    rt_ok::<GatewayCredentialBundle>(bundle.clone());

    let enrollment = json!({
        "status": "accepted",
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "credential_id": "cred-1",
        "initial_config": "v1",
        "credential_bundle": bundle.clone(),
    });
    rt_ok::<GatewayEnrollmentResult>(enrollment.clone());

    // 注册回执**必须**带回长期凭据（客户端证书）：缺 `credential_bundle` 的报文解不了。
    let mut without_bundle = enrollment;
    without_bundle
        .as_object_mut()
        .expect("object")
        .remove("credential_bundle");
    assert!(serde_json::from_value::<GatewayEnrollmentResult>(without_bundle).is_err());

    rt_ok::<GatewayClientCertificate>(json!({
        "certificate_id": "cert-1",
        "gateway_id": "gw-1",
        "serial": "01",
        "certificate": "PEM",
        "ca_bundle": null,
        "issued_at": TS,
        "not_before": null,
        "not_after": null,
        "status": "Active",
    }));
    rt_ok::<GatewayClientCertificateStatus>(json!("Revoked"));

    rt_ok::<GatewayCredentialVerificationResult>(json!({
        "gateway_id": "gw-1",
        "certificate_serial": "01",
        "status": "valid",
        "verified_at": TS,
    }));
}

// ── 3. Agent 域生成类型的往返 ────────────────────────────────────

#[test]
fn agent_domain_types_round_trip() {
    rt_ok::<HostProfile>(host_profile());

    rt_ok::<AgentControlAuthProfile>(json!({
        "enrollment_token_rejected": true,
        "mtls_client_certificate_allowed": false,
        "agent_credential_required": true,
        "server_tls_required": true,
    }));

    rt_ok::<CredentialBundle>(json!({
        "not_before": TS,
        "not_after": TS,
        "certificate": "cert-pem",
        "auth_scheme": "bearer",
        "bearer_token": "agent-token",
        "ca_bundle": "ca.pem",
        "instance_id": "inst-1",
        "issued_at": TS,
        "credential_id": "cred-1",
        "private_key_ref": "file:///etc/agent.key",
        "agent_id": "agent-1",
    }));

    rt_ok::<AgentIdentity>(agent_identity());

    rt_ok::<AgentControlCommand>(json!({
        "requested_by": "admin-1",
        "command_kind": "refresh-policy",
        "issued_at": TS,
        "target_version": "v2",
        "sequence": 7,
        "expires_at": TS,
        "command_id": "cmd-1",
        "payload": "{}",
        "agent_id": "agent-1",
    }));

    rt_ok::<AgentBootstrapBundle>(json!({
        "expires_at": TS,
        "environment_id": "env-1",
        "control_endpoint": "https://center.example",
        "tenant_id": "t-1",
        "bundle_id": "bundle-1",
        "platforms": [
            {
                "platform": "aarch64-apple-darwin",
                "install_script_url": "https://dl/install/aarch64-apple-darwin/install.sh",
                "agent_package_url": "https://dl/agent.tar.gz",
                "agent_package_sha256": "deadbeef",
            }
        ],
        "trust_bundle": "trust-bundle",
    }));

    rt_ok::<AgentInstallCode>(json!({
        "x86_linux_install_code": "curl x86",
        "bootstrap_enrollment_token": "boot-token",
        "bootstrap_bundle": {
            "expires_at": TS,
            "environment_id": "env-1",
            "control_endpoint": "https://center.example",
            "tenant_id": "t-1",
            "bundle_id": "bundle-1",
            "platforms": [
                {
                    "platform": "x86_64-unknown-linux-musl",
                    "install_script_url": "https://dl/install/x86_64-unknown-linux-musl/install.sh",
                    "agent_package_url": "https://dl/agent.tar.gz",
                    "agent_package_sha256": "deadbeef",
                }
            ],
            "trust_bundle": "trust-bundle",
        },
        "arm_linux_install_code": "curl arm",
        "macos_install_code": "curl macos",
    }));

    rt_ok::<ManagementEndpointTrustBundle>(json!({
        "control_endpoint": "https://center.example",
        "expires_at": TS,
        "trust_bundle_id": "trust-1",
        "ca_bundle": "ca.pem",
        "expected_san": "center.example",
        "issued_at": TS,
        "server_name": "center.example",
    }));

    rt_ok::<AgentEnrollmentToken>(json!({
        "revoked_at": TS,
        "allowed_node_selector": "nodename=host-1",
        "tenant_id": "t-1",
        "environment_id": "env-1",
        "issued_at": TS,
        "used_count": 0,
        "issued_by": "admin-1",
        "token_id": "tok-1",
        "max_uses": 1,
        "expires_at": TS,
        "token_hash": "sha256:...",
        "status": "Active",
    }));

    rt_ok::<AgentEnrollmentTokenValidation>(json!({
        "host_profile": host_profile(),
        "validated_at": TS,
        "status": "Valid",
        "tenant_id": "t-1",
        "environment_id": "env-1",
        "token_id": "tok-1",
        "reason_code": "ok",
    }));

    rt_ok::<DuplicateRegistrationDetected>(json!({
        "node_id": "node-1",
        "existing_agent_id": "agent-1",
        "candidate_instance_id": "inst-2",
        "action": "reject",
        "detected_at": TS,
    }));

    rt_ok::<AgentCredentialIssued>(json!({
        "agent_id": "agent-1",
        "instance_id": "inst-1",
        "credential": "issued",
        "issued_at": TS,
    }));
    rt_ok::<AgentCredentialRejected>(json!({
        "agent_id": "agent-1",
        "instance_id": "inst-1",
        "reason_code": "bad",
        "rejected_at": TS,
    }));
    rt_ok::<AgentCredentialRevoked>(json!({
        "agent_id": "agent-1",
        "instance_id": "inst-1",
        "reason_code": "revoked",
        "revoked_at": TS,
    }));
    rt_ok::<AgentCredentialVerified>(json!({
        "agent_id": "agent-1",
        "instance_id": "inst-1",
        "verified_at": TS,
    }));
    rt_ok::<AgentCredentialVerificationResult>(json!({
        "agent_id": "agent-1",
        "instance_id": "inst-1",
        "reason_code": "ok",
        "status": "Verified",
        "verified_at": TS,
    }));

    rt_ok::<AgentEnrollmentResult>(json!({
        "credential_bundle": {
            "not_before": TS,
            "not_after": TS,
            "certificate": "cert-pem",
            "auth_scheme": "bearer",
            "bearer_token": "agent-token",
            "ca_bundle": "ca.pem",
            "instance_id": "inst-1",
            "issued_at": TS,
            "credential_id": "cred-1",
            "private_key_ref": "file:///etc/agent.key",
            "agent_id": "agent-1",
        },
        "initial_config": {
            "gateway_endpoint": "https://gw.example",
            "schema_version": "v1",
            "telemetry_output": "out",
            "policy_version": "policy-1",
            "mode": "normal",
        },
        "reason_code": "ok",
        "instance_id": "inst-1",
        "agent_id": "agent-1",
        "policy_binding": {
            "bound_at": TS,
            "policy_id": "policy-1",
            "agent_id": "agent-1",
            "policy_version": "v1",
        },
        "status": "Accepted",
        "issued_identity": agent_identity(),
    }));

    rt_ok::<AgentInitialConfig>(json!({
        "gateway_endpoint": "https://gw.example",
        "schema_version": "v1",
        "telemetry_output": "out",
        "policy_version": "policy-1",
        "mode": "normal",
    }));

    rt_ok::<AgentPolicyBinding>(json!({
        "bound_at": TS,
        "policy_id": "policy-1",
        "agent_id": "agent-1",
        "policy_version": "v1",
    }));

    rt_ok::<AgentRuntimeStatus>(json!({
        "version": "0.3.0",
        "health": "healthy",
        "instance_id": "inst-1",
        "agent_id": "agent-1",
        "status": "running",
        "last_seen_at": TS,
        "memory_bytes": 512,
        "cpu_percent": 10.5,
        "admin_latency_ms": 3,
    }));
}

// ── 4. agent_app / 平台发布 / 管理台消息类型 ─────────────────────

#[test]
fn app_and_admin_message_types_round_trip() {
    rt_ok::<AgentControlCommandsReturned>(json!({
        "messages": [{
            "requested_by": "admin-1",
            "command_kind": "refresh-policy",
            "issued_at": TS,
            "target_version": "v2",
            "sequence": 1,
            "expires_at": TS,
            "command_id": "cmd-1",
            "payload": "{}",
            "agent_id": "agent-1",
        }],
        "next_sequence": 2,
        "agent_id": "agent-1",
        "returned_at": TS,
        "instance_id": "inst-1",
    }));

    rt_ok::<PollControlCommands>(json!({
        "requested_at": TS,
        "last_seen_sequence": 1,
        "wait_ms": 30_000,
        "agent_id": "agent-1",
        "instance_id": "inst-1",
    }));

    rt_ok::<AdminGetAgentInstallCode>(json!({}));
    rt_ok::<AdminShowAgentRuntimeStatus>(json!({
        "requested_by": "admin-1",
        "agent_id": "agent-1",
    }));
    rt_ok::<AgentFleetDispatchReceipt>(json!({
        "dispatch_id": "disp-1",
        "command_kind": "upgrade",
        "target_count": 2,
        "status": "accepted",
        "created_at": TS,
    }));
    rt_ok::<DispatchAgentFleetCommand>(json!({
        "command_kind": "upgrade",
        "agent_ids": ["agent-1", "agent-2"],
        "requested_by": "admin-1",
    }));
    rt_ok::<GatewayInitializationStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "lifecycle_state": "Initializing",
        "initialized": false,
    }));
    rt_ok::<QueryGatewayInitializationStatus>(json!({ "gateway_id": "gw-1" }));

    rt_ok::<AdminReleaseGatewayWpInsId>(json!({
        "gateway_id": "gw-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminBindGatewayCustomer>(json!({
        "gateway_id": "gw-1",
        "customer_id": "cust-1",
        "wp_ins_id": 100,
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminCreateGatewayInstance>(json!({
        "gateway_name": "gw-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminDispatchGlobalPolicy>(json!({
        "policy_version": "v1",
        "gateway_ids": ["gw-1", "gw-2"],
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminListGatewayStatus>(json!({ "requested_by": "admin-1" }));
    rt_ok::<AdminQueryHostInventory>(json!({
        "tenant_id": "t-1",
        "environment_id": "env-1",
        "host_name": "host-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminShowGatewayStatus>(json!({
        "gateway_id": "gw-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminViewEffectiveResponsibility>(json!({
        "host_id": "host-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminViewGatewayList>(json!({ "requested_by": "admin-1" }));
    rt_ok::<AdminViewHostRuntimeState>(json!({
        "host_id": "host-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminViewNetworkTopology>(json!({ "requested_by": "admin-1" }));
    rt_ok::<AdminViewServiceTopology>(json!({
        "business_id": "biz-1",
        "service_id": "svc-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdminViewSoftwareVulnerabilities>(json!({
        "software_id": "sw-1",
        "host_id": "host-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<ViewGatewayList>(json!({ "requested_by": "admin-1" }));

    rt_ok::<CreateRolloutPlan>(json!({
        "action": "upgrade",
        "spec": "{\"targets\":[]}",
        "target_ids": ["gw-1"],
        "phase_count": 3,
        "deadline_at": TS,
        "timeout_seconds": 900,
        "batch_size": 0,
        "requested_by": "admin-1",
    }));
    rt_ok::<ListRolloutPlans>(json!({ "requested_by": "admin-1" }));
    rt_ok::<ApproveRolloutPlan>(json!({
        "plan_id": "plan-1",
        "approved_by": "admin-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<AdvanceRolloutPlan>(json!({
        "plan_id": "plan-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<ViewRolloutPlan>(json!({
        "plan_id": "plan-1",
        "requested_by": "admin-1",
    }));
    rt_ok::<RolloutPhase>(json!({
        "phase_index": 1,
        "target_ids": ["gw-1"],
        "advance_rule": "manual",
        "status": "pending",
    }));
    rt_ok::<RolloutPlan>(json!({
        "plan_id": "plan-1",
        "action": "upgrade",
        "spec": "{\"targets\":[]}",
        "deadline_at": TS,
        "timeout_seconds": 900,
        "phases": [{
            "phase_index": 1,
            "target_ids": ["gw-1"],
            "advance_rule": "manual",
            "status": "pending",
        }],
        "batch_size": 0,
        "current_phase": 1,
        "status": "rolling",
        "created_by": "admin-1",
        "created_at": TS,
        "approved_by": "admin-1",
        "approved_at": TS,
    }));
    rt_ok::<RolloutPlanEntry>(json!({
        "plan_id": "plan-1",
        "target_id": "gw-1",
        "work_id": "work-1",
        "status": "dispatched",
        "detail": null,
        "updated_at": TS,
    }));
    rt_ok::<RolloutPlanView>(json!({
        "plan": {
            "plan_id": "plan-1",
            "action": "upgrade",
            "spec": "{}",
            "deadline_at": TS,
            "timeout_seconds": 900,
            "phases": [],
            "batch_size": 0,
            "current_phase": 0,
            "status": "draft",
            "created_by": "admin-1",
            "created_at": TS,
        },
        "entries": [{
            "plan_id": "plan-1",
            "target_id": "gw-1",
            "work_id": null,
            "status": "pending",
            "detail": null,
            "updated_at": TS,
        }],
    }));
    rt_ok::<PublishWarpGateway>(json!({
        "version": "v2",
        "artifact_url": "https://dl/gw",
        "requested_by": "admin-1",
        "requested_at": TS,
    }));
    rt_ok::<PublishWistAgentd>(json!({
        "version": "v2",
        "artifact_url": "https://dl/agentd",
        "requested_by": "admin-1",
        "requested_at": TS,
    }));
    rt_ok::<WarpGatewayRelease>(json!({
        "version": "v2",
        "artifact_url": "https://dl/gw",
        "status": "published",
        "published_at": TS,
    }));
    rt_ok::<WistAgentdRelease>(json!({
        "version": "v2",
        "artifact_url": "https://dl/agentd",
        "status": "published",
        "published_at": TS,
    }));
}

// ── 5. 边界：空集合 / 空字符串 / 数值极值 ────────────────────────

#[test]
fn empty_collections_and_strings_round_trip() {
    // 空列表是合法状态（无网关/无 Agent/无步骤），必须与「请求失败」可区分。
    rt_ok::<AdminGatewayStatusListReturned>(json!({ "statuses": [] }));
    rt_ok::<HostProfile>(json!({
        "cloud_instance_id": "",
        "node_id": "node-1",
        "hostname": "",
        "os": "",
        "machine_id": "",
        "arch": "",
        "k8s_node_uid": "",
        "ip_addresses": [],
    }));
    rt_ok::<DispatchAgentFleetCommand>(json!({
        "command_kind": "",
        "agent_ids": [],
        "requested_by": "",
    }));
    rt_ok::<RolloutPlan>(json!({
        "plan_id": "",
        "action": "",
        "spec": "",
        "deadline_at": TS,
        "timeout_seconds": 0,
        "phases": [],
        "batch_size": 0,
        "current_phase": 0,
        "status": "",
        "created_by": "",
        "created_at": TS,
    }));
    rt_ok::<RolloutPhase>(json!({
        "phase_index": 0,
        "target_ids": [],
        "advance_rule": "",
        "status": "",
    }));
    rt_ok::<AgentControlCommandsReturned>(json!({
        "messages": [],
        "next_sequence": 0,
        "agent_id": "",
        "returned_at": TS,
        "instance_id": "",
    }));

    // 纯 DTO、无校验：全空字符串被原样接受。
    rt_ok::<AdminViewGatewayList>(json!({ "requested_by": "" }));
}

#[test]
fn numeric_boundaries_round_trip() {
    let encoded = rt::<GatewayListView>(json!({
        "gateway_count": i64::MAX,
        "online_count": i64::MIN,
        "degraded_count": 0,
        "offline_count": -1,
        "updated_at": TS,
    }));
    assert_eq!(encoded["gateway_count"], json!(i64::MAX));
    assert_eq!(encoded["online_count"], json!(i64::MIN));

    let encoded = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "memory_bytes": i64::MIN,
        "cpu_percent": -1.5e300,
        "admin_latency_ms": i64::MAX,
    }));
    assert_eq!(encoded["memory_bytes"], json!(i64::MIN));
    assert_eq!(encoded["admin_latency_ms"], json!(i64::MAX));

    // f64 极值（有限）：不应丢失或溢出。
    let encoded = rt::<GatewayRuntimeStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "v",
        "status": "s",
        "health": "h",
        "memory_bytes": 0,
        "cpu_percent": f64::MAX,
        "last_seen_at": TS,
    }));
    assert_eq!(encoded["cpu_percent"], json!(f64::MAX));
}

/// 网关对外基址（对外域名）随注册 / 状态上报带上；老发送端不带时缺省为 `None`（中心侧兜底）。
#[test]
fn gateway_public_base_url_is_optional_and_round_trips() {
    // 带值：注册 / 状态上报 / 运行态视图都能带上并往返。
    let encoded = rt::<RegisterGateway>(json!({
        "enrollment_token": "enroll-1",
        "instance_id": "inst-1",
        "public_base_url": "https://gw.example.com",
        "certificate_signing_request": "CSR",
        "requested_at": TS,
    }));
    assert_eq!(encoded["public_base_url"], json!("https://gw.example.com"));

    let encoded = rt::<ReportGatewayStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "public_base_url": "https://gw.example.com",
        "version": "0.1.26",
        "status": "online",
        "health": "healthy",
        "reported_at": TS,
    }));
    assert_eq!(encoded["public_base_url"], json!("https://gw.example.com"));

    let encoded = rt::<GatewayRuntimeStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "public_base_url": "https://gw.example.com",
        "version": "0.1.26",
        "status": "online",
        "health": "healthy",
        "last_seen_at": TS,
    }));
    assert_eq!(encoded["public_base_url"], json!("https://gw.example.com"));

    // 不带（老发送端）：仍可解，缺省为 `None`。
    let legacy: ReportGatewayStatus = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.24",
        "status": "online",
        "health": "healthy",
        "reported_at": TS,
    }))
    .expect("老状态报文应可解");
    assert_eq!(legacy.public_base_url, None);

    let legacy: RegisterGateway = serde_json::from_value(json!({
        "enrollment_token": "enroll-1",
        "instance_id": "inst-1",
        "certificate_signing_request": "CSR",
        "requested_at": TS,
    }))
    .expect("老注册报文应可解");
    assert_eq!(legacy.public_base_url, None);
}

/// gwlinkd（宿主侧常驻）**自身**版本随状态上报带上；它与 `version`（网关容器版本）是两回事，
/// 老 gwlinkd 不带这个键时缺省为 `None`。
#[test]
fn gateway_gwlinkd_version_is_optional_and_round_trips() {
    let encoded = rt::<ReportGatewayStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.26",
        "gops_version": "2.4.0",
        "gx_version": "0.17.0",
        "gwlinkd_version": "0.16.1",
        "status": "online",
        "health": "healthy",
        "reported_at": TS,
    }));
    assert_eq!(encoded["gwlinkd_version"], json!("0.16.1"));
    assert_eq!(
        encoded["version"],
        json!("0.1.26"),
        "gwlinkd 自己的版本不能顶替网关容器版本"
    );

    let encoded = rt::<GatewayRuntimeStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.26",
        "gwlinkd_version": "0.16.1",
        "status": "online",
        "health": "healthy",
        "last_seen_at": TS,
    }));
    assert_eq!(encoded["gwlinkd_version"], json!("0.16.1"));

    // 老 gwlinkd 不带这个键：仍可解，缺省为 None（中心页面显示「—」）。
    let legacy: ReportGatewayStatus = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.24",
        "status": "online",
        "health": "healthy",
        "reported_at": TS,
    }))
    .expect("老状态报文应可解");
    assert_eq!(legacy.gwlinkd_version, None);
}

/// 网关部署模式（`deployment_mode`）：可选字段，老网关不带也能解；存在时原样往返。
#[test]
fn gateway_deployment_mode_is_optional_and_round_trips() {
    let encoded = rt::<ReportGatewayStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.26",
        "deployment_mode": "platform",
        "status": "online",
        "health": "healthy",
        "reported_at": TS,
    }));
    assert_eq!(encoded["deployment_mode"], json!("platform"));

    let encoded = rt::<GatewayRuntimeStatus>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.26",
        "deployment_mode": "self",
        "status": "online",
        "health": "healthy",
        "last_seen_at": TS,
    }));
    assert_eq!(encoded["deployment_mode"], json!("self"));

    // 老网关不带这个键：仍可解，缺省为 None（中心侧视为未上报，不冒险匹配特定模式）。
    let legacy: ReportGatewayStatus = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "0.1.24",
        "status": "online",
        "health": "healthy",
        "reported_at": TS,
    }))
    .expect("老状态报文应可解");
    assert_eq!(legacy.deployment_mode, None);
}

/// 网关升级目标可带**中心派生的制品地址**（`artifact_url`）；无对应 release 时为 `None`
/// （执行器回落 `to_version`）。
#[test]
fn gateway_upgrade_plan_carries_an_optional_artifact_url() {
    let artifact_url = "https://center.example/api/v1/releases/artifact/warp-gateway/0.1.27/warp-gateway-0.1.27.tar.gz";
    let encoded = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-1",
        "component": "warp-gateway",
        "to_version": "0.1.27",
        "artifact_url": artifact_url,
    }));
    assert_eq!(encoded["artifact_url"], json!(artifact_url));

    // 无计划 / 无对应 release：字段缺省或 null 都映射为 `None`。
    let no_plan = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": false,
        "plan_id": null,
        "component": null,
        "to_version": null,
        "artifact_url": null,
    }));
    assert_eq!(no_plan["artifact_url"], json!(null));
}

/// 升级目标可带**计划动作**与**制品摘要**（发布 ②：agent 包下发）；缺省 / null → `None`。
#[test]
fn gateway_upgrade_plan_carries_an_optional_action_and_digest() {
    let digest = "3f9a1c0d5e7b2a6489f0c1d2e3a4b5c6d7e8f9012345678abcdef0123456789";
    let encoded = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-push-1",
        "component": "wist-agentd",
        "to_version": "0.1.9",
        "artifact_url": "https://center.example/api/v1/releases/artifact/wist-agentd/0.1.9/wist-agentd-0.1.9-aarch64-apple-darwin.tar.gz",
        "action": "push-agent-package",
        "artifact_sha256": format!("sha256:{digest}"),
    }));
    assert_eq!(encoded["action"], json!("push-agent-package"));
    assert_eq!(
        encoded["artifact_sha256"],
        json!(format!("sha256:{digest}"))
    );

    // 缺省 / null → `None`（老中心不带这两个键仍可解）。
    let legacy = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": false,
        "plan_id": null,
        "component": null,
        "to_version": null,
        "artifact_url": null,
        "action": null,
        "artifact_sha256": null,
    }));
    assert_eq!(legacy["action"], json!(null));
    assert_eq!(legacy["artifact_sha256"], json!(null));

    let omitted = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-1",
        "component": null,
        "to_version": null,
        "artifact_url": null,
    }));
    assert_eq!(omitted["action"], json!(null));
    assert_eq!(omitted["artifact_sha256"], json!(null));
}

/// 「Agent 包下发」（②）的**多平台**制品清单往返：每项带 平台 + 地址 + 摘要；空清单序列化时省略。
#[test]
fn gateway_upgrade_plan_carries_multi_platform_artifacts() {
    let encoded = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-push-2",
        "component": "wist-agentd",
        "to_version": "0.2.1-alpha",
        "action": "push-agent-package",
        "artifacts": [
            {
                "platform": "aarch64-apple-darwin",
                "artifact_url": "https://center.example/api/v1/releases/artifact/wist-agentd/0.2.1-alpha/wist-agentd-0.2.1-alpha-aarch64-apple-darwin.tar.gz",
                "artifact_sha256": "sha256:aa11"
            },
            {
                "platform": "x86_64-unknown-linux-musl",
                "artifact_url": "https://center.example/api/v1/releases/artifact/wist-agentd/0.2.1-alpha/wist-agentd-0.2.1-alpha-x86_64-unknown-linux-musl.tar.gz",
                "artifact_sha256": "sha256:bb22"
            }
        ]
    }));
    let artifacts = encoded["artifacts"].as_array().expect("artifacts array");
    assert_eq!(artifacts.len(), 2, "多平台：两个制品都要往返：{encoded}");
    assert_eq!(artifacts[0]["platform"], json!("aarch64-apple-darwin"));
    assert_eq!(artifacts[1]["platform"], json!("x86_64-unknown-linux-musl"));
    assert_eq!(artifacts[0]["artifact_sha256"], json!("sha256:aa11"));

    // 缺省（无键）→ 空 vec，序列化时**省略**（`skip_serializing_if = "Vec::is_empty"`）：
    // 老网关不会因多一个空键而误判。
    let omitted = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-1",
        "component": null,
        "to_version": null,
        "artifact_url": null,
    }));
    assert_eq!(omitted["artifacts"], json!(null));

    // 显式空数组同样回落省略。
    let explicit_empty = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-1",
        "component": null,
        "to_version": null,
        "artifact_url": null,
        "artifacts": [],
    }));
    assert_eq!(explicit_empty["artifacts"], json!(null));
}

/// 「证书下发」的证书载荷（公开 PEM）：带则原样往返，缺省序列化时省略。
#[test]
fn gateway_upgrade_plan_carries_an_optional_certificate_pem() {
    let pem = "-----BEGIN CERTIFICATE-----\nMIIB\n-----END CERTIFICATE-----\n";
    let encoded = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-cert-1",
        "component": "center-ca-g",
        "to_version": "aa11",
        "action": "push-certificate",
        "certificate_pem": pem,
    }));
    assert_eq!(encoded["action"], json!("push-certificate"));
    assert_eq!(encoded["certificate_pem"], json!(pem));

    // 缺省 / 无键 → `None`，序列化时省略（老网关 / 其它动作不因多一个空键受影响）。
    let omitted = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "plan-1",
        "component": null,
        "to_version": null,
        "artifact_url": null,
    }));
    assert_eq!(omitted["certificate_pem"], json!(null));
}

/// `artifacts` 条目的**前向兼容**：多带未知字段被忽略（不 `deny_unknown_fields`），且不回带。
#[test]
fn gateway_upgrade_artifact_tolerates_an_unknown_field() {
    let encoded = rt::<GatewayUpgradePlan>(json!({
        "gateway_id": "gw-1",
        "has_plan": true,
        "plan_id": "p",
        "component": "wist-agentd",
        "to_version": "0.2.1",
        "action": "push-agent-package",
        "artifacts": [
            {
                "platform": "aarch64-apple-darwin",
                "artifact_url": "https://c/a.tar.gz",
                "artifact_sha256": "sha256:aa",
                "future_field": { "nested": true }
            }
        ]
    }));
    let artifacts = encoded["artifacts"].as_array().expect("artifacts array");
    assert_eq!(artifacts.len(), 1);
    assert_eq!(artifacts[0]["platform"], json!("aarch64-apple-darwin"));
    assert!(
        artifacts[0].get("future_field").is_none(),
        "未知字段不被回带：{encoded}"
    );
}

/// 计划动作常量钉住 wire 值（中心与 `wist-gwlinkd` 共用；改值即破坏兼容）。
#[test]
fn rollout_action_constants_pin_the_wire_values() {
    assert_eq!(wist_control::ACTION_UPGRADE, "upgrade");
    assert_eq!(
        wist_control::ACTION_PUSH_AGENT_PACKAGE,
        "push-agent-package"
    );
}

// ── 6. 契约：缺字段 / null / 未知字段 / 未知枚举变体 ─────────────

#[test]
fn optional_fields_missing_or_null_yield_none() {
    // 注意：`version`/`status`/`health` 在代码里是必填 `String`（模型标为可选，见 review 报告），
    // 这里只验证真正的可选字段 `memory_bytes`/`cpu_percent`。
    let decoded: GatewayRuntimeStatus = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "v1",
        "status": "online",
        "health": "healthy",
        "last_seen_at": TS,
    }))
    .expect("可选字段缺省应可反序列化");
    assert_eq!(decoded.memory_bytes, None);
    assert_eq!(decoded.cpu_percent, None);

    let decoded: GatewayRuntimeStatus = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "version": "v1",
        "status": "online",
        "health": "healthy",
        "memory_bytes": null,
        "cpu_percent": null,
        "last_seen_at": TS,
    }))
    .expect("显式 null 应映射为 None");
    assert_eq!(decoded.memory_bytes, None);
    assert_eq!(decoded.cpu_percent, None);

    let decoded: GatewayInitialConfig = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "control_center_endpoint": "https://center",
        "server_tls_required": true,
        "protocol_version": "v1",
        "enrollment_token_id": "tok-1",
    }))
    .expect("trust_bundle 缺省应可反序列化");
    assert!(decoded.trust_bundle.is_none());

    let decoded: GatewayInstance = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "lifecycle_state": "Provisioned",
        "created_at": TS,
    }))
    .expect("initialized_at 缺省应可反序列化");
    assert!(decoded.initialized_at.is_none());

    // 旧中心不带 `desired_business_identity`：新 gwlinkd 必须能忍（不报错、无期望值）。
    let decoded: GatewayStatusAccepted = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "accepted_at": TS,
    }))
    .expect("desired_business_identity 缺省应可反序列化");
    assert!(decoded.desired_business_identity.is_none());

    // 旧形状的绑定（无 revision）：默认 1（与 store 侧一致；`0` 会让任何 `>=` 比较恒真）。
    let decoded: GatewayCustomerBinding = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "customer_id": "tenant-a",
        "status": "bound",
        "bound_at": TS,
    }))
    .expect("revision 缺省应可反序列化");
    assert_eq!(decoded.revision, 1);
    // 旧绑定没存过实例号：缺省与 wparse / 网关栈的默认值对齐（100）。
    assert_eq!(decoded.wp_ins_id, 100);
    assert!(decoded.wp_ins_id_released_at.is_none());
    assert!(decoded.wp_ins_id_released_by.is_none());

    let decoded: ControlCenterTrustBundle = serde_json::from_value(json!({
        "trust_bundle_id": "trust-1",
        "control_endpoint": "https://center",
        "ca_bundle": "ca.pem",
        "server_name": "center",
        "expected_san": "center",
    }))
    .expect("issued_at/expires_at 缺省应可反序列化");
    assert!(decoded.issued_at.is_none());
    assert!(decoded.expires_at.is_none());

    let decoded: AdminQueryHostInventory = serde_json::from_value(json!({
        "requested_by": "admin-1",
    }))
    .expect("三个过滤条件缺省应可反序列化");
    assert!(decoded.tenant_id.is_none());
    assert!(decoded.environment_id.is_none());
    assert!(decoded.host_name.is_none());

    let decoded: GatewayInitializationStatus = serde_json::from_value(json!({
        "gateway_id": "gw-1",
        "lifecycle_state": "Provisioned",
        "initialized": false,
    }))
    .expect("instance_id 缺省应可反序列化");
    assert!(decoded.instance_id.is_none());
}

#[test]
fn missing_required_field_is_rejected() {
    // 缺 gateway_count：非 Option 字段，必须报错（不能被默认成 0）。
    assert!(
        serde_json::from_value::<GatewayListView>(json!({
            "online_count": 1,
            "degraded_count": 0,
            "offline_count": 0,
            "updated_at": TS,
        }))
        .is_err(),
        "缺少必填字段 gateway_count 应报错"
    );
    assert!(
        serde_json::from_value::<GatewayRuntimeStatus>(json!({
            "gateway_id": "gw-1",
            "instance_id": "inst-1",
            "version": "v",
            "status": "s",
            "health": "h",
        }))
        .is_err(),
        "缺少必填字段 last_seen_at 应报错"
    );
    assert!(
        serde_json::from_value::<RolloutPhase>(json!({
            "target_ids": [],
            "advance_rule": "manual",
            "status": "pending",
        }))
        .is_err(),
        "缺少必填字段 phase_index 应报错"
    );
}

#[test]
fn null_for_required_field_is_rejected() {
    assert!(
        serde_json::from_value::<GatewayListView>(json!({
            "gateway_count": null,
            "online_count": 1,
            "degraded_count": 0,
            "offline_count": 0,
            "updated_at": TS,
        }))
        .is_err(),
        "必填字段为 null 应报错"
    );
    assert!(
        serde_json::from_value::<GatewayInstance>(json!({
            "gateway_id": "gw-1",
            "instance_id": "inst-1",
            "lifecycle_state": null,
            "created_at": TS,
        }))
        .is_err(),
        "枚举字段为 null 应报错"
    );
    assert!(
        serde_json::from_value::<ControlCenterTrustBundle>(json!({
            "trust_bundle_id": "trust-1",
            "control_endpoint": null,
            "ca_bundle": "ca.pem",
            "server_name": "center",
            "expected_san": "center",
        }))
        .is_err(),
        "必填 String 为 null 应报错"
    );
}

#[test]
fn unknown_fields_are_ignored() {
    // 默认 serde 行为：忽略未知字段（前向兼容——新增字段不会打挂旧消费者）。
    let encoded = rt::<GatewayStatusAccepted>(json!({
        "gateway_id": "gw-1",
        "instance_id": "inst-1",
        "accepted_at": TS,
        "future_field": "ignored",
    }));
    assert!(
        encoded.get("future_field").is_none(),
        "未知字段不应出现在重新序列化结果中"
    );

    let encoded = rt::<GatewayListView>(json!({
        "gateway_count": 1,
        "online_count": 1,
        "degraded_count": 0,
        "offline_count": 0,
        "updated_at": TS,
        "extra": 42,
    }));
    assert!(encoded.get("extra").is_none());
}

#[test]
fn unknown_enum_variant_is_rejected() {
    assert!(
        serde_json::from_value::<AgentDownstreamMessageType>(json!("NotAVariant")).is_err(),
        "未知下游消息类型应报错"
    );
    assert!(
        serde_json::from_value::<GatewayInstanceLifecycleState>(json!("Unknown")).is_err(),
        "未知生命周期状态应报错"
    );
    // 变体名大小写敏感。
    assert!(
        serde_json::from_value::<AgentIdentityStatus>(json!("active")).is_err(),
        "枚举变体名应大小写敏感"
    );
    // 合法变体照常通过。
    assert_eq!(
        serde_json::from_value::<AgentIdentityStatus>(json!("RenewalRequired")).expect("合法变体"),
        AgentIdentityStatus::RenewalRequired
    );
}

#[test]
fn enum_wire_names_are_exact() {
    let cases: &[(Value, &str)] = &[
        (
            serde_json::to_value(AgentDownstreamMessageType::PolicyRefreshHint).unwrap(),
            "PolicyRefreshHint",
        ),
        (
            serde_json::to_value(AgentUpstreamMessageType::ActionResult).unwrap(),
            "ActionResult",
        ),
        (
            serde_json::to_value(AgentEnrollmentTokenStatus::Exhausted).unwrap(),
            "Exhausted",
        ),
        (
            serde_json::to_value(AgentEnrollmentTokenValidationStatus::HostNotAllowed).unwrap(),
            "HostNotAllowed",
        ),
        (
            serde_json::to_value(AgentCredentialVerificationStatus::CredentialMismatch).unwrap(),
            "CredentialMismatch",
        ),
        (
            serde_json::to_value(AgentEnrollmentResultStatus::PendingReview).unwrap(),
            "PendingReview",
        ),
        (
            serde_json::to_value(GatewayIdentityStatus::RenewalRequired).unwrap(),
            "RenewalRequired",
        ),
        (
            serde_json::to_value(GatewayInstanceLifecycleState::Linked).unwrap(),
            "Linked",
        ),
    ];
    for (encoded, expected) in cases {
        assert_eq!(encoded, &json!(expected), "枚举线上名应与变体名一致");
    }
}

#[test]
fn hand_written_types_derive_equality_and_clone() {
    let value: GatewayListView = serde_json::from_value(json!({
        "gateway_count": 1,
        "online_count": 1,
        "degraded_count": 0,
        "offline_count": 0,
        "updated_at": TS,
    }))
    .expect("deserialize");
    let cloned = value.clone();
    assert_eq!(value, cloned, "Clone 后应相等");
    assert!(!format!("{value:?}").is_empty(), "应实现 Debug");
}

/// 数据清单（采集授权 + 调查数据）随 `AgentRuntimeStatus` 往返；缺字段 = `None`。
#[test]
fn agent_data_manifest_round_trips_and_is_optional() {
    // 老生产者不报 → 字段缺失仍可解析。
    let without = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
    }));
    assert!(without.get("data_manifest").is_none_or(Value::is_null));

    let encoded = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "data_manifest": {
            "collected_at": TS,
            "collection": [{
                "family": "HostMetrics",
                "work_id": "work-a-HostMetrics",
                "status": "active",
                "plan_version": 3,
                "acknowledged_version": 3,
                "inputs": [{ "kind": "MetricInterval", "target": "15s" }],
            }],
            "investigations": [{
                "command_id": "cmd-1",
                "topic": "disk",
                "observed_at": TS,
                "overall": "warn",
                "verdict": "Warn",
                "findings_ok": 2,
                "findings_warn": 1,
                "findings_fail": 0,
                "findings_unknown": 0,
                "judged": true,
            }],
        },
    }));
    assert_eq!(
        encoded["data_manifest"]["collection"][0]["family"],
        json!("HostMetrics")
    );
    assert_eq!(
        encoded["data_manifest"]["investigations"][0]["findings_warn"],
        json!(1)
    );
}

/// 调查任务状态随 `AgentRuntimeStatus` 往返；缺字段 = 空表（不是「没有在跑的调查」）。
#[test]
fn agent_investigation_tasks_round_trip_and_default_to_empty() {
    // 老生产者不报 → 字段缺失仍可解析，得到空表而不是报错。
    let without = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
    }));
    assert_eq!(without["investigations"], json!([]));

    // `null` 也当空表：一个字段的脏值不能拖垮整份机队上报。
    let null = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "investigations": null,
    }));
    assert_eq!(null["investigations"], json!([]));

    let encoded = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "investigations": [
            {
                "command_id": "cmd-1759",
                "topic": "disk",
                "requested_at": TS,
                "claimed_at": TS,
                "acked_at": null,
                "outcome": null,
                "detail": "已取走，扫描中（最长 120s）",
            },
            {
                "command_id": "cmd-1700",
                "topic": "load",
                "requested_at": TS,
                "claimed_at": TS,
                "acked_at": TS,
                "outcome": "succeeded",
                "detail": "load: 无异常",
            },
        ],
    }));
    let tasks = encoded["investigations"].as_array().expect("array");
    assert_eq!(tasks.len(), 2);
    assert_eq!(tasks[0]["command_id"], json!("cmd-1759"));
    // 未回执 = null；不得被填成 succeeded。
    assert!(tasks[0]["acked_at"].is_null());
    assert!(tasks[0]["outcome"].is_null());
    assert_eq!(tasks[1]["outcome"], json!("succeeded"));

    // 可字段真的可省：只要 `command_id` / `topic` / `requested_at` 在就能解。
    let minimal = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "investigations": [{ "command_id": "cmd_min", "topic": "disk", "requested_at": TS }],
    }));
    let task = &minimal["investigations"][0];
    assert!(task["claimed_at"].is_null());
    assert!(task["acked_at"].is_null());
    assert!(task["outcome"].is_null());
    assert!(task["detail"].is_null());

    // 未知字段（更新的网关加了列）不能把旧中心打挂。
    let tolerant = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "investigations": [{
            "command_id": "cmd_x",
            "topic": "disk",
            "requested_at": TS,
            "priority": "high",
        }],
    }));
    assert_eq!(tolerant["investigations"][0]["command_id"], json!("cmd_x"));
}

/// 调查运行态（在飞 + 容量 + 配额）随 `AgentRuntimeStatus` 往返；缺字段 = `None`。
#[test]
fn agent_investigation_runtime_round_trips_and_defaults_to_none() {
    let without = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
    }));
    assert!(without["investigation_runtime"].is_null());

    let encoded = rt::<AgentRuntimeStatus>(json!({
        "version": "v",
        "health": "h",
        "instance_id": "i",
        "agent_id": "a",
        "status": "s",
        "last_seen_at": TS,
        "investigation_runtime": {
            "in_flight": {
                "command_id": "cmd-1759",
                "topic": "disk",
                "requested_at": TS,
                "claimed_at": TS,
            },
            "queue_depth": 3,
            "queued": 2,
            "quota": { "limit": 12, "remaining": 5, "reset_at": TS },
        },
    }));
    let runtime = &encoded["investigation_runtime"];
    assert_eq!(runtime["queue_depth"], json!(3));
    assert_eq!(runtime["queued"], json!(2));
    assert_eq!(runtime["in_flight"]["command_id"], json!("cmd-1759"));
    assert_eq!(runtime["quota"]["limit"], json!(12));
    assert_eq!(runtime["quota"]["remaining"], json!(5));
}
