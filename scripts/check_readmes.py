"""校验项目内每个手写目录都有 README.md，且 README 符合其目录类型的标准章节。

规则来源：AGENTS.md「目录 README 规范」与 docs/README.md「目录 README 标准模板」。

用法：
    python -B scripts/check_readmes.py          # 检查整个项目
    python -B scripts/check_readmes.py docs     # 只检查指定相对目录及其子目录

退出码：0 = 全部通过；1 = 有缺失或不符合标准；2 = 脚本或参数错误。
"""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

# 完全豁免的相对目录/前缀（不是手写源码，或由上游/工具生成）
EXEMPT_EXACT = {
    ".git",
    ".github",
    "node_modules",
    "target",
    "dist",
    "user-data",
    "project-development",
    "src-tauri/gen",
    "src-tauri/icons",
}
EXEMPT_PREFIXES = ("third_party/",)

# 目录相对路径 -> 期望 README 类型
EXPECTED_TYPES = {
    ".": "root",
    "assets": "asset-config",
    "crates": "crate",
    "crates/core": "crate",
    "crates/core/src": "rust-module",
    "docs": "docs",
    "docs/baseline": "docs",
    "docs/changes": "docs",
    "docs/handoffs": "docs",
    "docs/incidents": "docs",
    "docs/proposals": "docs",
    "scripts": "asset-config",
    "src": "frontend-dir",
    "src/components": "frontend-dir",
    "src/hooks": "frontend-dir",
    "src/types": "frontend-dir",
    "src/utils": "frontend-dir",
    "src-tauri": "rust-module",
    "src-tauri/capabilities": "asset-config",
    "src-tauri/src": "rust-module",
    "src-tauri/src/commands": "rust-module",
    "src-tauri/src/storage": "rust-module",
    "src-tauri/src/window": "rust-module",
    "tests": "test",
    "third_party": "vendor",
}

# 每种目录类型 README 必须具备的二级标题（## ...）
TYPE_SECTIONS = {
    "root": ["项目简介", "快速开始", "目录结构", "开发规范与文档", "许可证"],
    "docs": ["用途与范围", "写作与命名规则", "当前索引"],
    "crate": ["Crate 定位", "职责边界", "公开模块", "验证命令"],
    "rust-module": ["模块职责", "文件与子模块", "接口与数据流", "错误处理与边界"],
    "frontend-dir": ["目录职责", "内容清单", "依赖与约定"],
    "asset-config": ["用途", "清单", "使用与维护约定"],
    "test": ["测试范围", "运行方式", "新增约定"],
    "vendor": ["参考项目清单", "许可证与引用红线", "更新方式"],
}

TYPE_TAG = re.compile(r"<!--\s*readme-type:\s*([a-z-]+)\s*-->")
H2 = re.compile(r"^##\s+(.+?)\s*$", re.MULTILINE)


def is_exempt(rel: str, is_dir: bool = False) -> bool:
    """某路径是否豁免。目录按整棵子树剪枝；文件仅按自身判断。"""
    if rel in EXEMPT_EXACT:
        return True
    parts = Path(rel).parts
    if any(part in {"node_modules", "target", "dist", "__pycache__"} for part in parts):
        return True
    if any(rel.startswith(prefix) for prefix in EXEMPT_PREFIXES):
        return True
    return False


def iter_dirs(root: Path):
    """自顶向下遍历 root 下的目录，遇到豁免目录直接剪枝不再深入；产出相对路径（含 '.'）。"""
    yield "."
    stack = [root]
    while stack:
        current = stack.pop()
        for child in sorted(current.iterdir()):
            if not child.is_dir():
                continue
            rel = child.relative_to(root).as_posix()
            if is_exempt(rel, is_dir=True):
                continue
            yield rel
            stack.append(child)


def run(scope: str | None) -> int:
    errors: list[str] = []

    # 1) 所有预期目录必须存在且预期分类覆盖实际手写目录
    actual_dirs = sorted(iter_dirs(ROOT))

    for rel in sorted(set(actual_dirs) | set(EXPECTED_TYPES)):
        if scope and not (rel == scope or rel.startswith(scope + "/")):
            continue
        expected = EXPECTED_TYPES.get(rel)
        if expected is None:
            errors.append(f"[缺少分类] 目录 {rel!r} 未在 EXPECTED_TYPES 登记类型")
            continue
        if not (ROOT / rel).is_dir():
            errors.append(f"[缺少目录] {rel!r} 已登记但不存在")
            continue
        readme = ROOT / rel / "README.md"
        if not readme.is_file():
            errors.append(f"[缺少 README] {rel}/README.md")
            continue
        text = readme.read_text(encoding="utf-8")
        m = TYPE_TAG.search(text)
        if not m:
            errors.append(f"[缺少类型标记] {rel}/README.md 需包含 <!-- readme-type: {expected} -->")
            continue
        declared = m.group(1)
        if declared != expected:
            errors.append(f"[类型不符] {rel}/README.md 声明 {declared!r}，期望 {expected!r}")
            continue
        headings = {h.strip() for h in H2.findall(text)}
        missing = [s for s in TYPE_SECTIONS[expected] if s not in headings]
        if missing:
            errors.append(f"[章节缺失] {rel}/README.md ({expected}) 缺少章节: {', '.join(missing)}")

    if errors:
        for e in errors:
            print(e)
        print(f"FAILED: {len(errors)} issue(s)")
        return 1
    checked = len([d for d in actual_dirs if not scope or d == scope or d.startswith(scope + "/")])
    print(f"OK: {checked} directorie(s) have type-valid README.md")
    return 0


if __name__ == "__main__":
    arg = sys.argv[1] if len(sys.argv) > 1 else None
    if arg is not None and (arg.startswith("/") or ".." in Path(arg).parts):
        print("scope must be a project-relative directory", file=sys.stderr)
        raise SystemExit(2)
    raise SystemExit(run(arg))
