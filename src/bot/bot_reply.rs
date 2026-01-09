pub struct BotReply {
    messages: Vec<String>,
}

const MAX_MESSAGE_LENGTH: usize = 2000;

fn split_messages(msg: &str) -> Vec<String> {
    msg.chars()
        .collect::<Vec<char>>()
        .chunks(MAX_MESSAGE_LENGTH)
        .fold(Vec::new(), |mut acc, msg_chunk| {
            acc.push(msg_chunk.iter().collect::<String>());
            acc
        })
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

    pub fn to_string(&self) -> String {
        self.messages.join("\n")
    }
}
