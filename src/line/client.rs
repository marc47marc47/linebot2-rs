use reqwest::Client;
use serde::Serialize;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LineError {
    #[error("http error: {0}")]
    Http(#[from] reqwest::Error),
}

#[derive(Clone)]
pub struct LineClient {
    http: Client,
    token: String,
}

impl LineClient {
    pub fn new(token: String) -> Self {
        Self {
            http: Client::new(),
            token,
        }
    }

    pub async fn reply_text(&self, reply_token: &str, text: &str) -> Result<(), LineError> {
        #[derive(Serialize)]
        struct Message<'a> {
            r#type: &'a str,
            text: &'a str,
        }
        #[derive(Serialize)]
        struct Body<'a> {
            #[serde(rename = "replyToken")]
            reply_token: &'a str,
            messages: [Message<'a>; 1],
        }

        let body = Body {
            reply_token,
            messages: [Message {
                r#type: "text",
                text,
            }],
        };

        self.post_with_retry("https://api.line.me/v2/bot/message/reply", &body)
            .await?;

        Ok(())
    }

    pub async fn push_text(&self, to: &str, text: &str) -> Result<(), LineError> {
        #[derive(Serialize)]
        struct Message<'a> {
            r#type: &'a str,
            text: &'a str,
        }
        #[derive(Serialize)]
        struct Body<'a> {
            to: &'a str,
            messages: [Message<'a>; 1],
        }

        let body = Body {
            to,
            messages: [Message {
                r#type: "text",
                text,
            }],
        };

        self.post_with_retry("https://api.line.me/v2/bot/message/push", &body)
            .await?;
        Ok(())
    }

    async fn post_with_retry<T: Serialize + ?Sized>(
        &self,
        url: &str,
        body: &T,
    ) -> Result<(), LineError> {
        let value = serde_json::to_value(body).expect("serialize body");
        let mut delay = Duration::from_millis(200);
        let max_attempts = 4;
        for attempt in 1..=max_attempts {
            let res = self
                .http
                .post(url)
                .bearer_auth(&self.token)
                .json(&value)
                .send()
                .await;

            match res {
                Ok(resp) => {
                    if resp.status().is_success() {
                        return Ok(());
                    }
                    let status = resp.status();
                    if status.as_u16() == 429 || status.is_server_error() {
                        if attempt == max_attempts {
                            return Err(LineError::Http(resp.error_for_status().unwrap_err()));
                        }
                    } else {
                        return Err(LineError::Http(resp.error_for_status().unwrap_err()));
                    }
                }
                Err(err) => {
                    if attempt == max_attempts {
                        return Err(LineError::Http(err));
                    }
                }
            }
            tokio::time::sleep(delay).await;
            delay = Duration::from_millis((delay.as_millis() as u64).saturating_mul(2).min(3_000));
        }
        Ok(())
    }
}
