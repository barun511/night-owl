#[derive(Debug, Clone)]
pub enum ChatKind {
    DirectMessage,
    GroupChat { members: Vec<String> },
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub sender: String,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct Chat {
    pub name: String,
    pub kind: ChatKind,
    pub messages: Vec<ChatMessage>,
}

// To be removed after introduction of proper backend
pub fn sample_chats() -> Vec<Chat> {
    vec![
        Chat {
            name: "Barun".into(),
            kind: ChatKind::DirectMessage,
            messages: vec![
                ChatMessage {
                    sender: "Barun".into(),
                    content: "Hey, did you finish the message UI?".into(),
                },
                ChatMessage {
                    sender: "You".into(),
                    content: "No, idk this library, silk issue.".into(),
                },
            ],
        },
        Chat {
            name: "Bob".into(),
            kind: ChatKind::DirectMessage,
            messages: vec![ChatMessage {
                sender: "Bob".into(),
                content: "Ping me when leg.".into(),
            }],
        },
        Chat {
            name: "performative-rust-programming-group".into(),
            kind: ChatKind::GroupChat {
                members: vec!["You".into(), "Barun".into(), "Bob".into(), "Hornet".into()],
            },
            messages: vec![ChatMessage {
                sender: "Hornet".into(),
                content: "This UI is so cool, I love rust, it's as performative as me.".into(),
            }],
        },
    ]
}
