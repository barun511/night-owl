#[derive(Debug, Clone)]
pub enum AppEvent {
    ChatSelected(usize),
    ChatUnselected,
    MessageDraftChanged(String),
    SendMessageRequested,
}
