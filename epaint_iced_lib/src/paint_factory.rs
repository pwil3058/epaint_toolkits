// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    FactoryAction, FactoryPaintOp, FactoryTab, PaintFactory, PaintTableAction, PaintWheelAction,
    PendingConfirm,
};
use iced::widget::{button, column, container, image, row, rule, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::icons::get_icon;
use crate::paint_editor::{PaintEditorMessage, update_paint_editor, view_paint_editor};
use crate::paint_hue_wheel::{PaintHueWheelMessage, update_paint_hue_wheel, view_paint_hue_wheel};
use crate::paint_range_table::{
    PaintTableMessage, PaintTablePopup, update_paint_range_table, view_paint_range_table,
};
use crate::text_entry::view_text_entry;
use crate::{PaintEditorUiState, PaintHueWheelUiState};

#[derive(Debug, Clone)]
pub enum PaintFactoryMessage {
    NewClicked,
    LoadClicked,
    SaveClicked,
    SaveAsClicked,
    SeriesNameChanged(String),
    ProprietorChanged(String),
    SelectTab(FactoryTab),
    Table(PaintTableMessage<FactoryPaintOp>),
    Wheel(PaintHueWheelMessage<FactoryPaintOp>),
    Editor(PaintEditorMessage),
    CommitEditorPaint,
    ResetEditor,
    ConfirmCancel,
    ConfirmContinue,
}

#[derive(Debug, Default, Clone)]
pub struct PaintFactoryUiState {
    pub table_popup: PaintTablePopup,
    pub wheel_popup: PaintHueWheelUiState,
    pub editor_ui: PaintEditorUiState,
}

pub fn view_paint_factory<'a, M>(
    factory: &'a PaintFactory<M>,
    ui_state: &'a PaintFactoryUiState,
) -> Element<'a, PaintFactoryMessage>
where
    M: PaintMedium + 'a,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    let toolbar_btn = |icon_name: &str, label: &'a str, msg: Option<PaintFactoryMessage>| {
        let content: Element<'a, PaintFactoryMessage> = if let Some(handle) = get_icon(icon_name) {
            row![
                image(handle)
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0)),
                text(label).size(12),
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .into()
        } else {
            text(label).size(12).into()
        };

        let mut btn = button(content).padding(Padding::new(3.0).left(8.0).right(8.0));
        if let Some(m) = msg {
            btn = btn.on_press(m);
        }
        btn
    };

    let can_save = factory.is_saveable() && factory.range_needs_saving();
    let can_save_as = factory.is_saveable();

    let path_text = factory
        .current_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "<Unsaved Collection>".to_string());

    let (status_icon_name, _tip) = factory.save_status_icon();
    let status_indicator: Element<'a, PaintFactoryMessage> =
        if let Some(handle) = get_icon(status_icon_name) {
            image(handle)
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .into()
        } else {
            text(status_icon_name).size(12).into()
        };

    let toolbar = row![
        toolbar_btn("colln_new", "New", Some(PaintFactoryMessage::NewClicked)),
        toolbar_btn("colln_load", "Load", Some(PaintFactoryMessage::LoadClicked)),
        toolbar_btn(
            "colln_save",
            "Save",
            can_save.then_some(PaintFactoryMessage::SaveClicked),
        ),
        toolbar_btn(
            "colln_save_as",
            "Save As",
            can_save_as.then_some(PaintFactoryMessage::SaveAsClicked),
        ),
        text(path_text).size(12),
        space().width(Length::Fill),
        status_indicator,
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let tab_btn = |label: &'a str, tab: FactoryTab| {
        let active = factory.active_tab == tab;
        button(text(label).size(12))
            .padding(Padding::new(3.0).left(10.0).right(10.0))
            .style(move |theme: &iced::Theme, status| {
                if active {
                    button::primary(theme, status)
                } else {
                    button::secondary(theme, status)
                }
            })
            .on_press(PaintFactoryMessage::SelectTab(tab))
    };

    let tab_bar = row![
        tab_btn("Paint List", FactoryTab::PaintList),
        tab_btn("Hue/Attribute Wheel", FactoryTab::HueWheel),
    ]
    .spacing(4);

    let tab_body: Element<'a, PaintFactoryMessage> = match factory.active_tab {
        FactoryTab::PaintList => {
            view_paint_range_table(&factory.paint_table, &ui_state.table_popup)
                .map(PaintFactoryMessage::Table)
        }
        FactoryTab::HueWheel => {
            view_paint_hue_wheel(&factory.hue_wheel, &ui_state.wheel_popup, 420.0)
                .map(PaintFactoryMessage::Wheel)
        }
    };

    let left_pane = column![
        view_text_entry(
            &factory.series_name_entry,
            PaintFactoryMessage::SeriesNameChanged,
        ),
        view_text_entry(
            &factory.proprietor_entry,
            PaintFactoryMessage::ProprietorChanged,
        ),
        tab_bar,
        rule::horizontal(1),
        tab_body,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .spacing(4);

    let is_editing = factory.paint_editor.is_editing();
    let can_commit =
        factory.paint_editor.is_ready() && (!is_editing || factory.paint_editor.has_changes());
    let commit_label = if is_editing {
        "Accept Changes"
    } else {
        "Add Paint"
    };

    let mut commit_btn =
        button(text(commit_label).size(12)).padding(Padding::new(3.0).left(10.0).right(10.0));
    if can_commit {
        commit_btn = commit_btn.on_press(PaintFactoryMessage::CommitEditorPaint);
    }

    let mut reset_btn =
        button(text("New / Reset").size(12)).padding(Padding::new(3.0).left(10.0).right(10.0));
    if is_editing || factory.paint_editor.has_changes() {
        reset_btn = reset_btn.on_press(PaintFactoryMessage::ResetEditor);
    }

    let right_pane = column![
        view_paint_editor(&factory.paint_editor, &ui_state.editor_ui)
            .map(PaintFactoryMessage::Editor),
        row![commit_btn, reset_btn].spacing(8),
        text(factory.status_message.as_str()).size(12),
    ]
    .spacing(4);

    let workspace = row![left_pane, rule::vertical(1), right_pane]
        .height(Length::Fill)
        .spacing(8);

    let main_layout = container(column![toolbar, rule::horizontal(1), workspace].spacing(4))
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(6);

    if let Some(ref confirm) = factory.pending_confirm {
        let prompt = match confirm {
            PendingConfirm::RemovePaint(key) => format!("Confirm remove '{key}'?"),
            PendingConfirm::EditDiscardingChanges(key) => {
                format!("Current paint has unsaved changes! Discard them and edit '{key}'?")
            }
            PendingConfirm::ResetDiscardingRange => {
                String::from("Collection has unsaved changes! Discard them and reset?")
            }
            PendingConfirm::LoadDiscardingRange => {
                String::from("Collection has unsaved changes! Discard them and load?")
            }
        };

        let dialog = container(
            column![
                text("Confirm Action").size(14),
                text(prompt).size(12),
                row![
                    button(text("Cancel").size(12))
                        .padding(Padding::new(3.0).left(10.0).right(10.0))
                        .on_press(PaintFactoryMessage::ConfirmCancel),
                    button(text("Continue").size(12))
                        .padding(Padding::new(3.0).left(10.0).right(10.0))
                        .on_press(PaintFactoryMessage::ConfirmContinue),
                ]
                .spacing(8),
            ]
            .spacing(8),
        )
        .padding(14)
        .style(|theme: &iced::Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(palette.background.strong.color.into()),
                border: iced::Border {
                    color: palette.primary.strong.color,
                    width: 1.5,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }
        });

        let backdrop = container(dialog)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .style(|_| container::Style {
                background: Some(Color::from_rgba8(0, 0, 0, 0.45).into()),
                ..container::Style::default()
            });

        stack![main_layout, backdrop].into()
    } else {
        main_layout.into()
    }
}

pub fn update_paint_factory<M>(
    factory: &mut PaintFactory<M>,
    ui_state: &mut PaintFactoryUiState,
    msg: &PaintFactoryMessage,
) -> FactoryAction
where
    M: PaintMedium,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    match msg {
        PaintFactoryMessage::NewClicked => {
            factory.request_reset();
            FactoryAction::None
        }
        PaintFactoryMessage::LoadClicked => {
            if factory.needs_saving() {
                factory.pending_confirm = Some(PendingConfirm::LoadDiscardingRange);
                FactoryAction::None
            } else {
                FactoryAction::LoadRequested
            }
        }
        PaintFactoryMessage::SaveClicked => {
            if let Some(path) = factory.current_path.clone() {
                if let Err(err) = factory.write_to_file(path) {
                    factory.status_message = format!("Save failed: {err}");
                }
                FactoryAction::None
            } else {
                FactoryAction::SaveAsRequested
            }
        }
        PaintFactoryMessage::SaveAsClicked => FactoryAction::SaveAsRequested,
        PaintFactoryMessage::SeriesNameChanged(s) => {
            factory.series_name_entry.text = s.clone();
            factory.sync_range_id_from_entries();
            FactoryAction::None
        }
        PaintFactoryMessage::ProprietorChanged(s) => {
            factory.proprietor_entry.text = s.clone();
            factory.sync_range_id_from_entries();
            FactoryAction::None
        }
        PaintFactoryMessage::SelectTab(tab) => {
            ui_state.table_popup.target_key = None;
            ui_state.wheel_popup.menu_target_key = None;
            factory.active_tab = *tab;
            FactoryAction::None
        }
        PaintFactoryMessage::Table(t_msg) => {
            match update_paint_range_table(
                &mut factory.paint_table,
                &mut ui_state.table_popup,
                t_msg,
            ) {
                PaintTableAction::Selected(key) => {
                    factory.hue_wheel.selected_key = Some(key.clone());
                    factory.status_message = format!("Selected '{key}'");
                }
                PaintTableAction::Activated(key) => {
                    factory.request_edit_paint(&key);
                }
                PaintTableAction::Action(op, key) => match op {
                    FactoryPaintOp::Edit => factory.request_edit_paint(&key),
                    FactoryPaintOp::Remove => factory.request_remove_paint(&key),
                },
                PaintTableAction::None => {}
            }
            FactoryAction::None
        }
        PaintFactoryMessage::Wheel(w_msg) => {
            match update_paint_hue_wheel(&mut factory.hue_wheel, &mut ui_state.wheel_popup, w_msg) {
                PaintWheelAction::Selected(key) => {
                    factory.paint_table.selected_key = Some(key.clone());
                    factory.status_message = format!("Selected '{key}'");
                }
                PaintWheelAction::Activated(key) => {
                    factory.request_edit_paint(&key);
                }
                PaintWheelAction::Action(op, key) => match op {
                    FactoryPaintOp::Edit => factory.request_edit_paint(&key),
                    FactoryPaintOp::Remove => factory.request_remove_paint(&key),
                },
                PaintWheelAction::None => {}
            }
            FactoryAction::None
        }
        PaintFactoryMessage::Editor(e_msg) => {
            update_paint_editor(&mut factory.paint_editor, &mut ui_state.editor_ui, e_msg);
            FactoryAction::None
        }
        PaintFactoryMessage::CommitEditorPaint => {
            factory.commit_editor_paint();
            FactoryAction::None
        }
        PaintFactoryMessage::ResetEditor => {
            factory.paint_editor.reset();
            factory.paint_table.selected_key = None;
            factory.hue_wheel.selected_key = None;
            factory.status_message = String::from("Editor reset");
            FactoryAction::None
        }
        PaintFactoryMessage::ConfirmCancel => {
            factory.pending_confirm = None;
            FactoryAction::None
        }
        PaintFactoryMessage::ConfirmContinue => {
            if let Some(confirm) = factory.pending_confirm.take() {
                match confirm {
                    PendingConfirm::RemovePaint(key) => {
                        factory.perform_remove_paint(&key);
                        FactoryAction::None
                    }
                    PendingConfirm::EditDiscardingChanges(key) => {
                        factory.perform_edit_paint(&key);
                        FactoryAction::None
                    }
                    PendingConfirm::ResetDiscardingRange => {
                        factory.unguarded_reset();
                        FactoryAction::None
                    }
                    PendingConfirm::LoadDiscardingRange => FactoryAction::LoadRequested,
                }
            } else {
                FactoryAction::None
            }
        }
    }
}
