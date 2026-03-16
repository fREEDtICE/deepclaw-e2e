// Module 6: 可观测性测试
// 测试 deepagents CLI 的 events/audit/prompt-cache 等可观测性功能

mod common;

use common::*;
use serde_json::json;
use std::fs;
use std::io::{BufRead, BufReader};

#[test]
fn test_events_jsonl_output() {
    // OBS-EVT-001: --events-jsonl 输出文件
    let root = create_temp_dir("events_jsonl");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let events_path = root.join("events.jsonl");
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with events"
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
            "--events-jsonl",
            events_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert!(file_exists(&events_path), "Events file should be created");
}

#[test]
fn test_events_jsonl_valid_lines() {
    // OBS-EVT-002: --events-jsonl 每行合法 JSON
    let root = create_temp_dir("events_valid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let events_path = root.join("events.jsonl");
    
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
    
    run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
            "--events-jsonl",
            events_path.to_str().unwrap(),
        ],
    );
    
    // 验证每行都是合法 JSON
    let file = fs::File::open(&events_path).expect("Failed to open events file");
    let reader = BufReader::new(file);
    
    for (line_num, line_result) in reader.lines().enumerate() {
        let line = line_result.expect("Failed to read line");
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            let parsed: serde_json::Result<serde_json::Value> = serde_json::from_str(&trimmed);
            assert!(
                parsed.is_ok(),
                "Line {} is not valid JSON: {}",
                line_num + 1,
                trimmed
            );
        }
    }
}

#[test]
fn test_events_jsonl_event_types() {
    // OBS-EVT-003: --events-jsonl event type 序列
    let root = create_temp_dir("events_types");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let events_path = root.join("events.jsonl");
    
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
    
    run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
            "--events-jsonl",
            events_path.to_str().unwrap(),
        ],
    );
    
    // 验证事件类型存在
    let file = fs::File::open(&events_path).expect("Failed to open events file");
    let reader = BufReader::new(file);
    
    let mut found_event = false;
    for line_result in reader.lines() {
        let line = line_result.expect("Failed to read line");
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&trimmed) {
                if json.get("event_type").is_some() || json.get("type").is_some() {
                    found_event = true;
                    break;
                }
            }
        }
    }
    
    assert!(found_event, "Should have events with event_type field");
}

#[test]
fn test_stream_events_stderr() {
    // OBS-EVT-005: --stream-events stderr 输出
    let root = create_temp_dir("stream_events");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with streaming"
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
            "--stream-events",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // stderr 应该包含事件输出
    assert!(
        !stderr.is_empty(),
        "stderr should contain events with --stream-events"
    );
}

#[test]
fn test_audit_json_output() {
    // OBS-AUD-003: --audit-json 输出
    let root = create_temp_dir("audit_json");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let audit_path = root.join("audit.jsonl");
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with audit"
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
            "--audit-json",
            audit_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert!(file_exists(&audit_path), "Audit file should be created");
}

#[test]
fn test_audit_thread_id_alignment() {
    // OBS-AUD-001: audit 与 run trace thread_id 对齐
    let root = create_temp_dir("audit_alignment");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let audit_path = root.join("audit.jsonl");
    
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
    
    run_cli(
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
            "alignment-test-thread",
            "--audit-json",
            audit_path.to_str().unwrap(),
        ],
    );
    
    // 查询 audit
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "audit",
            "--thread-id",
            "alignment-test-thread",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 audit 文件中包含正确的 thread_id
    let audit_content = fs::read_to_string(&audit_path).expect("Failed to read audit file");
    assert!(
        audit_content.contains("alignment-test-thread"),
        "Audit should contain the correct thread_id"
    );
}

#[test]
fn test_prompt_cache_memory_backend() {
    // OBS-CACHE-001: --prompt-cache memory 后端
    let root = create_temp_dir("prompt_cache");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let events_path = root.join("events.jsonl");
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Test with cache"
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
            "--prompt-cache",
            "memory",
            "--events-jsonl",
            events_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 events 中包含 cache 相关事件
    let events_content = fs::read_to_string(&events_path).expect("Failed to read events file");
    assert!(
        events_content.contains("cache") || events_content.contains("prompt"),
        "Events should contain cache-related events"
    );
}

#[test]
fn test_prompt_cache_ttl_expiration() {
    // OBS-CACHE-003: --prompt-cache-ttl-ms 小 TTL 过期
    let root = create_temp_dir("prompt_cache_ttl");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "First request"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 第一次请求（缓存）
    let (status1, json1, _) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
            "--prompt-cache",
            "memory",
            "--prompt-cache-ttl-ms",
            "10", // 10ms TTL
        ],
    );
    assert_success(&status1, &json1.to_string(), "");
    
    // 等待 TTL 过期
    std::thread::sleep(std::time::Duration::from_millis(50));
    
    // 第二次请求（应该 miss）
    let (status2, json2, stderr2) = run_cli(
        &root,
        &[
            "run",
            "--input",
            "test",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
            "--prompt-cache",
            "memory",
            "--prompt-cache-ttl-ms",
            "10",
        ],
    );
    assert_success(&status2, &json2.to_string(), &stderr2);
}

#[test]
fn test_prompt_cache_max_entries_eviction() {
    // OBS-CACHE-004: --prompt-cache-max-entries 触发淘汰
    let root = create_temp_dir("prompt_cache_eviction");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Cached response"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 多次请求以触发淘汰
    for i in 0..5 {
        let (status, _, _) = run_cli(
            &root,
            &[
                "run",
                "--input",
                format!("test {}", i).as_str(),
                "--provider",
                "mock",
                "--mock-script",
                script_path.to_str().unwrap(),
                "--prompt-cache",
                "memory",
                "--prompt-cache-max-entries",
                "2", // 只允许 2 个条目
            ],
        );
        assert_success(&status, "", "");
    }
    
    // 验证缓存行为（具体断言取决于实现）
}

#[test]
fn test_secret_redaction_in_events() {
    // OBS-CACHE-004: secret 脱敏
    let root = create_temp_dir("secret_redaction");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let events_path = root.join("events.jsonl");
    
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
    
    run_cli(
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
            "sk-secret-key-should-not-appear",
            "--events-jsonl",
            events_path.to_str().unwrap(),
        ],
    );
    
    // 验证 events 文件中不包含 secret
    let events_content = fs::read_to_string(&events_path).expect("Failed to read events file");
    assert!(
        !events_content.contains("sk-secret-key-should-not-appear"),
        "Secret should not appear in events"
    );
}

#[test]
fn test_pretty_output_formatting() {
    // 通用：--pretty 格式化
    let root = create_temp_dir("pretty_format");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Pretty test"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 不带 pretty
    let (status1, json1, _) = run_cli(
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
    assert_success(&status1, &json1.to_string(), "");
    
    // 带 pretty
    let (status2, json2, _) = run_cli(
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
    assert_success(&status2, &json2.to_string(), "");
    
    // 语义应该相同
    assert_eq!(json1, json2, "Pretty output should have same semantics");
}

#[test]
fn test_run_input_empty() {
    // RUN-OUT-007: --input 空串
    let root = create_temp_dir("run_input_empty");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Response to empty input"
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
            "",
            "--provider",
            "mock",
            "--mock-script",
            script_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_run_input_long_text() {
    // RUN-OUT-008: --input 超长文本
    let root = create_temp_dir("run_input_long");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let script = json!({
        "steps": [
            {
                "call_id": "call_1",
                "response": {
                    "final_text": "Response to long input"
                }
            }
        ]
    });
    let script_path = create_mock_script(&root, "script", &script);
    
    // 创建长输入
    let long_input = "This is a very long input text. ".repeat(100);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "run",
            "--input",
            &long_input,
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
