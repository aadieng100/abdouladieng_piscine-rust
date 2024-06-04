pub struct Message {
    content: String,
    user: String,
}

impl Message {
    pub fn new(ms: String, u: String) -> Message {
        Message {
            content: ms,
            user: u,
        }
    }
    pub fn send_ms(&self) -> Option<&str> {
        match self.content.is_empty() || self.content.contains("stupid") {
            true => None,
            false => Some(&self.content),
        }
    }
}

pub fn check_ms(ms: &Message) -> (bool, &str) {
    match ms.send_ms() {
        Some(ctn) => (true, ctn),
        None => (false, "ERROR: illegal"),
    }
}
