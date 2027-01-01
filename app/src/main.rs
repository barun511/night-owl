mod event;
mod model;
mod state;
mod ui;

use state::AppState;

fn main() -> iced::Result {
    iced::application(AppState::default, AppState::update, AppState::view)
        .title(AppState::window_title)
        .theme(AppState::theme)
        .run()
}
