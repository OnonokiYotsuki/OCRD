# 第三方组件

本程序遵循 GPL-3.0 协议开源，兼容 [pot-app/pot-desktop](https://github.com/pot-app/pot-desktop) 的 `.potext` 插件规范与配置导入格式。

| 组件 | 用途 | 许可证 |
| --- | --- | --- |
| [QuickJS](https://github.com/quickjs-ng/quickjs)（经 rquickjs） | 运行 `.potext` 插件 | MIT |
| [crypto-js](https://github.com/brix/crypto-js) | 提供给插件的加密函数，随程序内置 | MIT，© Jeff Mott、Evan Vosberg |
| [windows-rs](https://github.com/microsoft/windows-rs) | Windows 接口；`crates/windows` 是从中截取的一小部分 | MIT 或 Apache-2.0，© Microsoft |
| [PP-OCRv6 small](https://github.com/PaddlePaddle/PaddleOCR) | 离线文字识别模型，权重转为 16 位后随程序附带 | Apache-2.0，© PaddlePaddle Authors，全文见 `models/LICENSE` |
| [PP-OCRv6 medium](https://huggingface.co/PaddlePaddle/PP-OCRv6_medium_rec_onnx) | 可选的大模型，由用户在设置里点击后下载，不随程序附带 | Apache-2.0，© PaddlePaddle Authors |
| [RTen](https://github.com/robertknight/rten) | 运行识别模型 | MIT 或 Apache-2.0，© Robert Knight |
| [rayon](https://github.com/rayon-rs/rayon) | 识别时使用多个处理器核心 | MIT 或 Apache-2.0 |
| [rqrr](https://github.com/WanzenBug/rqrr) | 二维码识别 | (MIT 或 Apache-2.0) 且 ISC |
| [serde](https://serde.rs)、serde_json | 读写配置和服务描述 | MIT 或 Apache-2.0 |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide) | 压缩与解压 | MIT、Zlib 或 Apache-2.0 |
| [RustCrypto](https://github.com/RustCrypto) 的 md-5、sha1、sha2、hmac | 服务签名 | MIT 或 Apache-2.0 |

完整列表见 `Cargo.lock`。
