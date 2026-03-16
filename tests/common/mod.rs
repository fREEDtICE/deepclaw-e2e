// DeepAgents CLI E2E 测试辅助模块

use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

/// CLI 二进制文件路径
pub const CLI_BINARY: &str = env!("CARGO_BIN_EXE_deepagents");

/// 运行 CLI 命令并返回结果
pub fn run_cli(root: &Path, args: &[&str]) -> (ExitStatus, Value, String) {
    let mut cmd = Command::new(CLI_BINARY);
    cmd.arg("--root").arg(root).args(args);
    
    let output = cmd
        .output()
        .expect("Failed to execute command");
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    // 尝试解析 JSON 输出
    let json_output = serde_json::from_str(&stdout).unwrap_or(json!({
        "raw_stdout": stdout.to_string()
    }));
    
    (output.status, json_output, stderr.to_string())
}

/// 运行 CLI 命令（完整输出）
pub fn run_cli_full(root: &Path, args: &[&str]) -> (ExitStatus, String, String) {
    let mut cmd = Command::new(CLI_BINARY);
    cmd.arg("--root").arg(root).args(args);
    
    let output = cmd
        .output()
        .expect("Failed to execute command");
    
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    
    (output.status, stdout, stderr)
}

/// 写入 JSON 文件
pub fn write_json(path: &Path, value: &Value) {
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent).expect("Failed to create parent directory");
    
    let content = serde_json::to_string_pretty(value).expect("Failed to serialize JSON");
    fs::write(path, content).expect("Failed to write JSON file");
}

/// 写入文本文件
pub fn write_text(path: &Path, content: &str) {
    let parent = path.parent().unwrap();
    fs::create_dir_all(parent).expect("Failed to create parent directory");
    fs::write(path, content).expect("Failed to write text file");
}

/// 读取 JSON 文件
pub fn read_json(path: &Path) -> Value {
    let content = fs::read_to_string(path).expect("Failed to read JSON file");
    serde_json::from_str(&content).expect("Failed to parse JSON")
}

/// 检查文件是否存在
pub fn file_exists(path: &Path) -> bool {
    path.exists()
}

/// 读取文件内容
pub fn read_file_content(path: &Path) -> String {
    fs::read_to_string(path).expect("Failed to read file")
}

/// 创建临时目录
pub fn create_temp_dir(prefix: &str) -> PathBuf {
    use std::time::{SystemTime, UNIX_EPOCH};
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    
    let temp_dir = std::env::temp_dir().join(format!("{}_{}", prefix, timestamp));
    fs::create_dir_all(&temp_dir).expect("Failed to create temp directory");
    temp_dir
}

/// 清理临时目录
pub fn cleanup_temp_dir(dir: &Path) {
    if dir.exists() {
        fs::remove_dir_all(dir).ok();
    }
}

/// 创建 mock script 文件
pub fn create_mock_script(root: &Path, name: &str, script: &Value) -> PathBuf {
    let script_path = root.join(format!("{}.json", name));
    write_json(&script_path, script);
    script_path
}

/// 创建测试文件
pub fn setup_test_files(root: &Path) {
    // 创建测试文件
    write_text(&root.join("test.txt"), "Hello, World!");
    
    // 创建子目录
    let subdir = root.join("subdir");
    fs::create_dir_all(&subdir).unwrap();
    write_text(&subdir.join("nested.txt"), "Nested file content");
}

/// 创建 skill 包 fixture
pub fn create_skill_package(dir: &Path, name: &str, description: &str, tools: &[&str]) {
    fs::create_dir_all(dir).unwrap();
    
    // 创建 SKILL.md
    let skill_md = format!(
        r#"---
name: {}
description: {}
version: 1.0.0
---

# {} Skill

This is a test skill for E2E testing.
"#,
        name, description, name
    );
    write_text(&dir.join("SKILL.md"), &skill_md);
    
    // 创建 tools.json
    let tools_json = json!({
        "tools": tools.iter().map(|t| {
            json!({
                "name": t,
                "description": format!("Test tool {}", t),
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "path": {"type": "string"}
                    },
                    "required": ["path"]
                }
            })
        }).collect::<Vec<_>>()
    });
    write_json(&dir.join("tools.json"), &tools_json);
}

/// 断言 JSON 包含某个键
pub fn assert_json_has_key(json: &Value, key: &str) {
    assert!(
        json.get(key).is_some(),
        "Expected JSON to have key '{}', but got: {:?}",
        key,
        json
    );
}

/// 断言 JSON 键值相等
pub fn assert_json_key_eq(json: &Value, key: &str, expected: Value) {
    let empty = json!({});
    let actual = json.get(key).unwrap_or(&empty);
    assert!(
        actual == &expected,
        "Expected {} to be {:?}, but got: {:?}",
        key,
        expected,
        actual
    );
}

/// 断言 JSON 键是字符串且包含子串
pub fn assert_json_key_contains(json: &Value, key: &str, substring: &str) {
    let value = json
        .get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("");
    assert!(
        value.contains(substring),
        "Expected {} to contain '{}', but got: '{}'",
        key,
        substring,
        value
    );
}

/// 断言命令成功
pub fn assert_success(status: &ExitStatus, stdout: &str, stderr: &str) {
    assert!(
        status.success(),
        "Command failed with status: {:?}\nstdout: {}\nstderr: {}",
        status.code(),
        stdout,
        stderr
    );
}

/// 断言命令失败
pub fn assert_failure(status: &ExitStatus, stderr_contains: &str, stderr: &str) {
    assert!(
        !status.success(),
        "Command should have failed but succeeded"
    );
    assert!(
        stderr.contains(stderr_contains),
        "Expected stderr to contain '{}', but got: {}",
        stderr_contains,
        stderr
    );
}
