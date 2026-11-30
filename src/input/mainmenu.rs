use crate::app::{App, Screen};
use crate::board::generator::Difficulty;
use crate::save::game::load_game_state;
use crossterm::event::KeyCode;

pub fn handle_input(app: &mut App) -> std::io::Result<()> {
    if let Some(key) = super::read_key()? {
        if app.show_difficulty_overlay {
            match key.code {
                KeyCode::Char('e') => {
                        app.start_game(Difficulty::Easy);
                    }
                KeyCode::Char('m') => {
                        app.start_game(Difficulty::Medium);
                    }
                KeyCode::Char('h') => {
                        app.start_game(Difficulty::Hard);
                    }
                KeyCode::Esc => {
                        app.show_difficulty_overlay = false;
                    }
                _ => {} 
            }
        } else {
            match key.code {
                KeyCode::Char('c') if load_game_state().is_ok() => {
                    app.load_game();
                }
                KeyCode::Char('n') => {
                    app.show_difficulty_overlay = true;
                }
                KeyCode::Char('s') => app.screen = Screen::Stats,
                KeyCode::Char('q') => {
                    app.running = false;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
