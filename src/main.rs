mod storage;
mod ui;

use crossterm::{
    event::{self, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::{io, time::Duration};
use ui::AppState;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Настройка терминала для TUI
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut state = AppState::Menu;
    let mut input_buffer = String::new();
    let mut status_msg = String::from("Используйте цифры для выбора меню, 'q' для выхода.");

    // Имитируем текущий город устройства (для MVP этого более чем достаточно)
    let current_device_city = String::from("Bishkek");

    // Главный цикл приложения
    loop {
        terminal.draw(|f| {
            ui::draw_ui(f, &state, &input_buffer, &status_msg);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match state {
                    AppState::Menu => match key.code {
                        KeyCode::Char('1') => {
                            state = AppState::Register;
                            input_buffer.clear();
                            status_msg = String::from("Введите пароль для регистрации и нажмите Enter.");
                        }
                        KeyCode::Char('2') => {
                            if storage::load_user().is_none() {
                                status_msg = String::from("Ошибка: пользователь не найден! Сначала зарегистрируйтесь.");
                            } else {
                                state = AppState::Login;
                                input_buffer.clear();
                                status_msg = String::from("Введите ваш пароль для входа.");
                            }
                        }
                        KeyCode::Char('q') => break,
                        _ => {}
                    },
                    AppState::Register => match key.code {
                        KeyCode::Enter => {
                            if input_buffer.is_empty() {
                                status_msg = String::from("Пароль не может быть пустым!");
                            } else {
                                let reg_password = input_buffer.clone();

                                // Сохраняем пользователя и текущий город устройства
                                let user = storage::User {
                                    email: String::from("student@college.ru"),
                                    password_hash: reg_password,
                                    city: current_device_city.clone(),
                                };

                                if storage::save_user(&user).is_ok() {
                                    status_msg = format!("Успешно! Город '{}' сохранен. Нажмите Esc для возврата в меню.", current_device_city);
                                } else {
                                    status_msg = String::from("Ошибка сохранения файла!");
                                }
                                input_buffer.clear();
                            }
                        }
                        KeyCode::Char(c) => {
                            input_buffer.push(c);
                        }
                        KeyCode::Backspace => {
                            input_buffer.pop();
                        }
                        KeyCode::Esc => {
                            state = AppState::Menu;
                            status_msg = String::from("Главное меню.");
                        }
                        _ => {}
                    },
                    AppState::Login => match key.code {
                        KeyCode::Enter => {
                            if let Some(saved_user) = storage::load_user() {
                                // 1. Проверка пароля
                                if input_buffer == saved_user.password_hash {
                                    // 2. Проверка гео-локации
                                    if current_device_city == saved_user.city {
                                        state = AppState::Success;
                                        status_msg = String::from("Доступ разрешен! Нажмите 'q' для выхода.");
                                    } else {
                                        status_msg = format!(
                                            "Ошибка гео! Ожидался {}, а вы в {}",
                                            saved_user.city, current_device_city
                                        );
                                    }
                                } else {
                                    status_msg = String::from("Неверный пароль!");
                                }
                            }
                            input_buffer.clear();
                        }
                        KeyCode::Char(c) => {
                            input_buffer.push(c);
                        }
                        KeyCode::Backspace => {
                            input_buffer.pop();
                        }
                        KeyCode::Esc => {
                            state = AppState::Menu;
                            status_msg = String::from("Главное меню.");
                        }
                        _ => {}
                    },
                    AppState::Success => match key.code {
                        KeyCode::Char('q') => break,
                        _ => {}
                    },
                }
            }
        }
    }

    // Возвращаем нормальный режим терминала при выходе
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}
