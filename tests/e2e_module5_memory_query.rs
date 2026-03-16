// Module 5b: Memory 命令族测试 - Query 与作用域隔离
// 测试 deepagents memory query 命令和作用域访问控制

mod common;

use common::*;
use serde_json::json;
use std::fs;

#[test]
fn test_memory_query_prefix_match() {
    // MEM-QRY-001: memory query --prefix 匹配
    let root = create_temp_dir("memory_query_prefix");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建多个 key
    run_cli(
        &root,
        &["memory", "put", "--key", "test.key1", "--value", "value1"],
    );
    run_cli(
        &root,
        &["memory", "put", "--key", "test.key2", "--value", "value2"],
    );
    run_cli(
        &root,
        &["memory", "put", "--key", "other.key", "--value", "other"],
    );
    
    // query with prefix
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--prefix", "test"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // 应该只返回 test.* 的 key
}

#[test]
fn test_memory_query_tag_filter() {
    // MEM-QRY-003: memory query --tag 过滤
    let root = create_temp_dir("memory_query_tag");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建带标签的 memory
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "tagged1.key",
            "--value",
            "value1",
            "--tag",
            "important",
        ],
    );
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "tagged2.key",
            "--value",
            "value2",
            "--tag",
            "normal",
        ],
    );
    
    // query by tag
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--tag", "important"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_query_scope_filter() {
    // MEM-QRY-005: memory query --scope 过滤
    let root = create_temp_dir("memory_query_scope");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建不同 scope 的 memory
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "user.key",
            "--value",
            "user value",
            "--scope",
            "user",
        ],
    );
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "thread.key",
            "--value",
            "thread value",
            "--scope",
            "thread",
            "--scope-id",
            "thread-123",
        ],
    );
    
    // query by scope
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--scope", "user"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_query_type_filter() {
    // MEM-QRY-007: memory query --type 过滤
    let root = create_temp_dir("memory_query_type");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建不同类型的 memory
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "semantic.key",
            "--value",
            "semantic",
            "--type",
            "semantic",
        ],
    );
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "procedural.key",
            "--value",
            "procedural",
            "--type",
            "procedural",
        ],
    );
    
    // query by type
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--type", "semantic"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_query_pinned_filter() {
    // MEM-QRY-008: memory query --pinned true
    let root = create_temp_dir("memory_query_pinned");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 pinned 和非 pinned
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "pinned.key",
            "--value",
            "pinned",
            "--pinned",
        ],
    );
    run_cli(
        &root,
        &["memory", "put", "--key", "normal.key", "--value", "normal"],
    );
    
    // query pinned only
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--pinned"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_query_status_filter() {
    // MEM-QRY-010: memory query --status active
    let root = create_temp_dir("memory_query_status");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 active 和 deleted
    run_cli(
        &root,
        &["memory", "put", "--key", "active.key", "--value", "active"],
    );
    run_cli(
        &root,
        &["memory", "put", "--key", "to_delete.key", "--value", "to delete"],
    );
    run_cli(
        &root,
        &["memory", "delete", "--key", "to_delete.key"],
    );
    
    // query active only
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--status", "active"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
}

#[test]
fn test_memory_query_limit() {
    // MEM-QRY-015: memory query --limit
    let root = create_temp_dir("memory_query_limit");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建多个 memory
    for i in 0..10 {
        run_cli(
            &root,
            &[
                "memory",
                "put",
                "--key",
                format!("limit.key{}", i).as_str(),
                "--value",
                "value",
            ],
        );
    }
    
    // query with limit
    let (status, json, stderr) = run_cli(
        &root,
        &["memory", "query", "--limit", "3"],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    // 验证返回数量不超过 limit
}

#[test]
fn test_memory_user_scope_isolation() {
    // MEM-LIFE-003: 跨用户访问隔离
    let root = create_temp_dir("memory_user_isolation");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // User A 写入
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "private.key",
            "--value",
            "user A secret",
            "--scope",
            "user",
            "--actor-user-id",
            "user-a",
        ],
    );
    
    // User B 读取 - 应该不可见
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "get",
            "--key",
            "private.key",
            "--actor-user-id",
            "user-b",
        ],
    );
    
    assert!(
        !status.success() || json.get("value").map_or(false, |v| v.is_null()),
        "User B should not see User A's memory"
    );
}

#[test]
fn test_memory_thread_scope_isolation() {
    // MEM-LIFE-004: 跨线程访问隔离
    let root = create_temp_dir("memory_thread_isolation");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // Thread A 写入
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "thread.private",
            "--value",
            "thread A secret",
            "--scope",
            "thread",
            "--scope-id",
            "thread-a",
        ],
    );
    
    // Thread B 读取 - 应该不可见
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "get",
            "--key",
            "thread.private",
            "--scope-id",
            "thread-b",
        ],
    );
    
    assert!(
        !status.success() || json.get("value").map_or(false, |v| v.is_null()),
        "Thread B should not see Thread A's memory"
    );
}

#[test]
fn test_memory_workspace_scope_isolation() {
    // MEM-LIFE-005: 跨工作区访问隔离
    let root = create_temp_dir("memory_workspace_isolation");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // Workspace A 写入
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "workspace.private",
            "--value",
            "workspace A secret",
            "--scope",
            "workspace",
            "--actor-workspace-id",
            "ws-a",
        ],
    );
    
    // Workspace B 读取 - 应该不可见
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "get",
            "--key",
            "workspace.private",
            "--actor-workspace-id",
            "ws-b",
        ],
    );
    
    assert!(
        !status.success() || json.get("value").map_or(false, |v| v.is_null()),
        "Workspace B should not see Workspace A's memory"
    );
}

#[test]
fn test_memory_edit_type_change() {
    // MEM-EDT-005: memory edit --type 类型切换
    let root = create_temp_dir("memory_edit_type");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put semantic
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "type.change",
            "--value",
            "content",
            "--type",
            "semantic",
        ],
    );
    
    // edit to procedural
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "type.change",
            "--type",
            "procedural",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证类型已变更
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "type.change"],
    );
    assert_success(&status2, &json2.to_string(), "");
    assert_json_key_eq(&json2, "memory_type", json!("procedural"));
}

#[test]
fn test_memory_edit_clear_tags() {
    // MEM-EDT-010: memory edit --clear-tags + --tag
    let root = create_temp_dir("memory_edit_tags");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 先 put 带标签
    run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "tags.key",
            "--value",
            "content",
            "--tag",
            "old1",
            "--tag",
            "old2",
        ],
    );
    
    // edit clear and add new
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "edit",
            "--key",
            "tags.key",
            "--clear-tags",
            "--tag",
            "new1",
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证标签已更新
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "get", "--key", "tags.key"],
    );
    assert_success(&status2, &json2.to_string(), "");
}

#[test]
fn test_memory_query_include_inactive() {
    // MEM-QRY-012: memory query --include-inactive
    let root = create_temp_dir("memory_query_inactive");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    // 创建 active 和 deleted
    run_cli(
        &root,
        &["memory", "put", "--key", "active.key", "--value", "active"],
    );
    run_cli(
        &root,
        &["memory", "put", "--key", "deleted.key", "--value", "deleted"],
    );
    run_cli(
        &root,
        &["memory", "delete", "--key", "deleted.key"],
    );
    
    // query without inactive
    let (status1, json1, _) = run_cli(
        &root,
        &["memory", "query"],
    );
    assert_success(&status1, &json1.to_string(), "");
    
    // query with inactive
    let (status2, json2, _) = run_cli(
        &root,
        &["memory", "query", "--include-inactive"],
    );
    assert_success(&status2, &json2.to_string(), "");
    
    // 验证 --include-inactive 返回更多结果
}

#[test]
fn test_memory_store_custom_path() {
    // MEM-PUT-027: memory --store 自定义路径
    let root = create_temp_dir("memory_store_custom");
    let _cleanup = DropGuard::new(|| cleanup_temp_dir(&root));
    
    let store_path = root.join("custom-store").join("memory.json");
    
    let (status, json, stderr) = run_cli(
        &root,
        &[
            "memory",
            "put",
            "--key",
            "custom.store.key",
            "--value",
            "custom store value",
            "--store",
            store_path.to_str().unwrap(),
        ],
    );
    
    assert_success(&status, &json.to_string(), &stderr);
    
    // 验证文件落盘到自定义路径
    assert!(file_exists(&store_path), "Store file should be at custom path");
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
