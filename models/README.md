# 离线识别模型

`find.onnx`（找出文字行）和 `read.onnx`（读出文字）来自 PaddlePaddle 的 PP-OCRv6 small，许可证为 Apache-2.0（见 `LICENSE`）。

- 来源：<https://huggingface.co/PaddlePaddle/PP-OCRv6_small_det_onnx>、<https://huggingface.co/PaddlePaddle/PP-OCRv6_small_rec_onnx>
- 改动：权重由 32 位浮点转为 16 位，体积减半；`keys.txt` 是从模型配置里取出的字符表。由 `tools/models.py` 生成。
