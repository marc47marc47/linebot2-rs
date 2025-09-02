# TODO（linebot2-rs）

- [x] 初始化專案結構（axum + tokio + tracing）
  - [x] 新增 `Cargo.toml` 依賴：`axum`, `tokio`, `tracing`, `tracing-subscriber`, `serde`, `serde_json`, `reqwest`, `hmac`, `sha2`, `base64`, `dotenvy`, `anyhow`, `thiserror`, `bytes`
  - [x] 建立 `src/config.rs` 載入環境變數（`LINE_CHANNEL_SECRET`, `LINE_CHANNEL_ACCESS_TOKEN`, `PORT`）
  - [x] 建立 `src/web.rs` 路由與中介層骨架（`/healthz`, `/webhook`）

- [x] 實作 LINE 簽章驗證
  - [x] 使用 HMAC-SHA256 計算並比對 `X-Line-Signature`
  - [x] 驗證失敗回傳 401/403，成功才進入 handler

- [x] 事件模型與處理流程
  - [x] 定義 Webhook 事件/訊息結構（`src/line/models.rs`）
  - [x] 解析 `events[]` 並依類型分派（message/follow 等）
  - [x] 撰寫基本文字訊息回覆邏輯（echo）

- [x] LINE Messaging API client
  - [x] `src/line/client.rs`：封裝 reply API 呼叫（`reqwest`）
  - [x] 設定重試策略（429/5xx 指數退避）

- [x] 健康檢查與管理端點
  - [x] `GET /healthz` 回傳 `{ "status": "ok" }`
  - [x] （可選）`POST /admin/push`，加簡易 API Key 保護

- [x] 日誌與可觀測性
  - [x] 導入 `tracing` 結構化日誌（請求 ID、事件類型）
  - [x] （可選）加入基本指標（請求次數、錯誤率）與 `GET /metrics`

- [ ] 測試與品質
  - [x] 單元測試：簽章驗證
  - [x] 整合測試：`/webhook`（空事件 + 驗簽）
  - [x] `clippy` 與 `fmt` 流程（本地與 CI 均通過）

- [ ] 部署與文件
  - [x] Dockerfile（multi-stage build）
  - [x] 範例 `.env.example` 與 README 補充執行方式
  - [x] CI（Lint/Test）
