// Module 3: Skill 命令族测试
// 测试 deepagents skill 命令的所有子命令

mod common;

use common::*;
use serde_json::json;
use std::fs;

#[test]
fn test_skill_init_new_directory() {
    // SKILL-INIT-001: skill init 新目录
    let root = create_temp_dir("skill_init");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let skill_dir = root.join("my-skill");
    
    let (status, json, stderr) = run_cli(
        &root,
        &["skill", "init", skill_dir.to_str().unwrap()],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证模板文件创建
    assert!(file_exists(&skill_dir.join("SKILL.md")), "SKILL.md should be created");
    assert!(file_exists(&skill_dir.join("tools.json")), "tools.json should be created");
}

#[test]
fn test_skill_init_existing_directory() {
    // SKILL-INIT-002: skill init 已存在目录
    let root = create_temp_dir("skill_init_existing");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let skill_dir = root.join("existing-skill");
    fs::create_dir_all(&skill_dir).unwrap();
    write_text(&skill_dir.join("SKILL.md"), "existing content");
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["skill", "init", skill_dir.to_str().unwrap()],
    );
    
    // 应该报错或拒绝覆盖
    assert!(!status.success() || stderr.contains("exists") || stderr.contains("already"),
        "Should report error for existing directory");
}

#[test]
fn test_skill_validate_source_missing() {
    // SKILL-VLD-001: skill validate --source 缺失
    let root = create_temp_dir("skill_validate_missing");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["skill", "validate"],
    );
    
    assert!(!status.success(), "Should fail without --source");
    assert!(
        stderr.contains("source") && stderr.contains("required"),
        "Should report missing --source error"
    );
}

#[test]
fn test_skill_validate_single_source() {
    // SKILL-VLD-002: skill validate 单源
    let root = create_temp_dir("skill_validate_single");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建有效 skill 包
    let skill_dir = root.join("valid-skill");
    create_skill_package(&skill_dir, "test-skill", "A test skill", &["tool1", "tool2"]);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "validate",
            "--source",
            skill_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_skill_list() {
    // SKILL-LST-001: skill list
    let root = create_temp_dir("skill_list");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 skill 包
    let skill_dir = root.join("skill-to-list");
    create_skill_package(&skill_dir, "listable-skill", "Skill to list", &["tool1"]);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "list",
            "--source",
            skill_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // 应该包含技能列表
}

#[test]
fn test_skill_install_default_registry() {
    // SKILL-INS-001: skill install 默认 registry
    let root = create_temp_dir("skill_install");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 skill 包
    let skill_dir = root.join("installable-skill");
    create_skill_package(&skill_dir, "installable", "Skill to install", &["tool1"]);
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "installed");
}

#[test]
fn test_skill_install_custom_registry() {
    // SKILL-INS-002: skill install 自定义 registry
    let root = create_temp_dir("skill_install_custom");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 skill 包
    let skill_dir = root.join("custom-skill");
    create_skill_package(&skill_dir, "custom-install", "Custom install skill", &["tool1"]);
    
    let registry_dir = root.join("custom-registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证安装到自定义 registry
    let manifest_path = registry_dir.join("custom-install").join("SKILL.md");
    assert!(file_exists(&manifest_path), "Skill should be installed to custom registry");
}

#[test]
fn test_skill_status() {
    // SKILL-STS-001: skill status 默认 registry
    let root = create_temp_dir("skill_status");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["skill", "status"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "summary");
}

#[test]
fn test_skill_versions_exists() {
    // SKILL-VER-001: skill versions 存在
    let root = create_temp_dir("skill_versions");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先安装一个 skill
    let skill_dir = root.join("versioned-skill");
    create_skill_package(&skill_dir, "versioned", "Versioned skill", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // 查询版本
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "versions",
            "versioned",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_skill_versions_not_exists() {
    // SKILL-VER-002: skill versions 不存在
    let root = create_temp_dir("skill_versions_not");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["skill", "versions", "nonexistent-skill"],
    );
    
    // 应该返回空列表或稳定错误
    assert!(
        status.success() || stderr.contains("not found") || stderr.contains("no versions"),
        "Should handle nonexistent skill"
    );
}

#[test]
fn test_skill_enable_success() {
    // SKILL-EN-001: skill enable name
    let root = create_temp_dir("skill_enable");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 安装并禁用 skill
    let skill_dir = root.join("enable-skill");
    create_skill_package(&skill_dir, "to-enable", "Skill to enable", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // 禁用
    run_cli(
        &root,
        &[
            "skill",
            "disable",
            "to-enable@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // 启用
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "enable",
            "to-enable",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "enabled", json!(true));
}

#[test]
fn test_skill_enable_governance_blocked() {
    // SKILL-EN-004: skill enable 治理阻断
    let root = create_temp_dir("skill_governance");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 安装并 quarantine skill
    let skill_dir = root.join("blocked-skill");
    create_skill_package(&skill_dir, "blocked", "Blocked skill", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // Quarantine
    run_cli(
        &root,
        &[
            "skill",
            "quarantine",
            "blocked@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
            "--reason",
            "test quarantine",
        ],
    );
    
    // 尝试 enable - 应该被阻断
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "enable",
            "blocked",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert!(!status.success(), "Should be blocked by governance");
    assert!(
        stderr.contains("governance") || stderr.contains("quarantin") || 
        json.get("error").and_then(|e| e.get("code")).map_or(false, |c| c.as_str() == Some("governance_blocked")),
        "Should report governance_blocked error"
    );
}

#[test]
fn test_skill_disable() {
    // SKILL-DIS-001: skill disable
    let root = create_temp_dir("skill_disable");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 安装 skill
    let skill_dir = root.join("disable-skill");
    create_skill_package(&skill_dir, "to-disable", "Skill to disable", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // 禁用
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "disable",
            "to-disable@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "disabled", json!(true));
}

#[test]
fn test_skill_quarantine_version_required() {
    // SKILL-QUR-001: skill quarantine 需要 version
    let root = create_temp_dir("skill_quarantine");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &["skill", "quarantine", "some-skill"],
    );
    
    assert!(!status.success(), "Should fail without version");
    assert!(
        stderr.contains("version") || stderr.contains("name@version"),
        "Should report missing version error"
    );
}

#[test]
fn test_skill_quarantine_with_reason() {
    // SKILL-QUR-002: skill quarantine with reason
    let root = create_temp_dir("skill_quarantine_reason");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 安装 skill
    let skill_dir = root.join("quarantine-skill");
    create_skill_package(&skill_dir, "to-quarantine", "Skill to quarantine", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // Quarantine with reason
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "quarantine",
            "to-quarantine@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
            "--reason",
            "security concern",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "quarantined", json!(true));
}

#[test]
fn test_skill_quarantine_default_reason() {
    // SKILL-QUR-004: skill quarantine 默认 reason
    let root = create_temp_dir("skill_quarantine_default");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 安装 skill
    let skill_dir = root.join("quarantine-default");
    create_skill_package(&skill_dir, "default-reason", "Default reason skill", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // Quarantine without reason
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "quarantine",
            "default-reason@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_skill_remove() {
    // SKILL-RM-002: skill remove
    let root = create_temp_dir("skill_remove");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 安装 skill
    let skill_dir = root.join("remove-skill");
    create_skill_package(&skill_dir, "to-remove", "Skill to remove", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // 删除
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "remove",
            "to-remove@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "removed", json!(true));
}

#[test]
fn test_skill_resolve_input_match() {
    // SKILL-RES-001: skill resolve 触发词命中
    let root = create_temp_dir("skill_resolve");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 skill 包
    let skill_dir = root.join("resolve-skill");
    create_skill_package(
        &skill_dir,
        "resolver",
        "Skill for resolution testing",
        &["tool1"],
    );
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    // Resolve
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "resolve",
            "--input",
            "I need help with file operations",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_has_key(&json, "selection");
}

#[test]
fn test_skill_resolve_skill_select_invalid() {
    // SKILL-RES-007: skill resolve --skill-select 非法值
    let root = create_temp_dir("skill_resolve_invalid");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, _json, stderr) = run_cli(
        &root,
        &[
            "skill",
            "resolve",
            "--input",
            "test",
            "--skill-select",
            "invalid_mode",
        ],
    );
    
    assert!(!status.success(), "Should fail for invalid skill-select");
    assert!(
        stderr.contains("invalid") || stderr.contains("skill-select"),
        "Should report invalid skill-select error"
    );
}

#[test]
fn test_skill_audit_thread_exists() {
    // SKILL-AUD-001: skill audit thread-id 存在
    let root = create_temp_dir("skill_audit");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先运行一个产生 audit 的命令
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
            "audit-test-thread",
        ],
    );
    
    // 查询 audit
    let (status, json, stderr) = run_cli(
        &root,
        &["skill", "audit", "--thread-id", "audit-test-thread"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_skill_audit_thread_not_found() {
    // SKILL-AUD-002: skill audit thread-id 不存在
    let root = create_temp_dir("skill_audit_not_found");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["skill", "audit", "--thread-id", "nonexistent-thread-12345"],
    );
    
    assert!(!status.success(), "Should fail for nonexistent thread");
    assert!(
        stderr.contains("not found") || stderr.contains("audit_not_found") ||
        json.get("error").and_then(|e| e.get("code")).map_or(false, |c| c.as_str() == Some("audit_not_found")),
        "Should report audit_not_found error"
    );
}

#[test]
fn test_skill_lifecycle_full() {
    // SKILL-LIFE-001: 完整生命周期
    let root = create_temp_dir("skill_lifecycle");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 skill 包
    let skill_dir = root.join("lifecycle-skill");
    create_skill_package(&skill_dir, "lifecycle", "Lifecycle test skill", &["tool1"]);
    
    let registry_dir = root.join("registry");
    fs::create_dir_all(&registry_dir).unwrap();
    
    // 1. Install
    let (status1, json1, _) = run_cli(
        &root,
        &[
            "skill",
            "install",
            "--source",
            skill_dir.to_str().unwrap(),
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    assert_success(&status1, &json1.to_string(), "");
    assert_json_has_key(&json1, "installed");
    
    // 2. Status
    let (status2, json2, _) = run_cli(
        &root,
        &["skill", "status", "--registry", registry_dir.to_str().unwrap()],
    );
    assert_success(&status2, &json2.to_string(), "");
    
    // 3. Disable
    let (status3, json3, _) = run_cli(
        &root,
        &[
            "skill",
            "disable",
            "lifecycle@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    assert_success(&status3, &json3.to_string(), "");
    
    // 4. Enable
    let (status4, json4, _) = run_cli(
        &root,
        &[
            "skill",
            "enable",
            "lifecycle",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    assert_success(&status4, &json4.to_string(), "");
    
    // 5. Remove
    let (status5, json5, _) = run_cli(
        &root,
        &[
            "skill",
            "remove",
            "lifecycle@1.0.0",
            "--registry",
            registry_dir.to_str().unwrap(),
        ],
    );
    assert_success(&status5, &json5.to_string(), "");
    assert_json_key_eq(&json5, "removed", json!(true));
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
