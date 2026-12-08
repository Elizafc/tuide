//! Único lugar que conhece as teclas. O resto do programa só fala em `Msg`.
//!
//! O significado de uma tecla depende do contexto (a janela aberta no momento):
//! no campo de texto, `q` é a letra q; nas telas, `q` pede para sair.

use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    app::{App, Overlay},
    msg::Msg,
};

pub fn translate(app: &App, key: KeyEvent) -> Option<Msg> {
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);

    // Ctrl+C vale em qualquer contexto.
    if ctrl && key.code == KeyCode::Char('c') {
        return Some(Msg::Interrupt);
    }

    // O campo de texto precisa receber as letras como letras.
    if let Overlay::Input(_) = &app.overlay {
        return text_input(key.code, ctrl, alt);
    }

    // Nos demais contextos, Ctrl/Alt + letra não é atalho nosso.
    if ctrl || alt {
        return None;
    }

    match &app.overlay {
        Overlay::None => screen(key.code),
        Overlay::Help { .. } => help(key.code),
        Overlay::ConfirmQuit => confirm_quit(key.code),
        Overlay::Browse(_) => browse(key.code),
        Overlay::Input(_) => None,
    }
}

fn screen(code: KeyCode) -> Option<Msg> {
    Some(match code {
        KeyCode::Up | KeyCode::Char('k') => Msg::Up,
        KeyCode::Down | KeyCode::Char('j') => Msg::Down,
        KeyCode::Left | KeyCode::Char('h') => Msg::Left,
        KeyCode::Right | KeyCode::Char('l') => Msg::Right,
        KeyCode::PageUp => Msg::PageUp,
        KeyCode::PageDown => Msg::PageDown,
        KeyCode::Tab => Msg::NextPane,
        KeyCode::BackTab => Msg::PrevPane,
        KeyCode::Enter => Msg::Confirm,
        KeyCode::Esc => Msg::Cancel,
        KeyCode::Backspace => Msg::Back,
        KeyCode::Char(c @ '1'..='9') => Msg::Number(c as u8 - b'0'),
        KeyCode::Char('?') | KeyCode::F(1) => Msg::Help,
        KeyCode::Char('q') => Msg::Quit,
        _ => return None,
    })
}

fn help(code: KeyCode) -> Option<Msg> {
    Some(match code {
        KeyCode::Esc | KeyCode::Enter | KeyCode::F(1) | KeyCode::Char('?' | 'q') => Msg::Cancel,
        KeyCode::Down | KeyCode::Char('j') => Msg::Down,
        KeyCode::Up | KeyCode::Char('k') => Msg::Up,
        KeyCode::PageDown => Msg::PageDown,
        KeyCode::PageUp => Msg::PageUp,
        _ => return None,
    })
}

fn confirm_quit(code: KeyCode) -> Option<Msg> {
    Some(match code {
        KeyCode::Char('s' | 'S' | 'y' | 'Y') => Msg::Yes,
        KeyCode::Char('n' | 'N') | KeyCode::Esc => Msg::No,
        _ => return None,
    })
}

fn browse(code: KeyCode) -> Option<Msg> {
    Some(match code {
        KeyCode::Up | KeyCode::Char('k') => Msg::Up,
        KeyCode::Down | KeyCode::Char('j') => Msg::Down,
        KeyCode::PageUp => Msg::PageUp,
        KeyCode::PageDown => Msg::PageDown,
        KeyCode::Right | KeyCode::Char('l') => Msg::Right,
        KeyCode::Left | KeyCode::Char('h') | KeyCode::Backspace => Msg::Left,
        KeyCode::Enter => Msg::Confirm,
        KeyCode::Esc => Msg::Cancel,
        KeyCode::Char('.') => Msg::ToggleHidden,
        KeyCode::Char('s') => Msg::UseThisDir,
        _ => return None,
    })
}

fn text_input(code: KeyCode, ctrl: bool, alt: bool) -> Option<Msg> {
    match code {
        KeyCode::Esc => Some(Msg::Cancel),
        KeyCode::Enter => Some(Msg::Confirm),
        KeyCode::Backspace => Some(Msg::Backspace),
        KeyCode::Char('u') if ctrl => Some(Msg::ClearInput),
        KeyCode::Char(c) if !ctrl && !alt => Some(Msg::Char(c)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::{app::InputState, project::InputKind};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn app() -> App {
        App::with_context(PathBuf::from("/tmp"), false, Vec::new())
    }

    #[test]
    fn q_sai_nas_telas_mas_e_letra_no_campo_de_texto() {
        let mut app = app();
        assert_eq!(translate(&app, key(KeyCode::Char('q'))), Some(Msg::Quit));

        app.overlay = Overlay::Input(InputState::new(InputKind::Name));
        assert_eq!(translate(&app, key(KeyCode::Char('q'))), Some(Msg::Char('q')));
    }

    #[test]
    fn ctrl_c_interrompe_em_qualquer_contexto() {
        let ctrl_c = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);

        let mut app = app();
        assert_eq!(translate(&app, ctrl_c), Some(Msg::Interrupt));

        app.overlay = Overlay::Input(InputState::new(InputKind::Url));
        assert_eq!(translate(&app, ctrl_c), Some(Msg::Interrupt));
    }

    #[test]
    fn ctrl_mais_letra_nao_navega() {
        let ctrl_j = KeyEvent::new(KeyCode::Char('j'), KeyModifiers::CONTROL);
        assert_eq!(translate(&app(), ctrl_j), None);
    }

    #[test]
    fn numeros_viram_atalhos_de_escolha() {
        assert_eq!(translate(&app(), key(KeyCode::Char('2'))), Some(Msg::Number(2)));
    }
}
