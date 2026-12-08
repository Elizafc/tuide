use std::{
    io::{self, Stderr},
    panic,
};

use ratatui::{
    backend::CrosstermBackend,
    crossterm::{
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    },
    Terminal,
};

use crate::{
    app::App,
    event::{Event, EventLoop, TICK_RATE},
    keymap,
    msg::Msg,
    ui,
};

/// A interface é desenhada no **stderr**, deixando o **stdout** livre
/// para o modo `--print`: `eval "$(devsetup --print)"` continua funcionando.
pub type Tui = Terminal<CrosstermBackend<Stderr>>;

pub fn init() -> io::Result<Tui> {
    enable_raw_mode()?;
    execute!(io::stderr(), EnterAlternateScreen)?;

    // Se o programa der panic, devolve o terminal ao normal antes de imprimir o erro.
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = restore();
        default_hook(info);
    }));

    Terminal::new(CrosstermBackend::new(io::stderr()))
}

pub fn restore() -> io::Result<()> {
    disable_raw_mode()?;
    execute!(io::stderr(), LeaveAlternateScreen)?;
    Ok(())
}

/// Ciclo principal: desenhar -> esperar um evento -> traduzir em `Msg` -> atualizar o estado.
pub fn run(terminal: &mut Tui, app: &mut App) -> io::Result<()> {
    let mut events = EventLoop::new(TICK_RATE);

    while !app.should_quit() {
        terminal.draw(|frame| ui::draw(frame, app))?;

        match events.next()? {
            Event::Key(key) => {
                if let Some(msg) = keymap::translate(app, key) {
                    app.update(msg);
                }
            }
            Event::Tick => app.update(Msg::Tick),
            // Nada a fazer: o próximo `draw` já se ajusta ao novo tamanho do terminal.
            Event::Resize => {}
        }
    }
    Ok(())
}
