#!/bin/bash
# 快速测试：仅 L0 冒烟层

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLI_BINARY="${SCRIPT_DIR}/deepagents-cli"
TESTS_DIR="${SCRIPT_DIR}/tests"

echo "=========================================="
echo "DeepAgents CLI E2E 测试 - L0 冒烟层"
echo "=========================================="
echo "CLI Binary: ${CLI_BINARY}"
echo ""

# 检查 binary 是否存在
if [ ! -f "${CLI_BINARY}" ]; then
    echo "❌ 错误：CLI binary 不存在：${CLI_BINARY}"
    exit 1
fi

export CARGO_BIN_EXE_deepagents="${CLI_BINARY}"
cd "${TESTS_DIR}"

echo ""
echo "执行 Module 1: Tool 命令测试（16 用例）..."
echo ""
cargo test --test e2e_module1_tool -- --test-threads=4 --nocapture

echo ""
echo "=========================================="
echo "✅ L0 冒烟测试完成！"
echo "=========================================="
