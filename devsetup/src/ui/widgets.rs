//! Peças reutilizáveis. Decisões de compatibilidade com o console Linux (TTY puro):
//! - só as 8/16 cores ANSI (nada de RGB);
//! - bordas simples (┌─┐), que existem em qualquer fonte de console;
//! - sem emojis nem ícones Nerd Font; marcadores em ASCII como `[x]`.

use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap},
    Frame,
};

// --- Estilos ---------------------------------------------------------------

pub fn accent() -> Style {
    Style::new().fg(Color::Cyan)
}

pub fn dim() -> Style {
    Style::new().fg(Color::DarkGray)
}

pub fn bold() -> Style {
    Style::new().add_modifier(Modifier::BOLD)
}

/// Teclas e trechos de código destacados.
pub fn key_style() -> Style {
    Style::new().fg(Color::Yellow).add_modifier(Modifier::BOLD)
}

/// Item selecionado em listas e botões.
pub fn selected() -> Style {
    Style::new()
        .fg(Color::Black)
        .bg(Color::Cyan)
        .add_modifier(Modifier::BOLD)
}

/// Caixa com título; a borda ganha destaque quando o painel tem o foco.
pub fn panel(title: &str, focused: bool) -> Block<'static> {
    Block::bordered()
        .title(format!(" {title} "))
        .border_style(if focused { accent() } else { dim() })
        .padding(Padding::horizontal(1))
}

// --- Texto -----------------------------------------------------------------

/// Transforma `trechos entre crases` em texto destacado.
pub fn rich_spans(text: &str) -> Vec<Span<'static>> {
    text.split('`')
        .enumerate()
        .filter(|(_, part)| !part.is_empty())
        .map(|(i, part)| {
            if i % 2 == 1 {
                Span::styled(part.to_string(), key_style())
            } else {
                Span::raw(part.to_string())
            }
        })
        .collect()
}

pub fn rich(text: &str) -> Line<'static> {
    Line::from(rich_spans(text))
}

pub fn heading(text: &str) -> Line<'static> {
    Line::from(Span::styled(text.to_string(), accent().add_modifier(Modifier::BOLD)))
}

/// Linha "tecla    descrição" com a tecla alinhada em `width` colunas.
pub fn key_line(key: &str, description: &str, width: usize) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{key:<width$}"), key_style()),
        Span::raw(description.to_string()),
    ])
}

/// Barrinha de 5 posições para o comparativo (`███░░`).
pub fn bar(value: u8) -> String {
    let filled = value.min(5) as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(5 - filled))
}

// --- Layout ----------------------------------------------------------------

pub fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

/// Estimativa (com folga) de quantas linhas o texto ocupa depois de quebrado.
/// O ratatui não expõe isso de forma estável, então aproximamos.
pub fn estimate_height(lines: &[Line], width: u16) -> u16 {
    let width = width.max(1) as usize;
    let raw: usize = lines
        .iter()
        .map(|line| line.width().max(1).div_ceil(width))
        .sum();
    (raw + raw / 5 + 1).min(u16::MAX as usize) as u16
}

/// Desenha texto com rolagem e uma barra lateral quando há mais conteúdo que espaço.
/// Corrige `scroll` para nunca passar do fim.
pub fn render_scrollable(frame: &mut Frame, area: Rect, lines: Vec<Line<'static>>, scroll: &mut u16) {
    let [text_area, bar_area] =
        Layout::horizontal([Constraint::Min(0), Constraint::Length(1)]).areas(area);

    let max_scroll = estimate_height(&lines, text_area.width).saturating_sub(text_area.height);
    *scroll = (*scroll).min(max_scroll);

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((*scroll, 0)),
        text_area,
    );

    if max_scroll > 0 {
        let mut state = ScrollbarState::new(max_scroll as usize + 1).position(*scroll as usize);
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(None)
                .end_symbol(None),
            bar_area,
            &mut state,
        );
    }
}
