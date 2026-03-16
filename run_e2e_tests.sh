#!/bin/bash
# DeepAgents CLI E2E 测试执行脚本

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLI_BINARY="${SCRIPT_DIR}/deepagents-cli"
TESTS_DIR="${SCRIPT_DIR}/tests"

echo "=========================================="
echo "DeepAgents CLI E2E 测试执行"
echo "=========================================="
echo "CLI Binary: ${CLI_BINARY}"
echo "Tests Dir: ${TESTS_DIR}"
echo ""

# 检查 binary 是否存在
if [ ! -f "${CLI_BINARY}" ]; then
    echo "❌ 错误：CLI binary 不存在：${CLI_BINARY}"
    echo "请先编译 CLI: cargo build --bin deepagents"
    exit 1
fi

# 设置环境变量
export CARGO_BIN_EXE_deepagents="${CLI_BINARY}"

cd "${TESTS_DIR}"

# 测试分层执行
echo "=========================================="
echo "L0: 冒烟测试 (PR 必跑)"
echo "=========================================="
echo ""

echo "执行 Module 1: Tool 命令测试..."
cargo test --test e2e_module1_tool -- --test-threads=1

echo ""
echo "执行 Module 4: Config 命令测试..."
cargo test --test e2e_module4_config -- --test-threads=1

echo ""
echo "=========================================="
echo "L1: 主契约测试 (PR/主干)"
echo "=========================================="
echo ""

echo "执行 Module 2a: Run Provider 参数测试..."
cargo test --test e2e_module2_run_provider -- --test-threads=1

echo "执行 Module 2b: Run 错误分类与状态恢复..."
cargo test --test e2e_module2_run_errors -- --test-threads=1

echo "执行 Module 3: Skill 命令族测试..."
cargo test --test e2e_module3_skills -- --test-threads=1

echo ""
echo "=========================================="
echo "L2: 扩展测试 (夜间)"
echo "=========================================="
echo ""

echo "执行 Module 5a: Memory 生命周期测试..."
cargo test --test e2e_module5_memory_lifecycle -- --test-threads=1

echo "执行 Module 5b: Memory Query 与隔离测试..."
cargo test --test e2e_module5_memory_query -- --test-threads=1

echo "执行 Module 6: 可观测性测试..."
cargo test --test e2e_module6_observability -- --test-threads=1

echo ""
echo "执行 Module 7: 补充测试..."
cargo test --test e2e_module7_supplemental -- --test-threads=1

echo ""
echo "=========================================="
echo "✅ 所有测试执行完成！"
echo "=========================================="
