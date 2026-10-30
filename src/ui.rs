use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
 
pub enum AppState {
    Menu,
    Register,
    Login,
    Success,
}

pub fn draw_ui(f: &mut Frame, state: &AppState, input_buffer: &str, status_msg: &str) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
        ])
        .split(f.size());

    let title = Paragraph::new("=== TUI Rust Validator MVP(0.1) ===")
        .style(Style::default().fg(Color::Cyan))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    match state {
        AppState::Menu => {
            let menu_text = "\nДобро пожаловать!\n\n[1] Регистрация\n[2] Вход в систему\n[q] Выход";
            let paragraph = Paragraph::new(menu_text)
                .alignment(Alignment::Center)
                .block(Block::default().title(" Главное меню ").borders(Borders::ALL));
            f.render_widget(paragraph, chunks[1]);
        }
        AppState::Register => {
            let reg_text = format!(
                "\nРегистрация нового пользователя\n\nВведите пароль: {}\n\n(Нажмите Enter для сохранения)",
                input_buffer
            );
                let paragraph = Paragraph::new(reg_text)
                    .alignment(Alignment::Center)
                    .block(Block::default().title(" Регистрация ").borders(Borders::ALL));
           f.render_widget(paragraph, chunks[1]);
        }
        AppState::Login => {
            let login_text = format!(
                "\nВход в систему\n\nВведите пароль: {}\n\n(Нажмите Enter для проверки)",
                input_buffer
            );
            let paragraph = Paragraph::new(login_text)
                .alignment(Alignment::Center)
                .block(Block::default().title(" Вход ").borders(Borders::ALL));
            f.render_widget(paragraph, chunks[1]);
        }
        AppState::Success => {
            let success_text = "\n\n ДОСТУП РАЗРЕШЕН! \n\nВсе проверки успешно пройдены.";
            let paragraph = Paragraph::new(success_text)
                .style(Style::default().fg(Color::Green))
                .alignment(Alignment::Center)
                .block(Block::default().title(" Успех ").borders(Borders::ALL));
            f.render_widget(paragraph, chunks[1]);
        }
    }

    let status = Paragraph::new(status_msg.to_string())
        .style(Style::default().fg(Color::Red))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(status, chunks[2])
}
