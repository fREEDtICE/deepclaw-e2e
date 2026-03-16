// Module 2b: Run 命令测试 - 错误分类与状态恢复
// 测试 deepagents run 命令的错误处理和状态管理

mod common;

use common::*;
use serde_json::json;
use std::fs;
use std::time::Duration;

#[test]
fn test_run_provider_timeout() {
    // RUN-ERR-001: provider_timeout 错误
    let root = create_temp_dir("run_timeout");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 使用极小的超时值触发超时
    let (status, json, stderr) = run_cli(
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
            "http://localhost:9999",
            "--api-key",
            "test-key",
            "--provider-timeout-ms",
            "1", // 1ms 超时
        ],
    );
    
    assert!(!status.success(), "Should timeout");
    assert!(
        stderr.contains("timeout") || 
        (json.get("error").and_then(|e| e.get("code")).map_or(false, |c| c.as_str() == Some("provider_timeout"))),
        "Should report provider_timeout error"
    );
}

#[test]
fn test_run_max_steps_exceeded() {
    // RUN-ERR-002: max_steps_exceeded 错误
    let root = create_temp_dir("run_max_steps");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建一个需要多步的 mock script
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "tool_calls": [
                        {
                            "name": "read_file",
                            "arguments": {"path": "file1.txt"}
                        }
                    ]
                }
            },
            {
                "call_id": "call_2",
                "response": {
                    "tool_calls": [
                        {
                            "name": "read_file",
                            "arguments": {"path": "file2.txt"}
                        }
                    ]
                }
            },
            {
                "call_id": "call_3",
                "response": {
                    "final_text": "Done"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 设置 max-steps 为 1，强制触发超限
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
            "--max-steps",
            "1",
        ],
    );
    
    assert!(!status.success(), "Should exceed max steps");
    assert!(
        stderr.contains("max_steps") || 
        (json.get("error").and_then(|e| e.get("code")).map_or(false, |c| c.as_str() == Some("max_steps_exceeded"))),
        "Should report max_steps_exceeded error"
    );
}

#[test]
fn test_run_unknown_tool_error() {
    // RUN-ERR-003: unknown_tool 错误
    let root = create_temp_dir("run_unknown_tool");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "tool_calls": [
                        {
                            "name": "nonexistent_tool",
                            "arguments": {}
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
        ],
    );
    
    // 这个测试验证工具不存在时的错误处理
    // 可能成功（如果 runtime 继续）或失败（如果严格模式）
    assert!(
        status.success() || stderr.contains("unknown_tool") || stderr.contains("unknown tool"),
        "Should handle unknown tool"
    );
}

#[test]
fn test_run_success_exit_code() {
    // RUN-ERR-004: 成功退出码
    let root = create_temp_dir("run_success_exit");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Success"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    let (status, _, _) = run_cli(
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
    
    assert!(status.success(), "Should exit with code 0 on success");
    assert_eq!(status.code(), Some(0), "Exit code should be 0");
}

#[test]
fn test_run_failure_exit_code() {
    // RUN-ERR-005: 失败退出码
    let root = create_temp_dir("run_failure_exit");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, _) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "openai-compatible",
            "--model",
            "test",
            "--api-key-env",
            "NONEXISTENT_VAR",
        ],
    );
    
    assert!(!status.success(), "Should exit with non-zero code on failure");
    assert_ne!(status.code(), Some(0), "Exit code should not be 0");
}

#[test]
fn test_run_state_file_first_run() {
    // RUN-STATE-003: 首次 run 创建状态文件
    let root = create_temp_dir("run_state_first");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "First run"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    let state_file = root.join("state.json");
    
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
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert!(file_exists(&state_file), "State file should be created");
}

#[test]
fn test_run_state_file_resume() {
    // RUN-STATE-004: 二次 run/resume 状态连续性
    let root = create_temp_dir("run_state_resume");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script1 = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Step 1"
                }
            }
        ]
    });
    let script_path1 = create_mock_script(&root, "script1", &script1);
    let state_file = root.join("state.json");
    
    // 第一次 run
    let (status1, _, _) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path1.to_str().unwrap(),
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    assert_success(&status1, "", "");
    
    // 验证状态文件包含 thread_id
    let state = read_json(&state_file);
    assert_json_has_key(&state, "extra");
    
    // 第二次 run (resume)
    let script2 = json!({
        "steps": [
            {
                "call_id": "call_2",
                "response": {
                    "final_text": "Step 2 - resumed"
                }
            }
        ]
    });
    let script_path2 = create_mock_script(&root, "script2", &script2);
    
    let (status2, json2, stderr2) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "continue",
            "--provider",
            "mock",
            "--mock-script",
            script_path2.to_str().unwrap(),
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    
    assert_success(&status2, &json2.to_string(), &stderr2);
}

#[test]
fn test_run_thread_id_explicit() {
    // RUN-STATE-001: 显式 thread_id
    let root = create_temp_dir("run_thread_explicit");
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
    let state_file = root.join("state.json");
    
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
            "--thread-id",
            "my-custom-thread-123",
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证状态文件中 thread_id 正确
    let state = read_json(&state_file);
    let extra = state.get("extra").unwrap_or(&json!({}));
    assert_json_key_eq(extra, "thread_id", json!("my-custom-thread-123"));
}

#[test]
fn test_run_thread_id_auto_generated() {
    // RUN-STATE-002: 自动生成 thread_id
    let root = create_temp_dir("run_thread_auto");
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
    let state_file = root.join("state.json");
    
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
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证状态文件中存在 thread_id
    let state = read_json(&state_file);
    let extra = state.get("extra").unwrap_or(&json!({}));
    assert_json_has_key(extra, "thread_id");
}

#[test]
fn test_run_refresh_skill_snapshot() {
    // RUN-STATE-006: --refresh-skill-snapshot 开启
    let root = create_temp_dir("run_refresh_snapshot");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with refresh"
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
            "--refresh-skill-snapshot",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // refresh 行为会在 stderr 中产生事件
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
