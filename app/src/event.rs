#[derive(Debug, Clone)]
pub enum AppEvent {
    ChatSelected(usize),
    MessageDraftChanged(String),
    SendMessageRequested,
}
