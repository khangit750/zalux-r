//! Trợ lý AI Groq theo yêu cầu (`https://api.groq.com/openai/v1/chat/completions`).
//!
//! - Chỉ chạy khi người dùng bấm nút chủ động (Tóm tắt hội thoại hoặc Viết lại/Dịch bản nháp).
//! - API Key được lưu an toàn trong OS Keyring qua `zalo_app::vault`, không lưu text trơn.
//! - Mọi request chạy nền trên `spawn_bg` (Tokio), không bao giờ chặn luồng UI GPUI.

use std::time::Duration;

use gpui::{App, AsyncApp, Entity};
use serde_json::{Value, json};

use crate::api::Message;
use crate::app::{AppEvent, AppStore, spawn_bg};
use crate::i18n::t;

pub const GROQ_CHAT_URL: &str = "https://api.groq.com/openai/v1/chat/completions";
pub const DEFAULT_GROQ_MODEL: &str = "llama-3.3-70b-versatile";
pub const GROQ_PRESET_MODELS: &[(&str, &str)] = &[
    ("llama-3.3-70b-versatile", "Llama 3.3 70B"),
    ("llama-3.1-8b-instant", "Llama 3.1 8B"),
    ("qwen/qwen3-32b", "Qwen 3 32B"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftAiMode {
    Polish,
    FixSpelling,
    TranslateEn,
    TranslateVi,
}

fn shared_groq_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: std::sync::OnceLock<Result<reqwest::Client, String>> =
        std::sync::OnceLock::new();
    match CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(24))
            .connect_timeout(Duration::from_secs(8))
            .build()
            .map_err(|e| format!("Khởi tạo HTTP client thất bại: {e}"))
    }) {
        Ok(c) => Ok(c),
        Err(e) => Err(e.clone()),
    }
}

/// Rút trích nội dung trả lời từ JSON phản hồi chuẩn OpenAI/Groq.
pub fn parse_groq_response(body: &str) -> Result<String, String> {
    let v: Value =
        serde_json::from_str(body).map_err(|e| format!("Phản hồi Groq không hợp lệ: {e}"))?;
    if let Some(err_msg) = v.pointer("/error/message").and_then(|x| x.as_str()) {
        return Err(format!("Groq API: {}", err_msg.trim()));
    }
    let content = v
        .pointer("/choices/0/message/content")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Groq trả về nội dung rỗng".to_string())?;
    Ok(content.to_string())
}

/// Dựng đoạn hội thoại ngắn gọn từ tối đa 45 tin nhắn gần nhất để gửi Groq tóm tắt.
pub fn build_summary_prompt(thread_name: &str, msgs: &[Message], my_name: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut total_chars = 0usize;
    const MAX_CHARS: usize = 6000;

    for m in msgs.iter().rev() {
        if m.recalled || m.kind == "system" || m.kind == "group.event" {
            continue;
        }
        let txt = m.text.trim();
        let body = if !txt.is_empty() {
            txt.chars().take(360).collect::<String>()
        } else if let Some(att) = &m.attachment {
            let title = att.title.trim();
            if !title.is_empty() {
                format!("[Đính kèm: {}]", title.chars().take(120).collect::<String>())
            } else {
                format!("[{}]", att.kind)
            }
        } else {
            continue;
        };
        let sender = if m.mine {
            if my_name.trim().is_empty() {
                "Tôi"
            } else {
                my_name.trim()
            }
        } else if m.sender.trim().is_empty() {
            "Người gửi"
        } else {
            m.sender.trim()
        };
        let line = format!("{sender}: {body}");
        if total_chars + line.len() > MAX_CHARS {
            break;
        }
        total_chars += line.len() + 1;
        lines.push(line);
        if lines.len() >= 45 {
            break;
        }
    }
    lines.reverse();

    let title = if thread_name.trim().is_empty() {
        "Hội thoại"
    } else {
        thread_name.trim()
    };
    format!("Cuộc trò chuyện: {title}\n\nNội dung gần đây:\n{}", lines.join("\n"))
}

pub async fn call_groq_chat(
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_prompt: &str,
) -> Result<String, String> {
    let key = api_key.trim();
    if key.is_empty() {
        return Err("Chưa cấu hình Groq API Key trong Cài đặt".to_string());
    }
    let mdl = if model.trim().is_empty() {
        DEFAULT_GROQ_MODEL
    } else {
        model.trim()
    };
    let client = shared_groq_client()?;
    let payload = json!({
        "model": mdl,
        "messages": [
            { "role": "system", "content": system_prompt },
            { "role": "user", "content": user_prompt }
        ],
        "temperature": 0.3,
        "max_tokens": 768
    });

    let resp = client
        .post(GROQ_CHAT_URL)
        .bearer_auth(key)
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            let msg = e.to_string().replace(key, "***");
            format!("Lỗi kết nối Groq: {msg}")
        })?;

    let status = resp.status();
    let body = resp
        .text()
        .await
        .map_err(|e| format!("Không đọc được phản hồi Groq: {e}"))?;
    if !status.is_success() {
        if let Err(parsed_err) = parse_groq_response(&body) {
            return Err(parsed_err.replace(key, "***"));
        }
        return Err(format!("Groq API trả mã lỗi HTTP {}", status.as_u16()));
    }
    parse_groq_response(&body)
}

/// Tóm tắt 45 tin nhắn gần nhất của hội thoại đang mở.
pub fn summarize_active_thread(store: Entity<AppStore>, cx: &mut App) {
    let prep = store.update(cx, |s, cx| {
        let lang = s.lang();
        if !s.shell_settings.groq_enabled {
            s.show_toast(
                t(
                    lang,
                    "Hãy bật Groq AI trong Cài đặt → Chung trước",
                    "Enable Groq AI in Settings → General first",
                ),
                true,
                cx,
            );
            return None;
        }
        let Some(tid) = s.active.clone() else {
            return None;
        };
        let Some(api_key) = zalo_app::vault::load_groq_api_key() else {
            s.groq_summary_open = true;
            s.groq_summary_loading = false;
            s.groq_summary_text.clear();
            s.groq_summary_error = t(
                lang,
                "Chưa nhập Groq API Key (vào Cài đặt → Chung để thêm).",
                "Missing Groq API Key (add it in Settings → General).",
            )
            .to_string();
            s.groq_summary_thread = s
                .threads
                .iter()
                .find(|th| th.id == tid)
                .map(|th| th.name.clone())
                .unwrap_or_default();
            cx.notify();
            return None;
        };

        let thread_name = s
            .threads
            .iter()
            .find(|th| th.id == tid)
            .map(|th| th.name.clone())
            .unwrap_or_default();
        let prompt = build_summary_prompt(&thread_name, &s.messages, &s.me.name);
        if s.messages.is_empty() {
            s.show_toast(
                t(lang, "Chưa có tin nhắn để tóm tắt", "No messages to summarize"),
                true,
                cx,
            );
            return None;
        }

        s.groq_summary_seq = s.groq_summary_seq.wrapping_add(1);
        let seq = s.groq_summary_seq;
        s.groq_summary_open = true;
        s.groq_summary_loading = true;
        s.groq_summary_text.clear();
        s.groq_summary_error.clear();
        s.groq_summary_thread = thread_name;
        let model = s.shell_settings.groq_model.clone();
        cx.notify();
        Some((seq, api_key, model, prompt, lang))
    });

    let Some((seq, api_key, model, prompt, lang)) = prep else {
        return;
    };

    cx.spawn(async move |cx: &mut AsyncApp| {
        let sys = if lang.is_en() {
            "Summarize the chat concisely in 3-5 bullet points. Keep names, key decisions, action items, deadlines, and numbers accurate. Do not invent details."
        } else {
            "Hãy tóm tắt đoạn chat sau thật ngắn gọn thành 3–5 gạch đầu dòng bằng tiếng Việt. Giữ chính xác tên người, quyết định quan trọng, việc cần làm và mốc thời gian/con số. Không bịa thêm thông tin."
        };
        let res = spawn_bg(async move { call_groq_chat(&api_key, &model, sys, &prompt).await }).await;
        let _ = store.update(cx, |s, cx| {
            if s.groq_summary_seq != seq {
                return;
            }
            s.groq_summary_loading = false;
            match res {
                Ok(Ok(txt)) => {
                    s.groq_summary_text = txt;
                    s.groq_summary_error.clear();
                }
                Ok(Err(err)) => {
                    s.groq_summary_error = err;
                }
                Err(join_err) => {
                    s.groq_summary_error = format!("Lỗi tác vụ nền: {join_err}");
                }
            }
            cx.notify();
        });
    })
    .detach();
}

/// Biến đổi văn bản đang gõ trong Composer bằng Groq AI và điền thẳng vào ô nhập.
pub fn transform_draft_now(store: Entity<AppStore>, mode: DraftAiMode, text: String, cx: &mut App) {
    let trimmed = text.trim().to_string();
    let prep = store.update(cx, |s, cx| {
        let lang = s.lang();
        if !s.shell_settings.groq_enabled {
            s.show_toast(
                t(
                    lang,
                    "Hãy bật Groq AI trong Cài đặt → Chung trước",
                    "Enable Groq AI in Settings → General first",
                ),
                true,
                cx,
            );
            return None;
        }
        if trimmed.is_empty() {
            s.show_toast(
                t(lang, "Hãy nhập vài chữ trước khi dùng AI", "Type some text first"),
                true,
                cx,
            );
            return None;
        }
        let Some(api_key) = zalo_app::vault::load_groq_api_key() else {
            s.show_toast(
                t(
                    lang,
                    "Chưa cấu hình Groq API Key trong Cài đặt → Chung",
                    "Missing Groq API Key in Settings → General",
                ),
                true,
                cx,
            );
            return None;
        };
        if s.groq_draft_busy {
            return None;
        }
        s.groq_draft_busy = true;
        let model = s.shell_settings.groq_model.clone();
        cx.notify();
        Some((api_key, model, lang))
    });

    let Some((api_key, model, lang)) = prep else {
        return;
    };

    let sys = match mode {
        DraftAiMode::Polish => {
            "Viết lại tin nhắn sau bằng tiếng Việt tự nhiên, lịch sự, rõ ý và ngắn gọn để gửi chat. Chỉ trả về đúng nội dung tin nhắn đã viết lại, không thêm giải thích hay ngoặc kép."
        }
        DraftAiMode::FixSpelling => {
            "Sửa lỗi chính tả, dấu câu và làm mượt câu sau mà giữ nguyên ý và giọng điệu gốc. Chỉ trả về đúng nội dung đã sửa, không giải thích thêm."
        }
        DraftAiMode::TranslateEn => {
            "Translate the following message into natural, concise English for chat. Return only the translated message with no extra commentary."
        }
        DraftAiMode::TranslateVi => {
            "Dịch tin nhắn sau sang tiếng Việt tự nhiên, dễ hiểu. Chỉ trả về đúng phần đã dịch, không giải thích thêm."
        }
    };

    cx.spawn(async move |cx: &mut AsyncApp| {
        let res =
            spawn_bg(async move { call_groq_chat(&api_key, &model, sys, &trimmed).await }).await;
        let _ = store.update(cx, |s, cx| {
            s.groq_draft_busy = false;
            match res {
                Ok(Ok(out)) => {
                    s.draft = out.clone();
                    cx.emit(AppEvent::ComposerSetDraft(out));
                    cx.emit(AppEvent::FocusComposer);
                }
                Ok(Err(err)) => {
                    s.show_toast(err, true, cx);
                }
                Err(e) => {
                    s.show_toast(
                        format!("{}: {e}", t(lang, "Lỗi Groq AI", "Groq AI error")),
                        true,
                        cx,
                    );
                }
            }
            cx.notify();
        });
    })
    .detach();
}

/// Kiểm tra nhanh kết nối Groq API Key + Model trong Cài đặt.
pub fn test_groq_connection_now(store: Entity<AppStore>, cx: &mut App) {
    let prep = store.update(cx, |s, cx| {
        let lang = s.lang();
        let Some(api_key) = zalo_app::vault::load_groq_api_key() else {
            s.show_toast(
                t(
                    lang,
                    "Hãy nhập và lưu Groq API Key trước khi kiểm tra",
                    "Save a Groq API Key before testing",
                ),
                true,
                cx,
            );
            return None;
        };
        let model = s.shell_settings.groq_model.clone();
        s.show_toast(t(lang, "Đang kiểm tra kết nối Groq…", "Testing Groq connection…"), false, cx);
        Some((api_key, model, lang))
    });
    let Some((api_key, model, lang)) = prep else {
        return;
    };
    cx.spawn(async move |cx: &mut AsyncApp| {
        let res = spawn_bg(async move {
            call_groq_chat(
                &api_key,
                &model,
                "Reply with OK only.",
                "Ping",
            )
            .await
        })
        .await;
        let _ = store.update(cx, |s, cx| {
            match res {
                Ok(Ok(_)) => s.show_toast(
                    t(lang, "Kết nối Groq AI thành công!", "Groq AI connected!"),
                    false,
                    cx,
                ),
                Ok(Err(err)) => s.show_toast(err, true, cx),
                Err(e) => s.show_toast(format!("Groq test error: {e}"), true, cx),
            }
            cx.notify();
        });
    })
    .detach();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_groq_response_extracts_content_and_errors() {
        let ok_json = r#"{"choices":[{"message":{"content":"  Tóm tắt: Chốt đơn 14h.  "}}]}"#;
        assert_eq!(
            parse_groq_response(ok_json).unwrap(),
            "Tóm tắt: Chốt đơn 14h."
        );

        let err_json = r#"{"error":{"message":"Invalid API Key"}}"#;
        let err = parse_groq_response(err_json).unwrap_err();
        assert!(err.contains("Invalid API Key"));
    }

    #[test]
    fn build_summary_prompt_caps_and_orders_chronologically() {
        let msgs = vec![
            Message {
                sender: "An".into(),
                text: "Chào mọi người".into(),
                ..Default::default()
            },
            Message {
                mine: true,
                text: "Chào An, chiều 2h họp nhé".into(),
                ..Default::default()
            },
        ];
        let p = build_summary_prompt("Nhóm Dự Án", &msgs, "Khang");
        assert!(p.contains("Nhóm Dự Án"));
        let pos1 = p.find("An: Chào mọi người").unwrap();
        let pos2 = p.find("Khang: Chào An, chiều 2h họp nhé").unwrap();
        assert!(pos1 < pos2);
    }
}
