<div align="center">

<img src="assets/ocrd.svg" width="96" height="96" alt="ocrd">

<h1>ocrd</h1>

<p>轻量、原生的 Windows 划词翻译与离线文字识别工具</p>

<p>
  <img src="https://img.shields.io/badge/Windows-10%2F11-0078D4?style=flat-square" alt="Windows">
  <img src="https://img.shields.io/badge/Rust-2024-DEA584?style=flat-square" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-4F63EA?style=flat-square" alt="GPL-3.0"></a>
</p>

</div>

---

**ocrd** 使用纯 Rust 编写，界面与网络均直接调用 Windows 原生系统接口，不包含 WebView、Electron 或 Tauri。

## 特性

- **原生轻量**：常驻进程仅维护快捷键、托盘与本地接口；弹窗、设置与离线识别均运行在按需启停的独立进程中，用完即释放内存。
- **离线识字**：内置 PP-OCRv6 离线文字识别与二维码识别，支持按需下载高精度模型，异常时自动回退至 Windows 系统 OCR。
- **多引擎翻译**：内置常见免费翻译、词典与主流云端 API，全面兼容 OpenAI 接口（支持流式输出与模型列表拉取），支持 Anki 与欧路生词本。
- **插件扩展**：通过单一 `plugin.json` 即可接入自定义 HTTP 服务或本地命令行程序，同时兼容 `.potext` 插件（提供目录与数据库访问隔离）。
- **隐私友好**：API 密钥使用 Windows DPAPI 绑定当前账户加密；本地调用接口拒绝浏览器跨域请求；划词优先使用系统 UIA，不污染剪贴板历史。

## 使用

从 [Releases](https://github.com/ZBound/OCRD/releases) 下载并解压，运行 `ocrd.exe` 即可使用。可在 `设置 → 关于` 中检查并在软件内更新（支持切换手动/自动检查），也支持一键导入 Pot 的配置与历史。

| 操作 | 默认快捷键 |
| --- | :---: |
| 划词翻译（无选区时打开输入框） | `Alt+Q` |
| 输入翻译 | `Alt+Shift+Q` |
| 截图翻译 | `Alt+Shift+S` |
| 截图取字 | `Alt+Shift+O` |

- 翻译弹窗默认不抢占焦点，按 `Esc` 或点击外部关闭，可通过图钉置顶，支持译文一键替换原文。
- 截图模式支持单击自动识别窗口或拖拽框选，按住 `Space` 平移选框，右键或 `Esc` 取消。

## 服务与引擎

- **翻译与词典**：微软翻译、谷歌翻译、有道词典、Yandex、腾讯交互翻译、Lingva、Ollama，以及 Gemini、DeepL、DeepLX、百度、腾讯、阿里、火山、彩云、小牛、有道、讯飞等；支持任意 OpenAI 兼容接口（内置 DeepSeek、通义千问、智谱、Kimi、硅基流动、OpenAI、OpenRouter 等厂商预设）。
- **文字识别**：内置 PP-OCRv6（small / 可选下载 medium）、Windows 系统 OCR、本地视觉大模型（Ollama / LM Studio）、Umi-OCR、RapidOCR-json、PaddleOCR-json、Tesseract、自定义命令行 OCR、二维码识别，以及百度/腾讯/火山/讯飞/SimpleTex/OpenAI 视觉 API。
- **生词本与插件**：支持 Anki、欧路词典；将插件包拖入设置窗口即可安装，编写说明见 [`docs/plugins.md`](docs/plugins.md)。

> 密钥在本地加密存储；导出的备份文件（本地文件或 WebDAV）包含明文密钥以便跨机恢复，请妥善保管。

## 外部调用

默认监听 `127.0.0.1:60828`（仅接受本机非浏览器请求），方便与外部效率工具联动：

```powershell
Invoke-RestMethod http://127.0.0.1:60828/translate -Method Post -Body 'Hello, world!'
```

支持路由：`/`、`/translate`、`/selection_translate`、`/input_translate`、`/ocr_translate`、`/ocr_recognize`、`/config`。

## 从源码编译

需要 [Rust](https://rustup.rs) 1.95+ 与 Visual Studio C++ 生成工具：

```powershell
powershell -ExecutionPolicy Bypass -File tools\package.ps1
```

产物输出至 `dist/` 目录（内存紧张时可附加 `-Jobs 1`）。

项目采用三进程与核心解耦架构：`apps/daemon`（`ocrd.exe` 常驻调度）、`apps/ui`（`ocrd-ui.exe` 原生界面）、`apps/ocr`（`ocrd-ocr.exe` 独立推理）；`crates/core`、`store`、`script`、`ocr` 为平台无关层，移植至其他平台只需实现 [`crates/core/src/ports.rs`](crates/core/src/ports.rs) 与对应界面层。

## 致谢与许可证

兼容 `.potext` 插件规范与 Pot 配置导入，感谢 [pot-app/pot-desktop](https://github.com/pot-app/pot-desktop) 社区的生态贡献。

本项目基于 **[GPL-3.0](LICENSE)** 协议开源，第三方组件与许可证说明见 **[THIRD-PARTY.md](THIRD-PARTY.md)**。
