use vnu_core::{MessageSubType, MessageType, VNuMessage, VNuReport};
use vnu_parser::engine::read_buffers::Transport;
use vnu_parser::{CheckMode, ValidatorEngine};

pub fn serialize_report_json(report: &VNuReport, pretty: bool) -> Result<String, String> {
    // Java's JsonMessageEmitter leaves out the first line and column when they
    // equal the last ones.
    let mut report = report.clone();
    for m in &mut report.messages {
        if m.first_line == m.last_line {
            m.first_line = None;
        }
        if m.first_column == m.last_column {
            m.first_column = None;
        }
    }
    let json_res = if pretty {
        serde_json::to_string_pretty(&report)
    } else {
        serde_json::to_string(&report)
    };
    json_res.map_err(|e| format!("Serialization error: {}", e))
}

pub fn validate_content(
    engine: &mut ValidatorEngine,
    content: &str,
    xhtml: bool,
    transport: Transport,
    pretty: bool,
) -> Result<(VNuReport, String), String> {
    let mode = if xhtml {
        CheckMode::Xhtml
    } else {
        CheckMode::Html
    };
    let mut report = engine.validate_as_via(content, mode, transport);
    limit_messages(&mut report.messages);
    let json = serialize_report_json(&report, pretty)?;
    Ok((report, json))
}

/// Java's web service (not its command line, which runs in batch mode) stops at
/// the error or warning that takes the count over 1000 and ends with a fatal
/// "Too many messages." without a location.
fn limit_messages(messages: &mut Vec<VNuMessage>) {
    const MAX_MESSAGES: usize = 1000;
    let mut counted = 0;
    let over = messages.iter().position(|m| {
        // Java counts the trailing slash as a warning before showing it as info.
        let warning = m.sub_type == Some(MessageSubType::Warning)
            || m.msg_type == MessageType::Info
                && m.message
                    .contains("Trailing slash on void elements has no effect");
        if m.msg_type == MessageType::Error && m.sub_type != Some(MessageSubType::Fatal) || warning
        {
            counted += 1;
        }
        counted > MAX_MESSAGES
    });
    if let Some(over) = over {
        messages.truncate(over);
        let mut fatal = VNuMessage::non_document_error("Too many messages.");
        fatal.msg_type = MessageType::Error;
        fatal.sub_type = Some(MessageSubType::Fatal);
        messages.push(fatal);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_the_message_over_the_limit() {
        let mut messages: Vec<VNuMessage> = (0..1005)
            .map(|i| VNuMessage::error(format!("e{i}"), 1, 1))
            .collect();
        limit_messages(&mut messages);
        assert_eq!(messages.len(), 1001);
        assert_eq!(messages[999].message, "e999");
        assert_eq!(messages[1000].message, "Too many messages.");
        assert_eq!(messages[1000].sub_type, Some(MessageSubType::Fatal));
        assert_eq!(messages[1000].last_line, None);
    }

    #[test]
    fn counts_trailing_slash_infos() {
        let slash = VNuMessage::info("Trailing slash on void elements has no effect.", 1, 1);
        let mut messages = vec![slash; 5];
        messages.extend((0..1000).map(|i| VNuMessage::error(format!("e{i}"), 1, 1)));
        limit_messages(&mut messages);
        assert_eq!(messages.len(), 1001);
        assert_eq!(messages[999].message, "e994");
    }
}
