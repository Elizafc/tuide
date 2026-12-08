mod overlays;
mod step_editor;
mod step_project;
mod step_summary;
pub mod widgets;

use std::cmp::Ordering;

use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Wrap},
    Frame,
};

use crate::{
    app::{App, Overlay, Step},
    APP_NAME,
};
use widgets::{accent, dim, key_style, rich_spans};

/// Tamanho mínimo para o conteúdo caber sem cortes (um pouco menos que 80x24).
const MIN_WIDTH: u16 = 70;
const MIN_HEIGHT: u16 = 22;

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        draw_too_small(frame, area);
        return;
    }

    let [header, body, tip, keys] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(8),
        Constraint::Length(4),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_header(frame, header, app);
    match app.step {
        Step::Editor => step_editor::draw(frame, body, app),
        Step::Project => step_project::draw(frame, body, app),
        Step::Summary => step_summary::draw(frame, body, app),
    }
    draw_tip(frame, tip, app);
    draw_keys(frame, keys, app);

    // Janelinhas por último, para ficarem por cima de tudo.
    match &mut app.overlay {
        Overlay::None => {}
        Overlay::Help { scroll } => overlays::draw_help(frame, area, scroll),
        Overlay::ConfirmQuit => overlays::draw_confirm_quit(frame, area),
        Overlay::Input(input) => overlays::draw_input(frame, area, input),
        Overlay::Browse(browser) => overlays::draw_browser(frame, area, browser),
    }
}

fn draw_too_small(frame: &mut Frame, area: Rect) {
    let message = format!(
        "Janela pequena demais ({}x{}).\nAumente para pelo menos {MIN_WIDTH}x{MIN_HEIGHT}.",
        area.width, area.height
    );
    frame.render_widget(
        Paragraph::new(message)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true }),
        area,
    );
}

/// "[x] Editor  >  [*] Projeto  >  [ ] Resumo"
fn draw_header(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::bordered()
        .border_style(dim())
        .padding(Padding::horizontal(1))
        .title(Span::styled(
            format!(" {APP_NAME} - Ambiente de desenvolvimento "),
            accent().add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [left, right] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(16)]).areas(inner);

    let mut spans: Vec<Span> = Vec::new();
    for (i, step) in Step::ALL.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled("  >  ", dim()));
        }
        let (mark, style) = match i.cmp(&app.step.index()) {
            Ordering::Less => ("[x]", Style::new().fg(Color::Green)),
            Ordering::Equal => ("[*]", accent().add_modifier(Modifier::BOLD)),
            Ordering::Greater => ("[ ]", dim()),
        };
        spans.push(Span::styled(format!("{mark} {}", step.title()), style));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), left);

    frame.render_widget(
        Paragraph::new(format!("Passo {} de {}", app.step.index() + 1, Step::ALL.len()))
            .style(dim())
            .alignment(Alignment::Right),
        right,
    );
}

fn draw_tip(frame: &mut Frame, area: Rect, app: &App) {
    let mut spans = vec![Span::styled("Dica: ", key_style())];
    spans.extend(rich_spans(app.current_tip()));

    frame.render_widget(
        Paragraph::new(Line::from(spans)).wrap(Wrap { trim: true }).block(
            Block::bordered()
                .title(" Você sabia? ")
                .border_style(dim())
                .padding(Padding::horizontal(1)),
        ),
        area,
    );
}

fn draw_keys(frame: &mut Frame, area: Rect, app: &App) {
    let hints: &[(&str, &str)] = match (&app.overlay, app.step) {
        (Overlay::Help { .. }, _) => &[("↑↓", "Rolar"), ("Esc", "Fechar ajuda")],
        (Overlay::ConfirmQuit, _) => &[("s", "Sim, sair"), ("n", "Continuar")],
        (Overlay::Input(_), _) => &[("Enter", "Confirmar"), ("Esc", "Cancelar"), ("Ctrl+U", "Limpar")],
        (Overlay::Browse(_), _) => &[
            ("↑↓", "Mover"),
            ("→", "Entrar"),
            ("←", "Voltar"),
            ("Enter", "Escolher"),
            ("s", "Esta pasta"),
            ("Esc", "Cancelar"),
        ],
        (Overlay::None, Step::Editor) => &[
            ("↑↓", "Mover"),
            ("Enter", "Escolher"),
            ("Tab", "Seções"),
            ("PgDn", "Rolar"),
            ("?", "Ajuda"),
            ("q", "Sair"),
        ],
        (Overlay::None, Step::Project) => &[
            ("↑↓", "Mover"),
            ("Enter", "Escolher"),
            ("Tab", "Trocar lista"),
            ("Esc", "Voltar"),
            ("?", "Ajuda"),
            ("q", "Sair"),
        ],
        (Overlay::None, Step::Summary) => &[
            ("Enter", "Confirmar"),
            ("Esc", "Voltar"),
            ("?", "Ajuda"),
            ("q", "Sair"),
        ],
    };

    let mut spans: Vec<Span> = Vec::new();
    for (key, description) in hints {
        spans.push(Span::styled(
            format!(" {key} "),
            Style::new().fg(Color::Black).bg(Color::Gray),
        ));
        spans.push(Span::raw(format!(" {description}  ")));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}
