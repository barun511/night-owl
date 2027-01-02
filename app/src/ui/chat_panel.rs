use iced::widget::{button, column, container, row, rule, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

use crate::event::AppEvent;
use crate::model::{Chat, ChatKind};

pub fn render<'a>(active_chat: Option<&'a Chat>, message_draft: &'a str) -> Element<'a, AppEvent> {
    let Some(active_chat) = active_chat else {
        return container(text("Select a chat to start messaging... bozo."))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(20)
            .into();
    };

    let header: Element<'_, AppEvent> = match &active_chat.kind {
        ChatKind::DirectMessage => text(format!("@ {}", active_chat.name)).size(18).into(),
        ChatKind::GroupChat { members } => column![
            text(format!("# {}", active_chat.name)).size(18),
            text(format!("{} members: {}", members.len(), members.join(", ")))
                .size(12)
                .style(text::secondary),
        ]
        .spacing(2)
        .into(),
    };

    let message_list = column(active_chat.messages.iter().map(|chat_message| {
        container(
            column![
                text(&chat_message.sender).size(13).style(text::primary),
                text(&chat_message.content).size(15),
            ]
            .spacing(2),
        )
        .padding(8)
        .width(Length::Fill)
        .style(container::rounded_box)
        .into()
    }))
    .spacing(8)
    .padding(12);

    let message_input_bar = row![
        text_input("Type a message, doofus", message_draft)
            .on_input(AppEvent::MessageDraftChanged)
            .on_submit(AppEvent::SendMessageRequested)
            .padding(10)
            .width(Length::Fill),
        button("Send")
            .on_press(AppEvent::SendMessageRequested)
            .padding(10),
    ]
    .spacing(8)
    .padding(12)
    .align_y(Alignment::Center);

    column![
        container(header).padding(12).width(Length::Fill),
        rule::horizontal(1),
        scrollable(message_list)
            .height(Length::Fill)
            .anchor_bottom(),
        rule::horizontal(1),
        message_input_bar,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
