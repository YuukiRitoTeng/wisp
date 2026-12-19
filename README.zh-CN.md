# Wisp 简体中文版

基于 [SumirSeth/wisp](https://github.com/SumirSeth/wisp) 的独立 Fork。保留原项目的 Rust 实现、界面布局、默认快捷键、配置格式及功能。

主要设置、首次运行引导、搜索界面、操作菜单、通知区域及快捷面板已进行简体中文本地化。命令关键词（例如 `wifi`、`vol`、`time`）、配置键、应用名与第三方内容保持原样。部分底层错误与动态系统内容仍可能显示英文。

更新检查指向本 Fork 的 Releases，避免上游英文版自动覆盖本地化版本。上游变更通过 Git 合并，不能直接用上游安装包覆盖。

## 构建

在 Windows 上安装项目指定的 Rust 工具链后，执行 `cargo build --release --workspace`。也可从本仓库 Actions 的 Chinese build 工作流下载构建产物。

本 Fork 产物没有使用上游的代码签名证书。
