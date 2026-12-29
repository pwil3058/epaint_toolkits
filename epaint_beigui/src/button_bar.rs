// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonItem<A> {
    pub label: Option<&'static str>,
    pub icon_name: Option<&'static str>,
    pub tooltip: Option<&'static str>,
    pub action: A,
    pub enabled: bool,
}

impl<A> ButtonItem<A> {
    pub fn builder(action: A) -> ButtonItemBuilder<A> {
        ButtonItemBuilder {
            label: None,
            icon_name: None,
            tooltip: None,
            action,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ButtonItemBuilder<A> {
    label: Option<&'static str>,
    icon_name: Option<&'static str>,
    tooltip: Option<&'static str>,
    action: A,
    enabled: bool,
}

impl<A: Clone> ButtonItemBuilder<A> {
    pub fn label(&mut self, label: &'static str) -> &mut Self {
        self.label = Some(label);
        self
    }

    pub fn icon_name(&mut self, icon_name: &'static str) -> &mut Self {
        self.icon_name = Some(icon_name);
        self
    }

    pub fn tooltip(&mut self, tooltip: &'static str) -> &mut Self {
        self.tooltip = Some(tooltip);
        self
    }

    pub fn enabled(&mut self, enabled: bool) -> &mut Self {
        self.enabled = enabled;
        self
    }

    pub fn build(&self) -> ButtonItem<A> {
        ButtonItem {
            label: self.label,
            icon_name: self.icon_name,
            tooltip: self.tooltip,
            action: self.action.clone(),
            enabled: self.enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonBar<A> {
    pub items: Vec<ButtonItem<A>>,
    pub icon_size: u16,
}

impl<A> Default for ButtonBar<A> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            icon_size: 18,
        }
    }
}

impl<A> ButtonBar<A> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn icon_size(mut self, size: u16) -> Self {
        self.icon_size = size;
        self
    }

    pub fn add_item(&mut self, item: ButtonItem<A>) -> &mut Self {
        self.items.push(item);
        self
    }

    pub fn item(mut self, item: ButtonItem<A>) -> Self {
        self.items.push(item);
        self
    }

    pub fn set_enabled(&mut self, action: &A, enabled: bool)
    where
        A: PartialEq,
    {
        if let Some(item) = self.items.iter_mut().find(|i| &i.action == action) {
            item.enabled = enabled;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
