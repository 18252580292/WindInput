# WindInput macOS

WindInput 输入法的 macOS 端工程：IMKit `.app` 壳，经 Unix Domain Socket 与跨平台
Rust 服务（`../wind_input/`）通信。渲染、定位、上屏决策都在服务侧，`.app` 负责
IMKit 接口、原生浮层呈现与按键合成。

## 快速开始

```bash
# 1. 单测（协议帧 roundtrip + 响应路由）
swift test

# 2. 构建并安装 Rust 服务（另一终端）
../scripts/mac/dev.sh m2 pm2

# 3. Smoke：连 bridge.sock 发 KeyEvent + 订阅 push 10 秒
swift run wind-smoke
```

完整构建 / 安装 / 打包走 `../scripts/mac/dev.sh`（命令面对齐 Windows 的
`scripts/dev.ps1`），`-h` 看命令表。

## 微信里的输入源切换

微信等沙盒应用会缓存一份系统输入源表。如果它在安装清风前已生成缓存，
系统快捷键切换列表可能显示清风，但在该应用中按标识查找时仍取不到。
安装脚本会在重新注册输入源前刷新当前用户的输入源缓存。

已安装的版本可以运行 `../scripts/mac/dev.sh repair-input-sources` 刷新缓存并重新注册。
如果微信仍未重新加载输入源列表，退出并重新打开微信，再用 `Control + 空格` 测试。

## 输入延迟采样

在 Instruments 的 signpost 轨道中筛选子系统 `to.feng.inputmethod.WindInput`、
类别 `input-timing`。记录切到文本框后的第一键、连续输入与翻页。
`Key down` 覆盖按键回调，`Key IPC` 和 `Caret query` 分开显示服务往返与光标查询，
`Candidate bitmap` 和 `Present candidate` 显示位图准备与 AppKit 更新。首显取第一键
开始到候选窗更新结束的间隔，可分别统计各宿主的中位数和 P95。
采样仅记录阶段时间。服务进程还可用 `RUST_LOG=wind_candidate_timing=debug` 查看
候选位图的排版和光栅化耗时及尺寸。

## 文档

- `AGENTS.md` — 目录结构 / 协议同步铁律 / 与 Windows 的功能差距 / 变体共存
- `../AGENTS.md` — 仓库地图、crate 索引、跨组件硬约定
- `../scripts/mac/dev.sh` — 头部注释即构建/部署/变体的权威说明
