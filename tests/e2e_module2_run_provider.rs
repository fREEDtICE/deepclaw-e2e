// Module 2: Run 命令测试 - Provider 与请求参数
// 测试 deepagents run 命令的 provider 相关功能

mod common;

use common::*;
use serde_json::json;
use std::fs;
use std::time::Duration;

#[test]
fn test_run_mock_provider_success() {
    // RUN-PROV-001: mock provider 成功
    let root = create_temp_dir("run_mock");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 mock script
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Task completed successfully"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "test_script", &script);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test task",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "final_text");
}

#[test]
fn test_run_mock2_provider_success() {
    // RUN-PROV-002: mock2 provider 成功
    let root = create_temp_dir("run_mock2");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Mock2 response"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "mock2_script", &script);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test task",
            "--provider",
            "mock2",
            "--mock-script",
            script_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_mock_script_missing_error() {
    // RUN-PROV-005: mock-script 缺失时报错
    let root = create_temp_dir("run_mock_missing");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["run", "--input", "test", "--provider", "mock"],
    );
    
    assert!(!status.success(), "Should fail without mock-script");
    assert!(
        stderr.contains("mock-script") || stderr.contains("required"),
        "Should report missing mock-script error"
    );
}

#[test]
fn test_run_unknown_provider_error() {
    // RUN-PROV-004: unknown provider 报错
    let root = create_temp_dir("run_unknown_provider");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["run", "--input", "test", "--provider", "unknown_provider"],
    );
    
    assert!(!status.success(), "Should fail for unknown provider");
    assert!(
        stderr.contains("unknown") || stderr.contains("provider"),
        "Should report unknown provider error"
    );
}

#[test]
fn test_run_model_required_for_openai_compatible() {
    // RUN-PROV-007: openai-compatible 缺失 model 时报错
    let root = create_temp_dir("run_model_required");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "openai-compatible",
            "--base-url",
            "http://localhost:9999",
        ],
    );
    
    assert!(!status.success(), "Should fail without model");
    assert!(
        stderr.contains("model") && stderr.contains("required"),
        "Should report missing model error"
    );
}

#[test]
fn test_run_api_key_env_missing() {
    // RUN-PROV-012: api-key-env 环境变量不存在时报错
    let root = create_temp_dir("run_api_key_missing");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "openai-compatible",
            "--model",
            "test-model",
            "--api-key-env",
            "NONEXISTENT_VAR_12345",
        ],
    );
    
    assert!(!status.success(), "Should fail without api key env var");
    assert!(
        stderr.contains("missing") || stderr.contains("env") || stderr.contains("key"),
        "Should report missing env var error"
    );
}

#[test]
fn test_run_tool_choice_auto() {
    // RUN-PROV-013: tool-choice auto
    let root = create_temp_dir("run_tool_choice_auto");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Completed with auto tool choice"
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
            "--tool-choice",
            "auto",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_tool_choice_invalid() {
    // RUN-PROV-016: tool-choice 非法值报错
    let root = create_temp_dir("run_tool_choice_invalid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            "/dev/null",
            "--tool-choice",
            "invalid_value",
        ],
    );
    
    assert!(!status.success(), "Should fail for invalid tool-choice");
    assert!(
        stderr.contains("invalid") || stderr.contains("tool-choice"),
        "Should report invalid tool-choice error"
    );
}

#[test]
fn test_run_structured_output_schema() {
    // RUN-PROV-017: structured-output-schema 直接 JSON
    let root = create_temp_dir("run_structured");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Structured output result",
                    "structured_output": {
                        "result": "success",
                        "value": 42
                    }
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    let schema = json!({
        "type": "object",
        "properties": {
            "result": {"type": "string"},
            "value": {"type": "integer"}
        }
    });
    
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
            "--structured-output-schema",
            &schema.to_string(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "structured_output");
}

#[test]
fn test_run_structured_output_name() {
    // RUN-PROV-021: structured-output-name 自定义名
    let root = create_temp_dir("run_structured_name");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Result",
                    "custom_output_name": {
                        "data": "value"
                    }
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    let schema = json!({"type": "object"});
    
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
            "--structured-output-schema",
            &schema.to_string(),
            "--structured-output-name",
            "custom_output_name",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_api_key_not_leaked() {
    // RUN-PROV-010: api-key 不泄漏到 stdout
    let root = create_temp_dir("run_api_key_leak");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test response"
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
            "--api-key",
            "sk-secret-key-12345",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 stdout 不包含 API key
    let stdout_str = json.to_string();
    assert!(
        !stdout_str.contains("sk-secret-key-12345"),
        "API key should not appear in stdout"
    );
    assert!(
        !stderr.contains("sk-secret-key-12345"),
        "API key should not appear in stderr"
    );
}

#[test]
fn test_run_base_url_override() {
    // RUN-PROV-009: base-url 覆盖默认地址
    let root = create_temp_dir("run_base_url");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 这个测试需要一个 fake server，这里只验证参数接受
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "openai-compatible",
            "--model",
            "test-model",
            "--base-url",
            "http://localhost:9999/v1",
            "--api-key",
            "test-key",
        ],
    );
    
    // 可能会因为连接失败而失败，但不应该因为参数解析失败
    assert!(
        stderr.contains("connection") || stderr.contains("connect") || status.success(),
        "Should accept base-url parameter"
    );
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
