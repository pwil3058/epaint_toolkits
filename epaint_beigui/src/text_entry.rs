// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

#[derive(Debug, Default, Clone)]
pub struct TextEntry {
    pub prompt: &'static str,
    pub text: String,
    pub required: bool,
}

impl TextEntry {
    pub fn required(prompt: &'static str) -> Self {
        Self {
            prompt,
            text: String::new(),
            required: true,
        }
    }

    pub fn optional(prompt: &'static str) -> Self {
        Self {
            prompt,
            text: String::new(),
            required: false,
        }
    }

    pub fn is_ready(&self) -> bool {
        !self.required || !self.trimmed().is_empty()
    }

    pub fn reset(&mut self) {
        self.text.clear();
    }

    pub fn trimmed(&self) -> &str {
        self.text.trim()
    }
}
