use iced::widget::{button, column, container, rule, text};
use iced::{Element, Length};

use crate::event::AppEvent;
use crate::model::{Chat, ChatKind};

pub fn render(chats: &[Chat], selected_chat_index: Option<usize>) -> Element<'_, AppEvent> {
    let direct_message_buttons = render_chat_buttons(
        chats,
        selected_chat_index,
        |kind| matches!(kind, ChatKind::DirectMessage),
        "@",
    );
    let group_chat_buttons = render_chat_buttons(
        chats,
        selected_chat_index,
        |kind| matches!(kind, ChatKind::GroupChat { .. }),
        "#",
    );

    container(
        column![
            text("DIRECT MESSAGES").size(12).style(text::secondary),
            direct_message_buttons,
            rule::horizontal(1),
            text("GROUP CHATS").size(12).style(text::secondary),
            group_chat_buttons
        ]
        .spacing(10),
    )
    .width(220)
    .height(Length::Fill)
    .padding(12)
    .into()
}

fn render_chat_buttons<'a>(
    chats: &'a [Chat],
    selected_chat_index: Option<usize>,
    matches_kind: fn(&ChatKind) -> bool,
    name_prefix: &str,
) -> Element<'a, AppEvent> {
    let chat_buttons = chats
        .iter()
        .enumerate()
        .filter(|(_, chat)| matches_kind(&chat.kind))
        .map(|(chat_index, chat)| {
            let label = format!("{name_prefix} {}", chat.name);
            let is_selected = selected_chat_index == Some(chat_index);

            let on_click = if is_selected {
                AppEvent::ChatUnselected
            } else {
                AppEvent::ChatSelected(chat_index)
            };

            let chat_button = button(text(label).width(Length::Fill))
                .width(Length::Fill)
                .on_press(on_click);

            if is_selected {
                chat_button.style(button::primary)
            } else {
                chat_button.style(button::text)
            }
            .into()
        });

    column(chat_buttons).spacing(4).into()
}
