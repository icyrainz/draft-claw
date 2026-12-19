pub struct BotReply {
    messages: Vec<String>,
}

const MAX_MESSAGE_LENGTH: usize = 2000;

/// Splits a message into chunks that fit Discord's 2000 character limit.
/// Tries to split on newlines first to preserve formatting.
fn split_messages(msg: &str) -> Vec<String> {
    if msg.len() <= MAX_MESSAGE_LENGTH {
        return vec![msg.to_string()];
    }

    let mut result = Vec::new();
    let mut current_chunk = String::new();

    for line in msg.lines() {
        let line_with_newline = format!("{}\n", line);

        // If adding this line would exceed the limit
        if current_chunk.len() + line_with_newline.len() > MAX_MESSAGE_LENGTH {
            // If current chunk has content, save it
            if !current_chunk.is_empty() {
                result.push(current_chunk.clone());
                current_chunk.clear();
            }

            // If the line itself is longer than the limit, split it
            if line_with_newline.len() > MAX_MESSAGE_LENGTH {
                let chunks: Vec<String> = line_with_newline
                    .chars()
                    .collect::<Vec<char>>()
                    .chunks(MAX_MESSAGE_LENGTH)
                    .map(|chunk| chunk.iter().collect::<String>())
                    .collect();

                // Add all but the last chunk to result
                for chunk in chunks.iter().take(chunks.len().saturating_sub(1)) {
                    result.push(chunk.clone());
                }

                // Last chunk becomes start of next message
                if let Some(last_chunk) = chunks.last() {
                    current_chunk = last_chunk.clone();
                }
            } else {
                // Line fits, start new chunk with it
                current_chunk = line_with_newline;
            }
        } else {
            // Line fits in current chunk
            current_chunk.push_str(&line_with_newline);
        }
    }

    // Don't forget the last chunk
    if !current_chunk.is_empty() {
        result.push(current_chunk);
    }

    result
}

impl BotReply {
    pub fn new() -> Self {
        BotReply {
            messages: Vec::new(),
        }
    }

    pub fn add(&mut self, msg: String) {
        self.messages.push(msg.to_string())
    }

    pub fn add_boxed(&mut self, msg: String) {
        self.messages.push(format!("```\n{}\n```", msg));
    }

    /// Returns the reply as a vector of messages, each under 2000 characters.
    /// Split intelligently on newlines to preserve formatting.
    pub fn to_messages(&self) -> Vec<String> {
        let combined = self.messages.join("\n");
        split_messages(&combined)
    }

    /// Legacy method for backward compatibility - returns first message only.
    /// WARNING: May truncate long messages. Use to_messages() instead.
    #[deprecated(note = "Use to_messages() instead to handle message splitting")]
    pub fn to_string(&self) -> String {
        let messages = self.to_messages();
        messages.first().cloned().unwrap_or_default()
    }
}
