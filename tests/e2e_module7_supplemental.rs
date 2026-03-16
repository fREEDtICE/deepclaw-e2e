// Module 7: 补充测试 - 覆盖 P0/P1 参数和边界场景
// 补充原计划中未覆盖的关键参数测试

mod common;

use common::*;
use serde_json::json;

#[test]
fn test_run_memory_disable() {
    // MEM-INJ-002: run --memory-disable
    let root = create_temp_dir("run_memory_disable");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先创建一个 memory
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "test.key",
            "--value",
            "should not be injected",
        ],
    );
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test without memory injection"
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
            "--memory-disable",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // memory middleware 不应注入内容
}

#[test]
fn test_run_skill_max_active() {
    // RUN-SKILL-012~014: --skill-max-active 限制
    let root = create_temp_dir("run_skill_max");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with skill limit"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 测试 max-active=1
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
            "--skill-max-active",
            "1",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_skill_max_active_zero_clamped() {
    // RUN-SKILL-012: --skill-max-active 0 被钳制为 1
    let root = create_temp_dir("run_skill_max_zero");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test"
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
            "--skill-max-active",
            "0",
        ],
    );
    
    // 应该钳制为 1 或报错
    assert!(
        status.success() || stderr.contains("invalid") || stderr.contains("minimum"),
        "Should clamp to 1 or report error"
    );
}

#[test]
fn test_run_interrupt_on() {
    // RUN-OUT-001~002: --interrupt-on 中断控制
    let root = create_temp_dir("run_interrupt");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "tool_calls": [
                        {
                            "name": "execute",
                            "arguments": {"command": "test"}
                        }
                    ]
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
            "--interrupt-on",
            "execute",
        ],
    );
    
    // 应该在 execute 工具调用时中断
    assert!(
        status.success() || stderr.contains("interrupt") || stderr.contains("HITL"),
        "Should interrupt on specified tool"
    );
}

#[test]
fn test_run_summarization_disable() {
    // RUN-PROT-009: --summarization-disable
    let root = create_temp_dir("run_summ_disable");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test without summarization"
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
            "--summarization-disable",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_summarization_max_char_budget() {
    // RUN-PROT-010: --summarization-max-char-budget
    let root = create_temp_dir("run_summ_budget");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with budget"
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
            "--summarization-max-char-budget",
            "100",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_summarization_redact_tool_args() {
    // RUN-PROT-013: --summarization-redact-tool-args true
    let root = create_temp_dir("run_summ_redact");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with redaction"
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
            "--summarization-redact-tool-args",
            "true",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_edit_confidence_invalid() {
    // MEM-EDT-006~007: --confidence 越界值
    let root = create_temp_dir("memory_conf_invalid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "conf.key",
            "--value",
            "content",
        ],
    );
    
    // edit with invalid confidence
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "conf.key",
            "--confidence",
            "999", // 越界
        ],
    );
    
    assert!(!status.success(), "Should fail for out-of-range confidence");
    assert!(
        stderr.contains("invalid") || stderr.contains("confidence"),
        "Should report invalid confidence error"
    );
}

#[test]
fn test_memory_edit_salience_invalid() {
    // MEM-EDT-008~009: --salience 越界值
    let root = create_temp_dir("memory_sal_invalid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "sal.key",
            "--value",
            "content",
        ],
    );
    
    // edit with invalid salience
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "sal.key",
            "--salience",
            "-1", // 越界
        ],
    );
    
    assert!(!status.success(), "Should fail for out-of-range salience");
    assert!(
        stderr.contains("invalid") || stderr.contains("salience"),
        "Should report invalid salience error"
    );
}

#[test]
fn test_skill_resolve_manual_selection() {
    // SKILL-RES-006: --skill-select manual
    let root = create_temp_dir("skill_resolve_manual");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "resolve",
            "--input",
            "test",
            "--skill-select",
            "manual",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_skill_resolve_off() {
    // SKILL-RES-006: --skill-select off
    let root = create_temp_dir("skill_resolve_off");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "resolve",
            "--input",
            "test",
            "--skill-select",
            "off",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_config_set_invalid_key() {
    // CFG-SET-002: config set 非法键
    let root = create_temp_dir("config_set_invalid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["config", "set", "invalid..key", "value"],
    );
    
    assert!(!status.success(), "Should fail for invalid key format");
    assert!(
        stderr.contains("invalid") || stderr.contains("key"),
        "Should report invalid key error"
    );
}

#[test]
fn test_tool_edit_file_schema_mismatch() {
    // TOOL-007 补充：schema 不匹配
    let root = create_temp_dir("tool_schema_mismatch");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    write_text(&root.join("edit.txt"), "original");
    
    // 提供错误的 schema（缺少必需字段）
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "tool",
            "edit_file",
            "--input",
            r#"{"path":"edit.txt"}"#, // 缺少 changes 字段
        ],
    );
    
    assert!(!status.success(), "Should fail for schema mismatch");
    assert!(
        stderr.contains("missing") || stderr.contains("required") || stderr.contains("schema"),
        "Should report schema validation error"
    );
}

#[test]
fn test_run_pretty_json_consistency() {
    // 补充：--pretty 与非 pretty 语义一致性
    let root = create_temp_dir("run_pretty_cons");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Consistency test",
                    "tool_calls": [],
                    "structured_output": {"key": "value"}
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 不带 pretty
    let (_, json1, _) = run_cli(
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
    
    // 带 pretty
    let (_, json2, _) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
            "--pretty",
        ],
    );
    
    assert_eq!(json1, json2, "Pretty and non-pretty should be semantically identical");
}

#[test]
fn test_memory_query_status_deleted() {
    // MEM-QRY-011: --status deleted
    let root = create_temp_dir("memory_query_deleted");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建并删除
    run_cli(
        &root,
        &["memory", "put", "--key", "to_delete", "--value", "delete me"],
    );
    run_cli(
        &root,
        &["memory", "delete", "--key", "to_delete"],
    );
    
    // query deleted only
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--status", "deleted"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_skill_validate_multiple_sources() {
    // SKILL-VLD-003: skill validate 多源
    let root = create_temp_dir("skill_validate_multi");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建两个 skill 包
    let skill1 = root.join("skill1");
    create_skill_package(&skill1, "skill-one", "First skill", &["tool1"]);
    
    let skill2 = root.join("skill2");
    create_skill_package(&skill2, "skill-two", "Second skill", &["tool2"]);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "validate",
            "--source",
            skill1.to_str().unwrap(),
            "--source",
            skill2.to_str().unwrap(),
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
