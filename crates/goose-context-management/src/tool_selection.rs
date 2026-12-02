//! Extractive decisions applied only to the summarizer's view of tool output.
use goose_provider_types::conversation::message::{Message, MessageContent, ToolResponse};
use serde::{Deserialize, Serialize};

pub const NOTE_SCOPE: &str = "compaction_decision";

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Selection {
    Keep,
    Drop,
    Lines { lines: Vec<usize> },
}

pub fn selectable_text(response: &ToolResponse) -> Option<&str> {
    let result = response.tool_result.as_ref().ok()?;
    if result.is_error == Some(true) || result.structured_content.is_some() {
        return None;
    }
    let [block] = result.content.as_slice() else {
        return None;
    };
    Some(&block.as_text()?.text)
}

impl Selection {
    fn excerpt(&self, text: &str) -> Option<String> {
        match self {
            Self::Keep => None,
            Self::Drop => Some("[tool output omitted]".into()),
            Self::Lines { lines } => {
                let mut wanted = lines.iter().copied().peekable();
                if lines.is_empty() || lines.windows(2).any(|pair| pair[0] >= pair[1]) {
                    return None;
                }
                let mut selected = Vec::new();
                for (index, line) in text.lines().enumerate() {
                    if wanted.next_if_eq(&(index + 1)).is_some() {
                        selected.push(line);
                    }
                }
                wanted.next().is_none().then(|| selected.join("\n"))
            }
        }
    }
}

pub(crate) fn apply_to_summary(messages: &mut [Message]) {
    // The newest tool batch may still be needed to diagnose the current failure.
    let Some(latest) = messages.iter().rposition(Message::is_tool_response) else {
        return;
    };
    for message in &mut messages[..latest] {
        for block in &mut message.content {
            let MessageContent::ToolResponse(response) = block else {
                continue;
            };
            let Some(note) = message.metadata.operation_note(NOTE_SCOPE, &response.id) else {
                continue;
            };
            let Ok(selection) = serde_json::from_value::<Selection>(note.clone()) else {
                continue;
            };
            let Some(excerpt) = selectable_text(response).and_then(|text| selection.excerpt(text))
            else {
                continue;
            };
            if let Ok(result) = &mut response.tool_result {
                result.content = vec![rmcp::model::ContentBlock::text(excerpt)];
            }
        }
    }
}
