# Draft translation (zh-Hant), not yet reviewed by a native speaker. Source: locales/en/wizard-pull.ftl.
# English source catalogue, area "wizard": the suggested Ollama model on the local-model step (TASK-0373).
wizard-ollama-check-first = 首先會檢查本機；之後才能確定建議模型。
wizard-ollama-suggested = 建議模型：{ $name }
wizard-ollama-source = 大小：{ $size }。來源：本機上 { $address } 的 Ollama 服務，它從 Ollama 模型庫（{ $host }）拉取模型。
wizard-ollama-digest-note = Ollama 會依摘要校驗每個下載的檔案；精靈本身不校驗 Ollama 模型。
wizard-ollama-pulling = 正在透過 Ollama 下載。Ollama 僅在下載完成後才回報進度，因此可能需要很長時間。
wizard-ollama-download-button = 下載
wizard-ollama-download-hint = 透過本機 Ollama 服務開始下載。在此次點擊前不會連線任何伺服器。
wizard-ollama-no-pick = 沒有尚未安裝且適合本機可用記憶體的建議模型，或無法確定該記憶體。未下載任何內容。
wizard-ollama-no-answer = 本機上的 Ollama 沒有回應，因此無法在此下載模型。請啟動 Ollama，然後重新檢查。
wizard-speech-heading = 語音模型
wizard-speech-note = 選填。在您點擊前不會下載任何內容。每個檔案在使用前都會依其 SHA-256 摘要進行校驗。
wizard-speech-source = 來自 { $host }。共 { $files } 個檔案，{ $size }。
wizard-speech-licence = 授權條款：{ $licence }
wizard-speech-installed = 已安裝在模型資料夾中。
wizard-speech-download-button = 下載
wizard-speech-download-hint = 開始下載。在此次點擊前不會連線任何伺服器。
wizard-speech-other-running = 另一個下載正在進行。
