// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::{SAV_EDITING, SAV_NOT_EDITING};

#[derive(Debug, Default, Clone)]
pub struct TextEntry {
    pub prompt: &'static str,
    pub text: String,
    pub ready_flag: u64,
    pub changed_flag: u64,
    pub changed: bool,
    pub required: bool,
}

impl TextEntry {
    pub fn new(prompt: &'static str, required: bool, ready_flag: u64, changed_flag: u64) -> Self {
        Self {
            prompt,
            text: String::new(),
            ready_flag,
            changed_flag,
            changed: false,
            required,
        }
    }

    pub fn state(&self) -> u64 {
        if self.required {
            if self.changed {
                if self.text.is_empty() {
                    self.changed_flag | SAV_NOT_EDITING
                } else {
                    self.changed_flag | self.ready_flag | SAV_EDITING
                }
            } else if self.text.is_empty() {
                SAV_NOT_EDITING
            } else {
                self.ready_flag | SAV_EDITING
            }
        } else if self.changed {
            self.ready_flag | self.changed_flag
        } else {
            self.ready_flag
        }
    }

    pub fn reset(&mut self) {
        self.text = String::new();
        self.changed = false;
    }

    pub fn trimmed(&self) -> &str {
        self.text.trim()
    }
}
