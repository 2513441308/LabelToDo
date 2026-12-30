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
    "docs/proposals/01-待评审": "docs",
    "docs/proposals/02-部分实施": "docs",
    "docs/proposals/03-待验证": "docs",
    "docs/proposals/03-待验证/mvp": "docs",
    "docs/proposals/03-待验证/mvp/废弃与旧版": "docs",
    "docs/proposals/04-已实施": "docs",
    "docs/proposals/04-已实施/settings": "docs",
    "docs/proposals/04-已实施/task-label-motion": "docs",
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

    # 2) docs/proposals 组织规则：状态目录固定、正文必须放在 <状态>/<专项>/ 下、日期命名
    proposals_root = ROOT / "docs" / "proposals"
    if proposals_root.is_dir():
        status_dirs = {p.name for p in proposals_root.iterdir() if p.is_dir()}
        allowed_status = {"01-待评审", "02-部分实施", "03-待验证", "04-已实施"}
        for name in sorted(status_dirs - allowed_status):
            if scope is None or f"docs/proposals/{name}".startswith(scope):
                errors.append(f"[草案状态目录] docs/proposals/{name} 不在固定四类状态中: {', '.join(sorted(allowed_status))}")
        name_re = re.compile(r"^\d{4}-\d{2}-\d{2}-.+\.md$")
        archive_names = {"README.md"}
        for md in sorted(proposals_root.rglob("*.md")):
            rel = md.relative_to(ROOT).as_posix()
            if scope and not rel.startswith(scope + "/") and rel != scope:
                continue
            parts = md.relative_to(proposals_root).parts
            if md.name == "README.md":
                continue
            if len(parts) == 1:
                errors.append(f"[草案位置] {rel} 必须放在 docs/proposals/<状态>/<专项>/ 下，不能直接平铺")
                continue
            if parts[0] not in allowed_status:
                continue  # 已在上面报告状态目录错误
            if len(parts) == 2:
                errors.append(f"[草案位置] {rel} 必须放在 docs/proposals/<状态>/<专项>/ 下，不能直接放在状态目录根")
                continue
            in_archive = len(parts) >= 4 and parts[2] == "废弃与旧版"
            if in_archive:
                if not name_re.match(md.name) and not md.name.endswith("-废弃.md"):
                    errors.append(f"[草案命名] {rel} 旧稿/废弃稿命名应为 YYYY-MM-DD-<主题>[-v<版本>|-废弃].md")
            elif not name_re.match(md.name):
                errors.append(f"[草案命名] {rel} 主稿命名应为 YYYY-MM-DD-<中文主题>.md（版本写在标题内，不用版本号文件名）")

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
