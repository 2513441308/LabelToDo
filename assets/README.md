<!-- readme-type: asset-config -->
# assets — 设计与图标源素材

## 用途

存放应用图标、品牌标识等源素材（非构建产物）。由源素材生成的各尺寸平台图标输出到 `src-tauri/icons/`，源码目录只保留源文件。

## 清单

| 文件 | 说明 | 版权/来源 |
|---|---|---|
| `icon-source.png` | 512×512 主图标源图（蓝底圆角 + 白色勾选符号，通过脚本生成的原创几何图形） | 本项目原创生成，随项目按 Apache-2.0 授权 |

## 使用与维护约定

- 替换图标源图后运行以下命令重新生成 Tauri 全套图标（生成后会刷新 `src-tauri/icons/` 下的 PNG/ICO/ICNS）：
  ```bash
  pnpm exec tauri icon assets/icon-source.png
  ```
- 源图尺寸建议 1024×1024 或 512×512 正方形、透明或实心圆角背景；避免使用与现有商业软件近似的商标图形。
- 第三方字体、插画、音频素材不得放入本目录，除非已在 `THIRD_PARTY_NOTICES.md` 登记来源与授权许可。
