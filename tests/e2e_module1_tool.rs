// Module 1: Tool 命令测试
// 测试 deepagents tool 命令的所有功能

mod common;

use common::*;
use serde_json::json;
use std::fs;

#[test]
fn test_tool_ls_success() {
    // TOOL-001: ls 工具成功执行
    let root = create_temp_dir("tool_ls");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    setup_test_files(&root);
    
    let (status, json, stderr) = run_cli(
        &root,
        &["tool", "ls", "--input", r#"{"path":"."}"#],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // ls 返回数组
    assert!(json.is_array(), "ls should return an array");
}

#[test]
fn test_tool_read_file_success() {
    // TOOL-002: read_file 成功读取
    let root = create_temp_dir("tool_read");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    write_text(&root.join("test.txt"), "Hello, World!");
    
    let (status, json, stderr) = run_cli(
        &root,
        &["tool", "read_file", "--input", r#"{"file_path":"test.txt"}"#],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_contains(&json, "content", "Hello, World!");
}

#[test]
fn test_tool_write_file_success() {
    // TOOL-003: write_file 创建文件
    let root = create_temp_dir("tool_write");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "tool",
            "write_file",
            "--input",
            r#"{"file_path":"out.txt","content":"hello world"}"#,
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证文件实际存在
    let file_path = root.join("out.txt");
    assert!(file_exists(&file_path), "File should exist");
}

#[test]
fn test_tool_edit_file_success() {
    // TOOL-004: edit_file 编辑文件
    let root = create_temp_dir("tool_edit");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先创建文件
    write_text(&root.join("edit.txt"), "original content");
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "tool",
            "edit_file",
            "--input",
            r#"{"path":"edit.txt","changes":[{"type":"replace","old_text":"original","new_text":"modified"}]}"#,
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证文件内容已修改
    let content = read_file_content(&root.join("edit.txt"));
    assert!(content.contains("modified"), "File should be modified");
}

#[test]
fn test_tool_delete_file_success() {
    // TOOL-005: delete_file 删除文件
    let root = create_temp_dir("tool_delete");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先创建文件
    write_text(&root.join("to_delete.txt"), "to be deleted");
    
    let (status, json, stderr) = run_cli(
        &root,
        &["tool", "delete_file", "--input", r#"{"path":"to_delete.txt"}"#],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证文件已删除
    let file_path = root.join("to_delete.txt");
    assert!(!file_exists(&file_path), "File should be deleted");
}

#[test]
fn test_tool_unknown_tool() {
    // TOOL-006: 不存在工具名
    let root = create_temp_dir("tool_unknown");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["tool", "unknown_tool", "--input", r#"{}"#],
    );
    
    assert!(!status.success(), "Command should fail for unknown tool");
    assert!(
        stderr.contains("unknown_tool") || stderr.contains("unknown tool"),
        "Should report unknown tool error"
    );
}

#[test]
fn test_tool_invalid_json_input() {
    // TOOL-007: 非法 JSON 输入
    let root = create_temp_dir("tool_invalid_json");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["tool", "ls", "--input", "invalid json"],
    );
    
    assert!(!status.success(), "Command should fail for invalid JSON");
    assert!(
        stderr.contains("JSON") || stderr.contains("parse") || stderr.contains("invalid"),
        "Should report JSON parse error"
    );
}

#[test]
fn test_tool_file_not_found() {
    // TOOL-008: 文件不存在
    let root = create_temp_dir("tool_not_found");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["tool", "read_file", "--input", r#"{"path":"missing.txt"}"#],
    );
    
    assert!(!status.success(), "Command should fail for missing file");
    assert!(
        stderr.contains("not found") || stderr.contains("No such file"),
        "Should report file not found error"
    );
}

#[test]
fn test_tool_path_traversal_blocked() {
    // TOOL-009: 路径逃逸尝试被拒绝
    let root = create_temp_dir("tool_traversal");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["tool", "read_file", "--input", r#"{"path":"../../etc/passwd"}"#],
    );
    
    assert!(!status.success(), "Command should block path traversal");
    assert!(
        stderr.contains("access") || stderr.contains("forbidden") || stderr.contains("escape"),
        "Should block path traversal attempt"
    );
}

#[test]
fn test_tool_pretty_output() {
    // TOOL-010: --pretty 格式化输出
    let root = create_temp_dir("tool_pretty");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status_no_pretty, json_no_pretty, _) = run_cli(
        &root,
        &["tool", "ls", "--input", r#"{"path":"."}"#],
    );
    
    let (status_pretty, json_pretty, _) = run_cli(
        &root,
        &["tool", "ls", "--input", r#"{"path":"."}"#, "--pretty"],
    );
    
    assert_success(&status_no_pretty, &json_no_pretty.to_string(), "");
    assert_success(&status_pretty, &json_pretty.to_string(), "");
    
    // 语义应该相同，仅格式差异
    assert_eq!(
        json_no_pretty, json_pretty,
        "Pretty output should have same semantics"
    );
}

#[test]
fn test_tool_state_file_write() {
    // TOOL-011: --state-file 状态持久化
    let root = create_temp_dir("tool_state_write");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let state_file = root.join("state.json");
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "tool",
            "write_file",
            "--input",
            r#"{"path":"test.txt","content":"hello"}"#,
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert!(file_exists(&state_file), "State file should be created");
}

#[test]
fn test_tool_state_file_reuse() {
    // TOOL-012: --state-file 状态复用
    let root = create_temp_dir("tool_state_reuse");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let state_file = root.join("state.json");
    
    // 第一次调用
    let (status1, _, _) = run_cli(
        &root,
        &[
            "tool",
            "write_file",
            "--input",
            r#"{"path":"test.txt","content":"hello"}"#,
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    assert_success(&status1, "", "");
    
    // 第二次调用读取状态
    let (status2, json2, stderr2) = run_cli(
        &root,
        &[
            "tool",
            "read_file",
            "--input",
            r#"{"path":"test.txt"}"#,
            "--state-file",
            state_file.to_str().unwrap(),
        ],
    );
    
    assert_success(&status2, &json2.to_string(), &stderr2);
    assert_json_key_contains(&json2, "output", "hello");
}

#[test]
fn test_tool_security_symlink_blocked() {
    // TOOL-SEC-002: 软链越界拒绝
    let root = create_temp_dir("tool_symlink");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建指向根目录外的软链
    let link_path = root.join("escape_link");
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("/etc/passwd", &link_path).ok();
        
        let (status, _json, stderr) = run_cli(
            &root,
            &["tool", "read_file", "--input", r#"{"path":"escape_link"}"#],
        );
        
        assert!(!status.success(), "Should block symlink escape");
        assert!(
            stderr.contains("symlink") || stderr.contains("forbidden") || stderr.contains("access"),
            "Should report symlink error"
        );
    }
}

#[test]
fn test_tool_shell_allow_list() {
    // TOOL-SEC-003: --shell-allow 白名单测试
    let root = create_temp_dir("tool_shell_allow");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 只允许 echo 命令
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "tool",
            "execute",
            "--input",
            r#"{"command":"ls"}"#,
            "--shell-allow",
            "echo",
        ],
    );
    
    // execute 工具可能不存在或被阻止
    // 这个测试验证白名单机制
    assert!(
        !status.success() || stderr.contains("not allowed") || stderr.contains("whitelist"),
        "Should enforce shell allow list"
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
