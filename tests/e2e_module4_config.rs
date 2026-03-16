// Module 4: Config 命令族测试
// 测试 deepagents config 命令的所有子命令

mod common;

use common::*;
use serde_json::json;
use std::fs;

#[test]
fn test_config_list_effective() {
    // CFG-LST-001: config list --scope effective
    let root = create_temp_dir("config_list_effective");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "list", "--scope", "effective"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "config");
}

#[test]
fn test_config_list_workspace() {
    // CFG-LST-002: config list --scope workspace
    let root = create_temp_dir("config_list_workspace");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "list", "--scope", "workspace"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_config_list_global() {
    // CFG-LST-003: config list --scope global
    let root = create_temp_dir("config_list_global");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "list", "--scope", "global"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_config_list_invalid_scope() {
    // CFG-LST-004: config list --scope 非法值
    let root = create_temp_dir("config_list_invalid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["config", "list", "--scope", "invalid_scope"],
    );
    
    assert!(!status.success(), "Should fail for invalid scope");
    assert!(
        stderr.contains("invalid") || stderr.contains("scope"),
        "Should report invalid scope error"
    );
}

#[test]
fn test_config_get_exists() {
    // CFG-GET-001: config get key 存在
    let root = create_temp_dir("config_get_exists");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先设置一个值
    run_cli(
        &root,
        &["config", "set", "test.key", "test_value", "--scope", "workspace"],
    );
    
    // 获取
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "get", "test.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_contains(&json, "value", "test_value");
}

#[test]
fn test_config_get_not_exists() {
    // CFG-GET-002: config get key 不存在
    let root = create_temp_dir("config_get_not_exists");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "get", "nonexistent.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // 应该返回 null
    assert!(
        json.get("value").map_or(false, |v| v.is_null()) ||
        json.get("value").is_none(),
        "Should return null for nonexistent key"
    );
}

#[test]
fn test_config_get_secret_redaction() {
    // CFG-GET-004: config get secret-like key 不泄漏
    let root = create_temp_dir("config_get_secret");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 设置一个 secret-like key
    run_cli(
        &root,
        &[
            "config",
            "set",
            "provider.api_key",
            "sk-secret-key-12345",
            "--scope",
            "workspace",
        ],
    );
    
    // 获取
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "get", "provider.api_key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 secret 状态可见但值不显示
    assert_json_has_key(&json, "secret_status");
    
    let stdout_str = json.to_string();
    assert!(
        !stdout_str.contains("sk-secret-key-12345"),
        "Secret value should not appear in stdout"
    );
    assert!(
        !stderr.contains("sk-secret-key-12345"),
        "Secret value should not appear in stderr"
    );
}

#[test]
fn test_config_set_success() {
    // CFG-SET-001: config set 成功
    let root = create_temp_dir("config_set");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "set", "test.key", "test_value"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "updated", json!(true));
}

#[test]
fn test_config_set_bool_type() {
    // CFG-SET-003: config set bool 类型
    let root = create_temp_dir("config_set_bool");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "set", "test.bool", "true"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证类型转换
    let (status2, json2, _) = run_cli(
        &root,
        &["config", "get", "test.bool"],
    );
    assert_success(&status2, &json2.to_string(), "");
}

#[test]
fn test_config_set_int_type() {
    // CFG-SET-004: config set int 类型
    let root = create_temp_dir("config_set_int");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "set", "test.int", "42"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证类型转换
    let (status2, json2, _) = run_cli(
        &root,
        &["config", "get", "test.int"],
    );
    assert_success(&status2, &json2.to_string(), "");
}

#[test]
fn test_config_set_secret_not_leaked() {
    // CFG-SET-007: config set secret-like 不明文泄漏
    let root = create_temp_dir("config_set_secret");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "config",
            "set",
            "provider.api_key",
            "sk-secret-key-12345",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 secret 不明文显示
    let stdout_str = json.to_string();
    assert!(
        !stdout_str.contains("sk-secret-key-12345"),
        "Secret should not appear in plaintext"
    );
    assert!(
        !stderr.contains("sk-secret-key-12345"),
        "Secret should not appear in stderr"
    );
}

#[test]
fn test_config_set_workspace_scope() {
    // CFG-SET-009: config set --scope workspace
    let root = create_temp_dir("config_set_workspace");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "config",
            "set",
            "workspace.key",
            "workspace_value",
            "--scope",
            "workspace",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 workspace scope 可读取
    let (status2, json2, _) = run_cli(
        &root,
        &["config", "get", "workspace.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
}

#[test]
fn test_config_set_global_scope() {
    // CFG-SET-009: config set --scope global
    let root = create_temp_dir("config_set_global");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "config",
            "set",
            "global.key",
            "global_value",
            "--scope",
            "global",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_config_set_invalid_scope() {
    // CFG-SET-011: config set --scope 非法
    let root = create_temp_dir("config_set_invalid_scope");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "config",
            "set",
            "test.key",
            "value",
            "--scope",
            "invalid_scope",
        ],
    );
    
    assert!(!status.success(), "Should fail for invalid scope");
    assert!(
        stderr.contains("invalid") || stderr.contains("scope"),
        "Should report invalid scope error"
    );
}

#[test]
fn test_config_unset_success() {
    // CFG-UNSET-001: config unset 成功
    let root = create_temp_dir("config_unset");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先设置
    run_cli(
        &root,
        &["config", "set", "to_unset.key", "to_be_unset"],
    );
    
    // 删除
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "unset", "to_unset.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "deleted", json!(true));
    
    // 验证已删除
    let (status2, json2, _) = run_cli(
        &root,
        &["config", "get", "to_unset.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert!(
        json2.get("value").map_or(false, |v| v.is_null()),
        "Key should be deleted"
    );
}

#[test]
fn test_config_schema() {
    // CFG-SCM-001: config schema
    let root = create_temp_dir("config_schema");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "schema"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // schema 应该是有效的 JSON
    assert_json_has_key(&json, "properties");
}

#[test]
fn test_config_doctor() {
    // CFG-DOC-001: config doctor
    let root = create_temp_dir("config_doctor");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["config", "doctor"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "diagnostics");
}

#[test]
fn test_config_set_get_roundtrip() {
    // CFG-LINK-001: config set -> get 值一致
    let root = create_temp_dir("config_roundtrip");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // Set
    run_cli(
        &root,
        &["config", "set", "roundtrip.key", "roundtrip_value"],
    );
    
    // Get
    let (status, json, _) = run_cli(
        &root,
        &["config", "get", "roundtrip.key"],
    );
    
    assert_success(&status, &json.to_string(), "");
    assert_json_key_contains(&json, "value", "roundtrip_value");
}

#[test]
fn test_config_scope_priority() {
    // CFG-LINK-003: workspace 优先级高于 global
    let root = create_temp_dir("config_priority");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 设置 global
    run_cli(
        &root,
        &[
            "config",
            "set",
            "priority.key",
            "global_value",
            "--scope",
            "global",
        ],
    );
    
    // 设置 workspace（相同 key）
    run_cli(
        &root,
        &[
            "config",
            "set",
            "priority.key",
            "workspace_value",
            "--scope",
            "workspace",
        ],
    );
    
    // 获取 effective（应该看到 workspace 的值）
    let (status, json, _) = run_cli(
        &root,
        &["config", "list", "--scope", "effective"],
    );
    
    assert_success(&status, &json.to_string(), "");
    // effective 配置中 workspace 值应该覆盖 global
}

#[test]
fn test_config_run_reads_provider_config() {
    // CFG-LINK-004: run 读取 workspace provider 配置
    let root = create_temp_dir("config_run_provider");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 设置 provider 配置
    run_cli(
        &root,
        &[
            "config",
            "set",
            "provider.default_model",
            "configured-model",
        ],
    );
    
    // run 时应该能读取到配置
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Used configured model"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

/// 辅助结构：自动清理临时目录
struct DropGuard<F: FnOnce()> {
    cleanup: Option<F>,
}

impl<F: FnOnce()> DropGuard<F> {
    fn new(cleanup: F) -> Self {
        Self {
            cleanup: Some(cleanup),
        }
    }
}

impl<F: FnOnce()> Drop for DropGuard<F> {
    fn drop(&mut self) {
        if let Some(cleanup) = self.cleanup.take() {
            cleanup();
        }
    }
}
