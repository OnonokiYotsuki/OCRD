# 给 ocrd 写插件

这份文档写给写插件的人，也可以整份交给 AI。最省事的提示词：

> 照附件《给 ocrd 写插件》写一个插件：〔要接的服务、它的接口文档或示例请求、要填哪些设置〕。能用“声明式”就不要用“程序”。只输出文件内容，最后给出用 `ocrd-ui.exe plugin` 测试的命令。

## 选哪一种

| 种类 | 文件 | 适合 | 每次调用的额外开销 |
| --- | --- | --- | --- |
| **声明式**（首选） | 一个 `plugin.json` | 任何 HTTP 接口：翻译、AI、文字识别、生词本 | 几乎没有 |
| **程序** | `plugin.json` 加任意语言写的程序 | 本机工具、现成的 exe、需要算法或读写文件 | 启动进程：小的 exe 约 15 毫秒，Python 约 100 毫秒、6 MB |
| **`.potext` 插件** | `info.json` 加 `main.js` | 兼容已有的 `.potext` 插件，直接安装 | 约 3 毫秒、0.4 MB |

三种都能做翻译（`translate`）、文字识别（`recognize`）和生词本（`collect`）。朗读不能用插件，ocrd 用系统语音。

声明式插件由 ocrd 的原生代码直接执行，没有脚本引擎，也不多开进程，内置的四十多个服务全是这样写的。需要常驻加载大模型时，让模型自己开一个本地 HTTP 服务，再用声明式插件去连它，不要每次启动程序重新加载。

`.potext` 插件每次要启动 JavaScript 引擎，多花约 3 毫秒和 0.4 MB，其实不慢。新插件仍然建议用声明式：文件短，写错了能检查出来，流式输出、密钥加密和多语言名称都是现成的。

## 五分钟上手

建一个文件夹，放进 `plugin.json`：

```json
{
  "id": "my-translator",
  "name": "我的翻译",
  "fields": [{"key": "token", "name": "密钥", "secret": true}],
  "languages": "@iso",
  "request": {
    "url": "https://api.example.com/translate",
    "headers": {"Authorization": "Bearer ${config.token}"},
    "json": {"text": "${text}", "from": "${from}", "to": "${to}"}
  },
  "response": {"text": "data.translation", "error": "message"}
}
```

测试。它会检查清单里的错误，显示发出的请求、收到的回答和最终结果，成功时退出代码为 0：

```powershell
.\ocrd-ui.exe plugin .\my-translator --text "Hello" --to zh_cn --set token=abc | Out-Host
```

安装：在上面的命令后面加 `--install`；或把文件夹、`plugin.json`、压缩包拖进设置窗口；或在设置里点“安装插件…”。

发给别人时把文件夹压缩成 `.zip` 即可，只有一个文件时直接发 `plugin.json`。

## 示例

[`examples`](examples) 里的四个都能直接运行：

- [`libretranslate`](examples/libretranslate/plugin.json)：最普通的 JSON 接口。
- [`ai-stream`](examples/ai-stream/plugin.json)：AI 接口，边生成边显示。
- [`glossary`](examples/glossary/plugin.json)：用 Python 查自己的术语表，逐条输出。
- [`ocr-server`](examples/ocr-server/plugin.json)：上传图片，返回带位置的文字。

## plugin.json

必须有 `id`、`name`，以及 `request`、`command`、`variants` 三者之一。

| 键 | 说明 |
| --- | --- |
| `id` | 只能用英文字母、数字、`-`、`_`、`.`。不能与内置服务相同。发布后不要改。 |
| `kind` | `translate`（默认）、`recognize`、`collect`。 |
| `name` | 名称。所有给人看的文字都可以写成 `{"zh": "…", "en": "…"}`。 |
| `glyph`、`color` | 图标上的一两个字，和底色（六位十六进制，如 `1D6FB8`）。 |
| `site`、`note` | 官网；展开设置时显示的说明。 |
| `needs` | 需要先装别的软件时，在“添加服务”里显示的一句话。 |
| `fields` | 用户要填的设置，见下。 |
| `languages` | 支持的语言，见下。翻译插件必须写。 |
| `vars` | 自己定义的变量，按模板计算。 |
| `request` | 要发的 HTTP 请求。 |
| `command` | 要启动的程序。与 `request` 二选一。 |
| `response` | 怎样从回答里取出文字。 |
| `steps` | 正式请求之前的步骤，例如换取令牌。 |
| `variants` | 几种请求方式，前一种失败时换下一种。 |
| `retry` | `true`：连接中断时重试一次。只用于查询类请求。 |
| `unreachable` | 连不上时显示的提示，适合本机或局域网服务。 |
| `words_only` | `true`：只在查单词时使用，适合词典。 |
| `local` | `true`：服务在本机，不需要联网。 |

### fields

```json
{"key": "token", "name": "密钥", "secret": true, "optional": true}
```

`key` 是变量名，用 `${config.token}` 取值。其余都可省略：`default` 默认值；`hint` 输入框里的提示；`secret` 加密保存并遮住；`optional` 可不填；`unless` 是一个模板，结果非空时可不填；`multiline` 多行；`file` 选择程序文件。没有 `default` 也不是 `optional` 的必须填写。

### languages

- `"@iso"`：`${from}`、`${to}` 得到 `en`、`zh` 这样的代码。
- `"@names"`：得到英文名称，如 `Simplified Chinese`，适合写进提示词。
- 逐个写：`{"auto": "auto", "zh_cn": "ZH-HANS", "en": "EN"}`。左边是 ocrd 的代码，右边是服务要的值。没写到的语言视为不支持。
- 在前两者上修改：`{"base": "@iso", "zh_cn": "zh-Hans", "th": null}`，`null` 表示去掉。

不写 `auto` 时，原文语言为“自动检测”的情况下 `${from}` 是 ocrd 离线判断出的语言。

ocrd 的代码：`zh_cn zh_tw en ja ko fr es de ru it pt_pt pt_br tr vi id th ms ar fa he hi uk pl nl sv nb_no nn_no km mn_cy mn_mo yue`。

### 模板

所有字符串都可以包含 `${…}`。

| 变量 | 内容 |
| --- | --- |
| `text` | 原文 |
| `from`、`to`、`detected` | 原文语言、目标语言、判断出的原文语言，都是 `languages` 右边的值 |
| `config.名称` | 用户填的设置 |
| `image` | 图片，PNG 的 Base64（文字识别） |
| `image_path` | 图片的临时文件路径（仅 `command`） |
| `paragraphs` | 需要把同一段的几行接成一行时为 `1`，否则为空（文字识别） |
| `result` | 译文（生词本） |
| `dir` | 插件所在的文件夹 |
| `body` | 已经生成的请求正文（仅 `sign` 和请求头） |

表达式支持 `a + b` 拼接、`a == b`、`a != b`、`条件 ? 甲 : 乙`、括号和单引号字符串。空字符串、`0`、`false` 视为假。

函数：

- 文字：`trim(s)` `lower(s)` `upper(s)` `len(s)` `substr(s, 开始, 个数)` `last(s, 个数)` `replace(s, 甲, 乙)` `part(s, 分隔符, 第几段)` `rstrip(s, 要去掉的结尾)` `has(s, x)` `starts(s, x)` `ends(s, x)` `or(甲, 乙, …)`（第一个非空的）
- 编码：`url(s)` `json(s)`（带引号）`html(s)` `base64(x)` `base64url(x)` `unbase64(s)` `hex(x)`
- 摘要：`md5(x)` `sha1(x)` `sha256(x)` `hmac_md5(钥, x)` `hmac_sha1(钥, x)` `hmac_sha256(钥, x)`，结果是原始字节，一般外面再套 `hex()` 或 `base64()`
- 其他：`now()`（秒）`now_ms()` `utc(秒, 'Y-M-DTH:N:SZ')` `http_date(秒)` `add(甲, 乙)` `gt(甲, 乙)` `uuid()` `nonce(长度)` `digits(长度)` `local(网址)`（是否为本机或局域网地址）

`vars` 按书写顺序计算，后面的可以引用前面的。

### request

```json
"request": {
  "url": "https://api.example.com/v1/translate",
  "query": {"lang": "${to}"},
  "headers": {"X-Key": "${config.key}"},
  "json": {"q": "${text}", "?glossary": "${config.glossary}"},
  "timeout": 30
}
```

- 正文四选一：`json`（任意结构）、`form`（表单）、`multipart`（上传，文件写成 `{"filename": "a.png", "data": "${unbase64(image)}"}`）、`body`（原样的文字）。会自动加上对应的 `Content-Type`，也可以在 `headers` 里自己写。
- `json` 里以 `?` 开头的键，值为空时整个省略。引号和换行会自动转义，不要自己拼 JSON 字符串。
- `merge`：一段 JSON 文字，合并进 `json`，适合“附加参数”设置。
- `method`：默认有正文用 POST，没有用 GET。
- `timeout`：秒，默认 60。
- 值为空的请求头不会发送。

`sign` 与 `request` 并列，在正文生成之后计算，可以用 `${body}`，适合需要签名的接口：

```json
"sign": {"signature": "${hex(hmac_sha256(config.secret, body))}"}
```

### command

```json
"command": {
  "program": "python",
  "args": ["-I", "${dir}/main.py", ["--style", "${config.style}"]],
  "json": {"text": "${text}", "to": "${to}"},
  "timeout": 20
}
```

- `program`：完整路径、相对插件文件夹的路径，或系统 `PATH` 里的名称。省略扩展名时依次找 `.exe`、`.cmd`、`.bat`。
- `find`：`program` 为空时依次尝试的列表，可以用 `%ProgramFiles%` 这样的环境变量。
- `args`：每个参数一项，不需要自己加引号。写成 `[…]` 的一组，里面有空值时整组省略。也可以写成一整行文字，按空格拆开，这时用 `{image}`、`{text}`、`{from}`、`{to}` 代入。
- `json` 或 `stdin`：写给程序标准输入的内容，UTF-8。短文字以外都应该用它，命令行有长度限制。
- `env`：附加的环境变量。`dir`：工作文件夹，默认是插件文件夹。`timeout`：秒，默认 60。

程序的约定：

- 从标准输入读，往标准输出写，写完就退出。编码用 UTF-8（已为 Python 设好环境变量）。
- 出错时，打印 `{"error": "原因"}`，或以非零代码退出并把原因写到标准错误。最后几行会显示给用户。
- JSON 之前可以有别的输出，ocrd 取最后一行能解析的 JSON。
- 不会出现窗口。用户取消或超时后，程序和它启动的子进程会一起结束。
- 每次调用都会重新启动，所以启动要快：Python 加 `-I`，少导入大的库。

### response

最常用的是一个路径：`"text": "data.0.translation"`。

路径用点分隔，数字是数组下标，`*` 是所有元素，`[键=值]` 选出匹配的对象，`甲|乙` 表示甲没有时用乙。

| 键 | 说明 |
| --- | --- |
| `text` | 文字的路径。取到多个时用 `join` 连接（默认直接相连）。 |
| `rows`、`text`、`row_join` | 先按 `rows` 取出每一行，再在行内取 `text`，用 `row_join` 连接（默认换行）。 |
| `error` | 错误信息的路径，可以是数组。`error.message`、`message` 等常见位置不写也会找。 |
| `ok` | `["code", "0"]`：路径 `code` 的值是列出的其中之一才算成功。 |
| `empty` | `["code", "101"]`：表示成功但没有文字。 |
| `plain` | `true`：回答本身就是文字，不是 JSON。 |
| `stream` | 边收边显示：`sse`（`data:` 开头的行）、`ndjson`（每行一个 JSON）、`text`（纯文字）。 |
| `delta` | 配合前两种 `stream`，新增文字的路径。同时写上 `text`，服务不支持流式时也能用。 |
| `boxes` | 文字识别：`{"rows": "lines.*", "box": "box", "text": "text"}`，见下。 |
| `replace` | `["甲", "乙", …]`：成对替换。 |
| `html` | `true`：还原 `&amp;` 之类。 |
| `tighten` | `true`：去掉汉字之间多余的空格。 |
| `json`、`base64_json` | 路径处是一段 JSON 文字（或它的 Base64），先解开再取。 |
| `allow_empty` | `true`：没有文字也算成功。生词本插件一般需要。 |
| `not_found` | `true`：没有文字时显示“词典里没有”。 |
| `dict` | 查单词时附加的音标和释义：`{"phonetic": {"UK": "路径"}, "lines": "路径", "groups": "路径", "trait": "词性", "terms": "词义"}`。 |

开头的 `<think>…</think>` 会自动去掉。

文字识别服务能给出位置时请用 `boxes`。位置写成四个角 `[[x, y], …]`（从文字的左上角起顺时针）或 `[左, 上, 右, 下]`，ocrd 会用自带引擎的规则排好阅读顺序，分清段落、列表、多栏和竖排。

### steps 与 variants

需要先换令牌时：

```json
"steps": [{
  "request": {"url": "https://api.example.com/token", "form": {"key": "${config.key}"}},
  "save": {"token": "access_token"}
}],
"request": {"url": "https://api.example.com/translate", "headers": {"Authorization": "${token}"}, "json": {"q": "${text}"}}
```

`save` 把回答里的路径存成变量，后面的步骤可以使用。`if` 是条件模板，为空时跳过这一步；`optional` 表示失败也继续。

`variants` 是数组，每一项有自己的 `if`、`vars`、`request`、`response`，从第一个条件成立的开始，失败时换下一个。可以参照内置的 [`google.json`](../providers/google.json) 和 [`microsoft.json`](../providers/microsoft.json)。

## 容易出错的地方

- 变量名写错：测试工具会提示 `nothing sets ${…}`。
- 翻译插件忘了 `languages`，`${from}` 和 `${to}` 会是空的。
- 自己拼 JSON 字符串。用 `json`，它会转义。
- 程序打印后没有刷新缓冲区，流式输出就不会逐步出现。Python 用 `print(…, flush=True)`。
- 在 Python 里从标准输入读到的是一整个 JSON，用 `json.load(sys.stdin)`。
- 把密钥写在插件里。应该做成 `"secret": true` 的设置。

## 安全

声明式插件只能向它写明的地址发请求。程序插件能做当前用户能做的任何事，安装时会显示它要运行的程序，请只装信任的来源。

`.potext` 插件默认受到限制：

| 能力 | 限制 |
| --- | --- |
| 网络请求 | 不限制地址，一次回答最多 64 MB |
| 读文件 | 只有插件自己的文件夹、`utils.cacheDir`，以及用户在选项里填写的路径。网络共享（`\\server\…`）只有用户自己填的才行，每个文件最多 64 MB |
| 数据库 | 位置限制和文件相同；不能 `ATTACH`、`VACUUM INTO`、加载扩展 |
| 启动程序（`utils.run`） | **默认禁止**。用户在插件的选项里打开“允许启动本机程序”后才行，重装插件或恢复备份后要重新打开 |
| 时间 | 一次调用最多 90 秒；弹窗关闭后立即停止，它启动的程序连同子进程一起结束 |

识别用的截图（`pot_screenshot_cut.png`）在插件运行完后立即删除。

## 测试工具的全部选项

```
ocrd-ui.exe plugin <文件夹 | plugin.json | .zip | .potext> [选项]

--text <文字>       要翻译的文字
--from <语言>       默认 auto
--to <语言>         默认 zh_cn
--image <文件.png>  文字识别用的图片，默认是一张写着 Hello OCR 2026 的图
--lines             文字识别时保留原来的分行
--result <文字>     传给生词本插件的译文
--set <键>=<值>     填写设置，可以重复
--programs          允许 .potext 插件启动程序；和 --install 一起用时，安装后也允许
--install           测试成功后安装并启用
```

`!` 开头的行是清单里的问题，`>` 是发出的内容，`<` 是状态，`~` 是流式输出到目前为止的文字。`secret` 设置的值显示为 `***`。
