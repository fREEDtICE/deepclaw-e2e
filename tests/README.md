# DeepAgents CLI E2E 测试执行指南

## 目录结构

```
tests/
├── common/
│   └── mod.rs                          # 公共测试辅助模块
├── fixtures/
│   ├── mock-scripts/                   # Mock Provider 脚本
│   │   ├── single_tool_call.json
│   │   ├── multi_tool_calls.json
│   │   └── error_timeout.json
│   └── skills/
│       ├── valid-skill/                # 有效技能包
│       │   ├── SKILL.md
│       │   └── tools.json
│       └── invalid-skill/              # 无效技能包（用于错误测试）
│           ├── SKILL.md
│           └── tools.json
├── e2e_module1_tool.rs                 # Module 1: Tool 命令测试
├── e2e_module2_run_provider.rs         # Module 2a: Run-Provider 参数测试
├── e2e_module2_run_errors.rs           # Module 2b: Run-错误分类与状态恢复
├── e2e_module3_skills.rs               # Module 3: Skill 命令族测试
├── e2e_module4_config.rs               # Module 4: Config 命令族测试
├── e2e_module5_memory_lifecycle.rs     # Module 5a: Memory-生命周期命令
├── e2e_module5_memory_query.rs         # Module 5b: Memory-Query 与作用域隔离
└── e2e_module6_observability.rs        # Module 6: 可观测性测试
```

## 测试模块概览

### Module 1: Tool 命令测试 (e2e_module1_tool.rs)
- **用例数**: 16 个
- **覆盖命令**: `deepagents tool <name>`
- **测试场景**:
  - 基础工具链：ls, read_file, write_file, edit_file, delete_file
  - 错误处理：unknown tool, invalid JSON, file not found
  - 安全边界：path traversal, symlink escape
  - 状态管理：--state-file 写入与复用

### Module 2: Run 命令测试
#### 2a: Provider 与请求参数 (e2e_module2_run_provider.rs)
- **用例数**: 13 个
- **覆盖参数**: --provider, --mock-script, --model, --api-key, --tool-choice, --structured-output-*
- **测试场景**:
  - Mock/Mock2 provider 成功路径
  - OpenAI-compatible 协议测试
  - API key 不泄漏验证
  - Tool choice 语义测试

#### 2b: 错误分类与状态恢复 (e2e_module2_run_errors.rs)
- **用例数**: 13 个
- **覆盖参数**: --max-steps, --provider-timeout-ms, --state-file, --thread-id
- **测试场景**:
  - provider_timeout, max_steps_exceeded 错误
  - 成功/失败退出码
  - 状态文件创建与 resume
  - thread-id 显式与自动生成

### Module 3: Skill 命令族测试 (e2e_module3_skills.rs)
- **用例数**: 24 个
- **覆盖命令**: skill init/validate/list/install/status/versions/enable/disable/quarantine/remove/resolve/audit
- **测试场景**:
  - 技能包生命周期管理
  - 治理规则（quarantine/governance_blocked）
  - Resolve 选择与 skipped reasons
  - Audit 审计记录查询

### Module 4: Config 命令族测试 (e2e_module4_config.rs)
- **用例数**: 20 个
- **覆盖命令**: config list/get/set/unset/schema/doctor
- **测试场景**:
  - 作用域管理：workspace/global/effective
  - Secret redaction（密钥脱敏）
  - 类型转换：bool, int, string
  - 配置优先级验证

### Module 5: Memory 命令族测试
#### 5a: 生命周期命令 (e2e_module5_memory_lifecycle.rs)
- **用例数**: 20 个
- **覆盖命令**: memory put/remember/get/edit/pin/unpin/delete
- **测试场景**:
  - 完整生命周期：put -> get -> edit -> delete
  - 作用域：user/thread/workspace
  - 类型：semantic/procedural/episodic/pinned
  - Remember 默认行为（pinned=true, scope=user）

#### 5b: Query 与作用域隔离 (e2e_module5_memory_query.rs)
- **用例数**: 18 个
- **覆盖命令**: memory query, 作用域访问控制
- **测试场景**:
  - Query 过滤：prefix, tag, scope, type, pinned, status
  - Limit 限制
  - 跨用户/线程/工作区隔离
  - Store 自定义路径

### Module 6: 可观测性测试 (e2e_module6_observability.rs)
- **用例数**: 16 个
- **覆盖参数**: --events-jsonl, --audit-json, --stream-events, --prompt-cache-*
- **测试场景**:
  - Events JSONL 输出与验证
  - Audit 审计记录与 thread_id 对齐
  - Prompt cache 后端与 TTL 过期
  - Secret 脱敏验证

## 执行测试

### 前提条件

1. 确保 CLI 已编译：
```bash
cd /Users/dafengxu/Dev/rs-deepagents
cargo build --bin deepagents
```

2. 设置环境变量（如果需要）：
```bash
export CARGO_BIN_EXE_deepagents=/Users/dafengxu/Dev/rs-deepagents/target/debug/deepagents
```

### 运行所有测试

```bash
cd /Users/dafengxu/Downloads/deepclaw
cargo test --test e2e_*
```

### 运行单个模块测试

```bash
# Module 1: Tool 命令
cargo test --test e2e_module1_tool

# Module 2: Run 命令
cargo test --test e2e_module2_run_provider
cargo test --test e2e_module2_run_errors

# Module 3: Skill 命令
cargo test --test e2e_module3_skills

# Module 4: Config 命令
cargo test --test e2e_module4_config

# Module 5: Memory 命令
cargo test --test e2e_module5_memory_lifecycle
cargo test --test e2e_module5_memory_query

# Module 6: 可观测性
cargo test --test e2e_module6_observability
```

### 运行单个测试用例

```bash
# 运行特定测试
cargo test --test e2e_module1_tool test_tool_ls_success

# 运行包含某个模式的测试
cargo test --test e2e_module3_skills skill_enable
```

### 按测试分层执行

#### L0 冒烟层（PR 必跑）
```bash
cargo test --test e2e_module1_tool -- --test-threads=1 \
  test_tool_ls_success \
  test_tool_read_file_success \
  test_tool_write_file_success \
  test_run_mock_provider_success \
  test_config_set_success \
  test_config_get_exists \
  test_skill_install_default_registry
```

#### L1 主契约层（PR/主干）
```bash
# 包含安全边界、错误分类、治理规则等
cargo test --test e2e_module1_tool test_tool_path_traversal_blocked
cargo test --test e2e_module2_run_errors test_run_provider_timeout
cargo test --test e2e_module2_run_errors test_run_max_steps_exceeded
cargo test --test e2e_module3_skills test_skill_enable_governance_blocked
cargo test --test e2e_module5_memory_query test_memory_user_scope_isolation
```

#### L2 扩展层（夜间）
```bash
# 包含所有测试
cargo test --test e2e_*
```

## 测试用例命名规范

测试用例遵循以下命名模式：

```
test_<module>_<feature>_<scenario>
```

例如：
- `test_tool_ls_success`: tool 模块，ls 功能，成功场景
- `test_run_provider_timeout`: run 模块，provider 功能，超时场景
- `test_memory_put_scope_user`: memory 模块，put 功能，user scope 场景

## 断言规范

### 成功断言
```rust
assert_success(&status, &json.to_string(), &stderr);
assert_json_has_key(&json, "expected_key");
assert_json_key_eq(&json, "key", json!("expected_value"));
assert_json_key_contains(&json, "key", "substring");
```

### 失败断言
```rust
assert!(!status.success(), "Command should fail");
assert!(
    stderr.contains("error_keyword"),
    "Should report specific error"
);
```

### 文件断言
```rust
assert!(file_exists(&path), "File should exist");
let content = read_file_content(&path);
assert!(content.contains("expected"), "File should contain expected text");
```

## Fixture 使用指南

### Mock Script 格式
```json
{
  "steps": [
    {
      "call_id": "call_1",
      "response": {
        "final_text": "Response text"
      }
    }
  ]
}
```

### Skill 包结构
```
skill-name/
├── SKILL.md          # 技能元数据（YAML frontmatter + Markdown）
└── tools.json        # 工具定义（JSON Schema）
```

## 常见问题

### Q: 测试失败提示 "Failed to execute command"
A: 检查 CLI 二进制路径是否正确设置，确保 `CARGO_BIN_EXE_deepagents` 环境变量指向有效的二进制文件。

### Q: 测试超时
A: 某些测试可能需要等待网络请求或文件 I/O。检查 `--provider-timeout-ms` 参数设置。

### Q: 临时目录未清理
A: 测试使用 `DropGuard` 自动清理，但如果测试被中断，可能需要手动清理 `/tmp/deepagents_*` 目录。

## 测试覆盖率报告

生成覆盖率报告（需要安装 cargo-tarpaulin）：
```bash
cargo tarpaulin --test e2e_* --out Html
```

## 持续集成

在 CI 环境中执行测试：
```yaml
# .github/workflows/e2e-tests.yml
jobs:
  e2e-tests:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Build CLI
        run: cargo build --bin deepagents
      - name: Run E2E Tests
        run: cargo test --test e2e_*
        env:
          CARGO_BIN_EXE_deepagents: ./target/debug/deepagents
```

## 贡献指南

添加新测试用例时：
1. 遵循现有测试模式
2. 使用描述性的测试名称
3. 添加注释说明测试场景（如 `// TOOL-001: ls 工具成功执行`）
4. 确保测试独立，不依赖其他测试的状态
5. 使用临时目录，测试结束后自动清理

## 更新日志

- **2026-03-15**: 初始版本，包含 6 个模块共 140+ 个测试用例
  - Module 1: Tool 命令 (16 用例)
  - Module 2: Run 命令 (26 用例)
  - Module 3: Skill 命令 (24 用例)
  - Module 4: Config 命令 (20 用例)
  - Module 5: Memory 命令 (38 用例)
  - Module 6: 可观测性 (16 用例)
