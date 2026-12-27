// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem<A> {
    pub label: &'static str,
    pub icon_name: Option<&'static str>,
    pub tooltip: Option<&'static str>,
    pub action: A,
    pub enabled: bool,
}

impl<A> MenuItem<A> {
    pub fn builder(label: &'static str, action: A) -> MenuItemBuilder<A> {
        MenuItemBuilder {
            label,
            icon_name: None,
            tooltip: None,
            action,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MenuItemBuilder<A> {
    label: &'static str,
    icon_name: Option<&'static str>,
    tooltip: Option<&'static str>,
    action: A,
    enabled: bool,
}

impl<A> MenuItemBuilder<A> {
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

    pub fn build(self) -> MenuItem<A> {
        MenuItem {
            label: self.label,
            icon_name: self.icon_name,
            tooltip: self.tooltip,
            action: self.action,
            enabled: self.enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextMenu<A> {
    pub items: Vec<MenuItem<A>>,
}

impl<A> Default for ContextMenu<A> {
    fn default() -> Self {
        Self { items: Vec::new() }
    }
}

impl<A> ContextMenu<A> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_item(&mut self, item: MenuItem<A>) -> &mut Self {
        self.items.push(item);
        self
    }

    pub fn item(mut self, label: &'static str, action: A) -> Self {
        self.items.push(MenuItem::builder(label, action).build());
        self
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
