// Module 5a: Memory 命令族测试 - 生命周期命令
// 测试 deepagents memory 命令的 put/get/edit/delete 等核心命令

mod common;

use common::*;
use serde_json::json;
use std::fs;

#[test]
fn test_memory_put_success() {
    // MEM-PUT-001: memory put 成功
    let root = create_temp_dir("memory_put");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "test.key",
            "--value",
            "test value content",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "success", json!(true));
}

#[test]
fn test_memory_put_duplicate_key() {
    // MEM-PUT-002: memory put 重复键更新
    let root = create_temp_dir("memory_put_dup");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 第一次 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "duplicate.key",
            "--value",
            "first value",
        ],
    );
    
    // 第二次 put（更新）
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "duplicate.key",
            "--value",
            "second value",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证值已更新
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "duplicate.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_contains(&json2, "value", "second value");
}

#[test]
fn test_memory_put_empty_value() {
    // MEM-PUT-004: memory put 空串
    let root = create_temp_dir("memory_put_empty");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "empty.key",
            "--value",
            "",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_put_with_title() {
    // MEM-PUT-006: memory put --title
    let root = create_temp_dir("memory_put_title");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "titled.key",
            "--value",
            "content",
            "--title",
            "My Test Title",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 title 保存
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "titled.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_contains(&json2, "title", "My Test Title");
}

#[test]
fn test_memory_put_scope_user() {
    // MEM-PUT-008: memory put --scope user
    let root = create_temp_dir("memory_put_user");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "user.scope.key",
            "--value",
            "user scoped value",
            "--scope",
            "user",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_put_scope_thread() {
    // MEM-PUT-009: memory put --scope thread
    let root = create_temp_dir("memory_put_thread");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "thread.scope.key",
            "--value",
            "thread scoped value",
            "--scope",
            "thread",
            "--scope-id",
            "thread-123",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_put_scope_workspace() {
    // MEM-PUT-010: memory put --scope workspace
    let root = create_temp_dir("memory_put_workspace");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "workspace.scope.key",
            "--value",
            "workspace scoped value",
            "--scope",
            "workspace",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_put_type_semantic() {
    // MEM-PUT-013: memory put --type semantic
    let root = create_temp_dir("memory_put_type");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "semantic.key",
            "--value",
            "semantic memory content",
            "--type",
            "semantic",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 type 保存
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "semantic.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_eq(&json2, "memory_type", json!("semantic"));
}

#[test]
fn test_memory_put_pinned() {
    // MEM-PUT-017: memory put --pinned 开
    let root = create_temp_dir("memory_put_pinned");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "pinned.key",
            "--value",
            "pinned content",
            "--pinned",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 pinned 标记
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "pinned.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_eq(&json2, "pinned", json!(true));
}

#[test]
fn test_memory_put_with_tags() {
    // MEM-PUT-020: memory put --tag 多个
    let root = create_temp_dir("memory_put_tags");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "tagged.key",
            "--value",
            "tagged content",
            "--tag",
            "tag1",
            "--tag",
            "tag2",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_remember_default_pinned() {
    // MEM-REM-001: memory remember 默认 pinned=true
    let root = create_temp_dir("memory_remember");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "remember",
            "--key",
            "remembered.key",
            "--value",
            "long term memory",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证默认 pinned=true
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "remembered.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_eq(&json2, "pinned", json!(true));
    assert_json_key_eq(&json2, "scope", json!("user"));
}

#[test]
fn test_memory_get_exists() {
    // MEM-GET-001: memory get key 存在
    let root = create_temp_dir("memory_get_exists");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "to_get.key",
            "--value",
            "gettable value",
        ],
    );
    
    // get
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "get", "--key", "to_get.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_contains(&json, "value", "gettable value");
}

#[test]
fn test_memory_get_not_exists() {
    // MEM-GET-002: memory get key 不存在
    let root = create_temp_dir("memory_get_not_exists");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "get", "--key", "nonexistent.key"],
    );
    
    assert!(
        !status.success() || json.get("value").map_or(false, |v| v.is_null()),
        "Should return null or error for nonexistent key"
    );
}

#[test]
fn test_memory_edit_value() {
    // MEM-EDT-001: memory edit --value 更新
    let root = create_temp_dir("memory_edit");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "to_edit.key",
            "--value",
            "original value",
        ],
    );
    
    // edit
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "to_edit.key",
            "--value",
            "updated value",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "updated", json!(true));
    
    // 验证值已更新
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "to_edit.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_contains(&json2, "value", "updated value");
}

#[test]
fn test_memory_edit_title() {
    // MEM-EDT-002: memory edit --title 更新
    let root = create_temp_dir("memory_edit_title");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "edit_title.key",
            "--value",
            "content",
            "--title",
            "old title",
        ],
    );
    
    // edit title
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "edit_title.key",
            "--title",
            "new title",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 title 已更新
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "edit_title.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_contains(&json2, "title", "new title");
}

#[test]
fn test_memory_pin() {
    // MEM-PIN-001: memory pin 激活项
    let root = create_temp_dir("memory_pin");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put 一个非 pinned
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "to_pin.key",
            "--value",
            "to be pinned",
        ],
    );
    
    // pin
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "pin", "--key", "to_pin.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 pinned=true
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "to_pin.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_eq(&json2, "pinned", json!(true));
}

#[test]
fn test_memory_unpin() {
    // MEM-UNP-001: memory unpin 激活项
    let root = create_temp_dir("memory_unpin");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put 一个 pinned
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "to_unpin.key",
            "--value",
            "to be unpinned",
            "--pinned",
        ],
    );
    
    // unpin
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "unpin", "--key", "to_unpin.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证 pinned=false
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "to_unpin.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_eq(&json2, "pinned", json!(false));
}

#[test]
fn test_memory_delete_success() {
    // MEM-DEL-001: memory delete 命中
    let root = create_temp_dir("memory_delete");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "to_delete.key",
            "--value",
            "to be deleted",
        ],
    );
    
    // delete
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "delete", "--key", "to_delete.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "deleted", json!(true));
    
    // 验证已删除
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "to_delete.key"],
    );
    assert!(
        !status2.success() || json2.get("value").map_or(false, |v| v.is_null()),
        "Key should be deleted"
    );
}

#[test]
fn test_memory_delete_not_found() {
    // MEM-DEL-002: memory delete 未命中
    let root = create_temp_dir("memory_delete_not");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "delete", "--key", "nonexistent.key"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    assert_json_key_eq(&json, "deleted", json!(false));
}

#[test]
fn test_memory_lifecycle_full() {
    // MEM-LIFE-001: 完整生命周期
    let root = create_temp_dir("memory_lifecycle");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 1. Put
    let (status1, json1, _) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "lifecycle.key",
            "--value",
            "lifecycle value",
            "--title",
            "Lifecycle Test",
        ],
    );
    assert_success(&status1, &json1.to_string(), "");
    
    // 2. Get
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "lifecycle.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
    
    // 3. Edit
    let (status3, json3, _) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "lifecycle.key",
            "--value",
            "updated lifecycle value",
        ],
    );
    assert_success(&status3, &json3.to_string(), "");
    
    // 4. Pin
    let (status4, json4, _) = run_cli(
        &root,
        &["memory", "pin", "--key", "lifecycle.key"],
    );
    assert_success(&status4, &json4.to_string(), "");
    
    // 5. Query
    let (status5, json5, _) = run_cli(
        &root,
        &["memory", "query", "--prefix", "lifecycle"],
    );
    assert_success(&status5, &json5.to_string(), "");
    
    // 6. Delete
    let (status6, json6, _) = run_cli(
        &root,
        &["memory", "delete", "--key", "lifecycle.key"],
    );
    assert_success(&status6, &json6.to_string(), "");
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
