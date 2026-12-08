//! Loop de eventos: converte o que o terminal entrega em um `Event` simples.
//!
//! Tudo roda na mesma thread, sem canais. Assim, quando a TUI termina, nada
//! continua lendo o teclado em segundo plano (isso roubaria as teclas do editor
//! ou a senha digitada num `git clone`).

use std::{
    io,
    time::{Duration, Instant},
};

use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, KeyEventKind};

/// Intervalo entre ticks. `app::TICKS_PER_TIP` conta em múltiplos deste valor.
pub const TICK_RATE: Duration = Duration::from_millis(250);

pub enum Event {
    /// Passou um intervalo de `TICK_RATE`. Chega mesmo que o usuário não faça nada.
    Tick,
    /// Uma tecla foi pressionada.
    Key(KeyEvent),
    /// O terminal mudou de tamanho.
    Resize,
}

pub struct EventLoop {
    tick_rate: Duration,
    last_tick: Instant,
}

impl EventLoop {
    pub fn new(tick_rate: Duration) -> Self {
        Self { tick_rate, last_tick: Instant::now() }
    }

    /// Bloqueia até o próximo evento relevante.
    ///
    /// O tick tem prioridade: se já venceu, é entregue antes de qualquer tecla,
    /// então segurar uma tecla não congela as animações.
    pub fn next(&mut self) -> io::Result<Event> {
        loop {
            if self.last_tick.elapsed() >= self.tick_rate {
                self.last_tick = Instant::now();
                return Ok(Event::Tick);
            }

            let timeout = self.tick_rate.saturating_sub(self.last_tick.elapsed());
            if event::poll(timeout)? {
                match event::read()? {
                    // Em alguns sistemas o crossterm envia Press e Release; só o Press importa.
                    CrosstermEvent::Key(key) if key.kind == KeyEventKind::Press => {
                        return Ok(Event::Key(key));
                    }
                    CrosstermEvent::Resize(..) => return Ok(Event::Resize),
                    // Mouse, foco, soltar tecla etc.: ignora e continua esperando.
                    _ => {}
                }
            }
        }
    }
}
