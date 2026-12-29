<!-- readme-type: asset-config -->
# scripts — 项目辅助脚本

## 用途

存放不依赖第三方 Python 包（仅用 Python 标准库）的项目维护与自动检查脚本，供开发者本地运行及后续 CI 门禁使用。

## 清单

| 文件 | 功能 |
|---|---|
| `check_readmes.py` | 校验每个项目自有手写目录都有 `README.md`、正确的 `<!-- readme-type: ... -->` 类型标记和该类型全部必需 `##` 章节；同时校验 `docs/proposals` 的四类状态目录固定、草案必须位于 `<状态>/<专项>/`、主稿与旧稿文件命名规则 |

## 使用与维护约定

1. 运行目录 README 检查（无需安装依赖，Python 3.10+）：
   ```bash
   python -B scripts/check_readmes.py          # 检查整个项目
   python -B scripts/check_readmes.py docs     # 只检查指定子目录范围
   ```
   退出码：`0` 通过、`1` 存在缺失或格式不符、`2` 参数错误。
2. 新增/移动/删除目录时：必须同步更新 `scripts/check_readmes.py` 里的 `EXPECTED_TYPES`（必要时更新豁免名单 `EXEMPT_EXACT` / `EXEMPT_PREFIXES`）与根目录或上级 README，保持脚本与实际目录结构一致。
3. 脚本只做确定性静态检查，不修改业务文件、不联网、不写 `user-data/`；脚本编写须使用 UTF-8 无 BOM。
