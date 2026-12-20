# Draft translation (zh-Hans), not yet reviewed by a native speaker. Source: locales/en/wizard-pull.ftl.
# English source catalogue, area "wizard": the suggested Ollama model on the local-model step (TASK-0373).
wizard-ollama-check-first = 首先会检查本机；之后才能确定推荐模型。
wizard-ollama-suggested = 推荐模型：{ $name }
wizard-ollama-source = 大小：{ $size }。来源：本机上 { $address } 的 Ollama 服务，它从 Ollama 模型库（{ $host }）拉取模型。
wizard-ollama-digest-note = Ollama 会按摘要校验每个下载的文件；向导本身不校验 Ollama 模型。
wizard-ollama-pulling = 正在通过 Ollama 下载。Ollama 仅在下载完成后才报告进度，因此可能需要很长时间。
wizard-ollama-download-button = 下载
wizard-ollama-download-hint = 通过本地 Ollama 服务开始下载。在此次点击之前不会联系任何服务器。
wizard-ollama-no-pick = 没有尚未安装且适合本机可用内存的推荐模型，或无法确定该内存。未下载任何内容。
wizard-ollama-no-answer = 本机上的 Ollama 没有响应，因此无法在此下载模型。请启动 Ollama，然后重新检查。
wizard-speech-heading = 语音模型
wizard-speech-note = 可选。在您点击之前不会下载任何内容。每个文件在使用前都会按其 SHA-256 摘要进行校验。
wizard-speech-source = 来自 { $host }。共 { $files } 个文件，{ $size }。
wizard-speech-licence = 许可证：{ $licence }
wizard-speech-installed = 已安装在模型文件夹中。
wizard-speech-download-button = 下载
wizard-speech-download-hint = 开始下载。在此次点击之前不会联系任何服务器。
wizard-speech-other-running = 另一个下载正在进行。
