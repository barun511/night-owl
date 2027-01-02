use iced::widget::{row, rule};
use iced::{Element, Theme};

use crate::event::AppEvent;
use crate::model::{Chat, ChatMessage, sample_chats};
use crate::ui;

pub struct AppState {
    current_username: String,
    chats: Vec<Chat>,
    selected_chat_index: Option<usize>,
    message_draft: String,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_username: "You".into(),
            chats: sample_chats(),
            selected_chat_index: None,
            message_draft: String::new(),
        }
    }
}

impl AppState {
    pub fn window_title(&self) -> String {
        "Night Owl".into()
    }

    pub fn theme(&self) -> Theme {
        Theme::Dark
    }

    pub fn update(&mut self, event: AppEvent) {
        match event {
            AppEvent::ChatSelected(chat_index) => {
                if chat_index < self.chats.len() {
                    self.selected_chat_index = Some(chat_index);
                }
            }
            AppEvent::ChatUnselected => {
                self.selected_chat_index = None;
            }
            AppEvent::MessageDraftChanged(new_draft) => {
                self.message_draft = new_draft;
            }
            AppEvent::SendMessageRequested => {
                let trimmed_content = self.message_draft.trim().to_string();
                if trimmed_content.is_empty() {
                    return;
                }

                if let Some(active_chat) = self
                    .selected_chat_index
                    .and_then(|index| self.chats.get_mut(index))
                {
                    active_chat.messages.push(ChatMessage {
                        sender: self.current_username.clone(),
                        content: trimmed_content,
                    });
                    self.message_draft.clear();
                }
            }
        }
    }

    pub fn view(&self) -> Element<'_, AppEvent> {
        let active_chat = self
            .selected_chat_index
            .and_then(|index| self.chats.get(index));

        row![
            ui::sidebar::render(&self.chats, self.selected_chat_index),
            rule::vertical(1),
            ui::chat_panel::render(active_chat, &self.message_draft)
        ]
        .into()
    }
}
