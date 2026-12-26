<div align="center">

<img src="assets/ocrd.svg" width="108" height="108" alt="ocrd icon">

<h1>ocrd</h1>

<p><strong>极简、极速的 Windows 原生划词翻译与离线文字识别工具</strong></p>

<p>
  纯 Rust 编写 · 直调系统原生接口 · 零 WebView / Electron / Tauri · 0.4 MB 常驻内存
</p>

<p>
  <img src="https://img.shields.io/badge/version-0.4.0-4F63EA?style=flat-square" alt="version 0.4.0">
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D4?style=flat-square" alt="Windows">
  <img src="https://img.shields.io/badge/language-Rust%202024-DEA584?style=flat-square" alt="Rust">
  <img src="https://img.shields.io/badge/resident%20RAM-0.4%20MB-16A34A?style=flat-square" alt="0.4 MB RAM">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue?style=flat-square" alt="GPL-3.0"></a>
</p>

<p>
  <a href="#特性亮点">特性亮点</a> ·
  <a href="#性能实测">性能实测</a> ·
  <a href="#快速上手">快速上手</a> ·
  <a href="#内置服务与插件">服务与插件</a> ·
  <a href="#离线识别引擎">离线 OCR</a> ·
  <a href="#外部调用接口">外部 API</a> ·
  <a href="#架构与编译">架构与编译</a>
</p>

</div>

---

## 简介

**ocrd** 是一款以原生性能与克制体验为核心打造的 Windows 划词翻译、截图翻译与离线文字识别（OCR）工具。灵感源自 [pot-desktop](https://github.com/pot-app/pot-desktop)，采用纯 Rust 从零重新实现——界面完全基于系统原生图形与排版接口自绘，不含 WebView、Electron 或 Tauri，同时兼容原版 `.potext` 插件、本地 HTTP 接口与配置/历史一键迁移。

---

## 特性亮点

- **极致轻量，用完即还** — 常驻后台仅 **0.4 MB** 专用工作集，无动画与加载时 CPU 为 0%；弹窗、设置与离线 OCR 拆分为独立短生命周期进程，关闭或识别完成即归还全部内存。
- **毫秒响应，144 Hz 丝滑** — 快捷键触发约 50 ms 可见、待命复用约 **20 ms**；自研增量瓦片差分渲染，每帧仅向显卡提交变化的像素，175% 缩放下弹窗每帧通常仅 **0.2 ms**。
- **开箱即用的离线 OCR** — 内置量化后的 **PP-OCRv6 small** 模型（纯 Rust + RTen 推理），断网即可精准识字；支持按需下载大模型，低内存异常中断时自动降级到 Windows 系统 OCR。
- **45+ 内置服务与 AI 生态** — 声明式 JSON 服务引擎覆盖主流免费/API 翻译、词典与 OCR；内置 16 家 OpenAI 兼容 AI 厂商预设，支持流式输出与推理模型思考过程自动剥离。
- **安全沙箱与隐私保护** — 密钥由 Windows DPAPI 绑定当前账户加密；原生 `.potext` 插件受文件系统与 SQLite 沙箱限制，外部命令执行默认关闭需显式授权；划词优先 UIA（自动跳过密码框）且不污染 `Win+V` 剪贴板历史。
- **无缝生态兼容** — 支持拖入安装原版 `.potext` 插件、一键迁移原版 Pot 配置与翻译历史，兼容 `127.0.0.1:60828` 本地 HTTP 调用。

---

## 性能实测

以下数据来自 Windows 11（1920×1080，144 Hz，不含网络等待；175% 缩放使用同等级优化开发版模拟，程序更新后首次弹出约 170 ms）：

| 运行状态 | 专用工作集 | 提交内存 | 峰值提交 |
| --- | ---: | ---: | ---: |
| 常驻后台（`ocrd.exe`） | **0.4 MB** | 1.5 MB | — |
| 翻译弹窗（175% 缩放，5 个服务） | **5.0 MB** | 6.9 MB | 约 9 MB |
| 弹窗关闭后待命（2 分钟） | **0.2 MB** | 5～9 MB | — |
| 设置窗口（175% 缩放，切换全部页面） | **5.4 MB** | 7.1 MB | 约 11 MB |
| 设置窗口最小化 | **0.2 MB** | 7.2 MB | — |
| 离线识别小块截图（约 0.1 s 后退出） | — | — | 50～67 MB |
| 离线识别聊天窗口（27 行，约 0.4 s 后退出） | — | — | 约 70 MB |
| 离线识别整屏文字（76 行，3～4 s 后退出） | — | — | 约 100 MB |

> [!TIP]
> **低延迟设计细节**
> - **关闭即中断，待命保连接**：弹窗关闭时，所有在途请求、插件及其子进程会立刻中断；随后释放几乎全部工作集待命 2 分钟以保留 TLS/HTTP 连接，让下一次翻译免去握手耗时（可在 `设置 → 常规 → 关闭后待命两分钟` 中关闭）。
> - **提前建连**：打开输入框或启动截图翻译时，后台仅对已启用服务提前建立连接，不发送任何文本。
> - **本机诊断**：可在 `设置 → 关于 → 诊断信息` 随时查看本机实测内存、上次弹窗峰值与帧时间。（注：MacType 等全局注入工具自身占用的内存需另计。）

---

## 快速上手

1. 从 [Releases](https://github.com/ZBound/OCRD/releases) 下载压缩包并解压，运行 **`ocrd.exe`** 出现托盘图标即可使用（首次触发快捷键前不会发起任何联网请求）。
2. **无缝升级**：直接运行新目录中的 `ocrd.exe`，它会自动通知旧版退出并接管配置。若从 `0.3.2` 及更早的 `Pot Native` 升级，配置目录会自动从 `%APPDATA%\pot-native` 迁移为 `%APPDATA%\ocrd`。
3. **从原版 Pot 迁移**：打开 `设置 → 关于 → 从原版 Pot 迁移`，自动导入服务配置、密钥、快捷键与翻译历史。

### 默认快捷键

| 功能 | 默认快捷键 | 说明 |
| --- | :---: | --- |
| 划词翻译 | `Alt+Q` | 未选中文字时自动打开输入框 |
| 输入翻译 | `Alt+Shift+Q` | 直接键入或粘贴文本翻译 |
| 截图翻译 | `Alt+Shift+S` | 框选或单击窗口识别并翻译 |
| 截图取字 | `Alt+Shift+O` | 框选或单击窗口提取纯文本 |

### 常用交互

- **无干扰浮窗**：弹窗默认不抢占焦点，按 `Esc` 或点击外部即可关闭，点击图钉可置顶固定。
- **一键回填**：翻译结果支持一键替换当前软件中的原文。
- **自适应与滚动**：弹窗高度支持跟随内容或固定高度（`设置 → 常规 → 弹窗高度`），支持拖动下边缘拉伸与 `PgUp` / `PgDn` 翻页。
- **精准截图**：截图时单击即可自动识别窗口区域，拖动自由框选，按住 `Space` 平移选框，右键或 `Esc` 取消。

---

## 内置服务与插件

| 类别 | 内置支持 |
| --- | --- |
| **免密钥翻译 / 词典** | 微软翻译、谷歌翻译、有道词典、Yandex、腾讯交互翻译、Lingva、Ollama（本机） |
| **API 翻译 / 识别** | Gemini、DeepL、DeepLX、百度、腾讯、阿里、火山、彩云、小牛、有道、讯飞、SimpleTex |
| **AI 翻译 & AI 视觉识别** | 兼容所有 OpenAI 接口；内置 DeepSeek、硅基流动、通义千问、智谱、Kimi、火山方舟、OpenAI、OpenRouter 等 16 家厂商地址，支持自动拉取模型列表与自定义接口 |
| **生词本** | Anki、欧路词典 |
| **插件扩展** | 拖入设置窗口即可安装：一份 `plugin.json` 即可接入任意 HTTP 接口或本地脚本程序，同时兼容原版 `.potext` 插件（原版插件隔离于自身目录，调用本机程序需在设置中单独放行；详见 [`docs/plugins.md`](docs/plugins.md)） |

> 密钥使用 Windows DPAPI 加密存储，仅当前 Windows 账户可解密；导出备份时密钥以明文写入以便跨机恢复，请妥善保管备份文件。

---

## 离线识别引擎

| 引擎 | 依赖 | 特点 |
| --- | --- | --- |
| **PaddleOCR（PP-OCRv6 small）** | 内置自带 | **默认引擎**。支持中、英、日及多数拉丁语系，速度与精度均衡 |
| **PaddleOCR 大模型（PP-OCRv6 medium）** | 设置内下载 139 MB | 照片与手写体更准，屏幕文字差异极小；耗时约 4 倍，峰值 110～230 MB |
| **Windows 系统 OCR** | 无需额外组件 | 极速，支持系统已安装语言包；小字与模糊图准确率偏低 |
| **本地视觉大模型** | Ollama / LM Studio + 独立显卡 | 支持 GLM-OCR、DeepSeek-OCR、PaddleOCR-VL、Qwen-VL 等，擅长手写、公式与表格 |
| **Umi-OCR** | 运行中的 Umi-OCR | 复用其已选引擎与语言配置 |
| **RapidOCR-json / PaddleOCR-json** | 对应可执行程序 | 按需启动，识别完毕立即退出 |
| **Tesseract** | 本地安装 Tesseract | 支持 100+ 语言 |
| **自定义命令行 OCR** | 任意 CLI 程序 | 自定义命令与参数，`{image}` 自动替换为截图路径 |
| **二维码识别** | 内置自带 | 离线秒解二维码内容 |

---

## 外部调用接口

默认监听本机环回地址 `127.0.0.1:60828`（拒绝携带 `Origin` 或非本机 `Host` 的浏览器跨域/DNS Rebinding 请求），路由与原版 Pot 保持兼容，可直接对接 SnipDo、PopClip 替代工具或自定义脚本：

```powershell
Invoke-RestMethod http://127.0.0.1:60828/translate -Method Post -Body 'Hello, world!'
```

| 路径 | 动作 |
| --- | --- |
| `POST /` 或 `POST /translate` | 翻译请求体中的文本 |
| `GET /selection_translate` | 触发划词翻译 |
| `GET /input_translate` | 打开输入翻译 |
| `GET /ocr_translate` | 触发截图翻译 |
| `GET /ocr_recognize` | 触发截图取字 |
| `GET /config` | 打开设置窗口 |

---

## 架构与编译

### 三进程分工与目录结构

- **`ocrd.exe`** — 唯一常驻进程：全局快捷键、托盘菜单、剪贴板监听与单线程 `WSAAsyncSelect` 本地 HTTP 服务。
- **`ocrd-ui.exe`** — 短生命周期界面进程：自研原生即时模式 UI，承载翻译弹窗、截图选区与设置窗口。
- **`ocrd-ocr.exe`** — 一次性识别进程：完成单次离线推理即退出，与主界面隔离，崩溃/OOM 不影响 UI 并自动回退系统 OCR。

```text
├── apps/
│   ├── daemon/       ocrd.exe：常驻后台（快捷键、托盘、剪贴板监听、本地 HTTP 接口）
│   ├── ui/           ocrd-ui.exe：自研原生 UI（弹窗、截图选区、设置与历史）
│   └── ocr/          ocrd-ocr.exe：独立离线 OCR 进程
├── crates/
│   ├── core/         平台无关 Sans-IO 核心（配置、服务 DSL 引擎、会话状态机、插件包、i18n）
│   ├── store/        历史记录存储（直连系统 winsqlite3.dll / libsqlite3）
│   ├── script/       QuickJS 插件引擎（沙箱化兼容原版 .potext）
│   ├── ocr/          纯 Rust 离线文字检测、文本行补全与识别引擎
│   ├── win/          Windows 平台适配（异步 WinHTTP、取词、剪贴板、截图、语音、DPAPI）
│   └── windows/      裁剪后的 Win32 绑定子集（由 tools/slice_windows.py 生成）
├── providers/        45+ 内置服务声明式 JSON 描述
├── models/           内置 PP-OCRv6 small 离线模型与词表
├── assets/           应用图标与资源生成脚本
└── docs/             插件开发文档与示例
```

> 核心逻辑（`core`、`store`、`script`、`ocr`）均与平台解耦。移植到 macOS / Linux 只需实现 [`crates/core/src/ports.rs`](crates/core/src/ports.rs) 定义的平台接口并编写对应原生界面。

### 从源码编译

环境要求：[Rust](https://rustup.rs) 1.95+ 以及 Visual Studio C++ 生成工具。

```powershell
powershell -ExecutionPolicy Bypass -File tools\package.ps1
```

打包完成后，发行压缩包与源码包均输出至 `dist/` 目录；编译机器内存紧张时可附加 `-Jobs 1`。

---

<details>
<summary><strong>与原版 pot-desktop 的主要差异</strong></summary>

- 移除了已失效或不稳定的服务（必应翻译与词典、免费版 DeepL、剑桥词典、内置 ECDICT；ECDICT 可通过插件安装）。
- 朗读直接使用 Windows 系统语音，不包含 Edge TTS，不支持朗读类插件。
- 界面内置简体中文与英文。
- 代理支持 HTTP，不支持 SOCKS。
- 备份支持本地文件与 WebDAV，不含阿里云盘。
- 不内置自动更新检查。

</details>

---

## 致谢与许可证

- 感谢 [pot-app/pot-desktop](https://github.com/pot-app/pot-desktop) 带来的功能范式、插件规范与服务生态设计。
- 本项目遵循 **[GPL-3.0](LICENSE)** 协议开源；第三方组件及各自许可证清单见 **[THIRD-PARTY.md](THIRD-PARTY.md)**。
