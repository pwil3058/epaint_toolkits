// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

#[derive(Debug, Clone)]
pub struct TextEntry {
    pub prompt: &'static str,
    pub text: String,
    pub required: bool,
    /// Optional custom validator (e.g., checking for duplicate paint IDs)
    validator: Option<fn(&str) -> Result<(), &'static str>>,
}

impl TextEntry {
    pub fn required(prompt: &'static str) -> Self {
        Self {
            prompt,
            text: String::new(),
            required: true,
            validator: None,
        }
    }

    pub fn optional(prompt: &'static str) -> Self {
        Self {
            prompt,
            text: String::new(),
            required: false,
            validator: None,
        }
    }

    pub fn with_validator(mut self, validator: fn(&str) -> Result<(), &'static str>) -> Self {
        self.validator = Some(validator);
        self
    }

    pub fn trimmed(&self) -> &str {
        self.text.trim()
    }

    pub fn validation_error(&self) -> Option<&'static str> {
        let trimmed = self.trimmed();
        if self.required && trimmed.is_empty() {
            return Some("Required");
        }
        if let Some(validate) = self.validator {
            if let Err(msg) = validate(trimmed) {
                return Some(msg);
            }
        }
        None
    }

    pub fn is_valid(&self) -> bool {
        self.validation_error().is_none()
    }
}
