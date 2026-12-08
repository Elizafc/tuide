use ratatui::{
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Clear, List, ListItem, Padding, Paragraph, Wrap},
    Frame,
};

use super::widgets::{
    accent, bold, centered_rect, dim, estimate_height, heading, key_line, key_style, rich,
    rich_spans, selected,
};
use crate::{app::InputState, browser::Browser, data::GLOSSARY, project::pretty_path};

// ---------------------------------------------------------------------------
// Ajuda (tecla ?)
// ---------------------------------------------------------------------------

pub fn draw_help(frame: &mut Frame, area: Rect, scroll: &mut u16) {
    let popup = centered_rect(
        area.width.saturating_sub(8).min(90),
        area.height.saturating_sub(4),
        area,
    );
    frame.render_widget(Clear, popup);

    let lines = help_lines();
    let probe = Block::bordered().padding(Padding::horizontal(1));
    let inner = probe.inner(popup);

    let max_scroll = estimate_height(&lines, inner.width).saturating_sub(inner.height);
    *scroll = (*scroll).min(max_scroll);

    let title = if max_scroll > 0 {
        " Ajuda (↑↓ para rolar) "
    } else {
        " Ajuda "
    };
    let block = probe.title(title).border_style(accent());

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((*scroll, 0))
            .block(block),
        popup,
    );
}

fn help_lines() -> Vec<Line<'static>> {
    let mut lines = vec![heading("Como navegar")];

    for (key, description) in [
        ("↑ ↓  ou  j k", "mover entre as opções"),
        ("Enter", "confirmar a opção selecionada"),
        ("Esc", "voltar ao passo anterior"),
        ("Tab  ou  ← →", "alternar entre seções e painéis"),
        ("PgUp PgDn", "rolar textos longos"),
        ("?", "abrir e fechar esta ajuda"),
        ("q", "sair do assistente"),
    ] {
        lines.push(key_line(key, description, 16));
    }

    lines.push(Line::from(""));
    lines.push(heading("Primeira vez no terminal?"));
    for tip in [
        "Aqui não há mouse: tudo é feito pelo teclado.",
        "Para colar texto use `Ctrl+Shift+V`. O `Ctrl+V` comum não funciona no terminal.",
        "`Ctrl+C` cancela quase qualquer coisa. Se algo parecer travado, tente `Esc`.",
        "Nada é alterado enquanto você não confirmar o último passo.",
    ] {
        let mut spans = vec![Span::styled("- ", dim())];
        spans.extend(rich_spans(tip));
        lines.push(Line::from(spans));
    }

    lines.push(Line::from(""));
    lines.push(heading("Glossário rápido"));
    for (term, definition) in GLOSSARY {
        lines.push(Line::from(vec![
            Span::styled(format!("{term}: "), key_style()),
            Span::raw(definition.to_string()),
        ]));
    }

    lines
}

// ---------------------------------------------------------------------------
// Confirmação de saída
// ---------------------------------------------------------------------------

pub fn draw_confirm_quit(frame: &mut Frame, area: Rect) {
    let popup = centered_rect(48, 8, area);
    frame.render_widget(Clear, popup);

    let text = vec![
        Line::from(""),
        Line::from(Span::styled("Sair do assistente?", bold())),
        Line::from("Nada foi alterado até agora."),
        Line::from(""),
        Line::from(vec![
            Span::styled(" s ", selected()),
            Span::raw(" Sim, sair     "),
            Span::styled(" n ", selected()),
            Span::raw(" Não, continuar"),
        ]),
    ];

    frame.render_widget(
        Paragraph::new(text).alignment(Alignment::Center).block(
            Block::bordered()
                .title(" Confirmar ")
                .border_style(Style::new().fg(Color::Yellow)),
        ),
        popup,
    );
}

// ---------------------------------------------------------------------------
// Campo de texto (caminho, URL ou nome)
// ---------------------------------------------------------------------------

pub fn draw_input(frame: &mut Frame, area: Rect, input: &InputState) {
    let popup = centered_rect(64, 13, area);
    frame.render_widget(Clear, popup);

    let block = Block::bordered()
        .title(input.kind.title())
        .border_style(accent())
        .padding(Padding::horizontal(1));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    let [prompt, field, hint, error, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(3),
        Constraint::Length(2),
        Constraint::Length(2),
        Constraint::Min(1),
    ])
    .areas(inner);

    frame.render_widget(Paragraph::new(Span::styled(input.kind.prompt(), bold())), prompt);

    // Caixa do texto
    let border = if input.error.is_some() {
        Style::new().fg(Color::Red)
    } else {
        accent()
    };
    let field_block = Block::bordered().border_style(border);
    let field_inner = field_block.inner(field);
    frame.render_widget(field_block, field);

    if input.value.is_empty() {
        frame.render_widget(
            Paragraph::new(input.kind.placeholder()).style(dim()),
            field_inner,
        );
        frame.set_cursor_position((field_inner.x, field_inner.y));
    } else {
        // Se o texto for maior que a caixa, mostra o final (onde está o cursor).
        let max_visible = field_inner.width.saturating_sub(1) as usize;
        let chars: Vec<char> = input.value.chars().collect();
        let start = chars.len().saturating_sub(max_visible);
        let visible: String = chars[start..].iter().collect();
        let cursor_x = field_inner.x + visible.chars().count() as u16;

        frame.render_widget(Paragraph::new(visible), field_inner);
        frame.set_cursor_position((cursor_x, field_inner.y));
    }

    frame.render_widget(
        Paragraph::new(rich(input.kind.hint())).wrap(Wrap { trim: true }),
        hint,
    );

    if let Some(message) = &input.error {
        frame.render_widget(
            Paragraph::new(Span::styled(message.clone(), Style::new().fg(Color::Red)))
                .wrap(Wrap { trim: true }),
            error,
        );
    }

    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(" Enter ", selected()),
            Span::raw(" Confirmar   "),
            Span::styled(" Esc ", selected()),
            Span::raw(" Cancelar"),
        ])),
        footer,
    );
}

// ---------------------------------------------------------------------------
// Navegador de pastas ("Abrir outra pasta...")
// ---------------------------------------------------------------------------

pub fn draw_browser(frame: &mut Frame, area: Rect, browser: &mut Browser) {
    let popup = centered_rect(
        area.width.saturating_sub(8).min(80),
        area.height.saturating_sub(4),
        area,
    );
    frame.render_widget(Clear, popup);

    let block = Block::bordered()
        .title(" Escolher pasta ")
        .border_style(accent())
        .padding(Padding::horizontal(1));
    let inner = block.inner(popup);
    frame.render_widget(block, popup);

    let [path_area, list_area, hints_area] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(3),
        Constraint::Length(3),
    ])
    .areas(inner);

    // Onde estou
    let hidden = if browser.show_hidden { "mostrando" } else { "ocultando" };
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("Pasta: ", bold()),
            Span::styled(pretty_path(&browser.dir), key_style()),
            Span::styled(format!("   (pastas ocultas: {hidden})"), dim()),
        ]))
        .wrap(Wrap { trim: true }),
        path_area,
    );

    // Subpastas
    let items: Vec<ListItem> = browser
        .entries
        .iter()
        .map(|entry| {
            if entry.is_parent {
                ListItem::new(Line::from(".. (voltar)"))
            } else {
                let mut spans = vec![Span::raw(format!("{}/", entry.name))];
                if entry.is_repo {
                    spans.push(Span::styled("  [git]", Style::new().fg(Color::Green)));
                }
                ListItem::new(Line::from(spans))
            }
        })
        .collect();

    let list = List::new(items)
        .block(Block::bordered().border_style(dim()))
        .highlight_style(selected())
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, list_area, &mut browser.state);

    // Aviso (se houver) + atalhos
    let only_parent = browser.entries.iter().all(|entry| entry.is_parent);
    let message = browser.note.clone().or_else(|| {
        only_parent
            .then(|| "Nenhuma subpasta aqui. Use `s` para escolher esta pasta.".to_string())
    });

    let mut lines: Vec<Line<'static>> = Vec::new();
    if let Some(message) = message {
        lines.push(rich(&message));
    }
    lines.push(rich(
        "`→` entrar  `←` voltar  `Enter` escolher a destacada  `s` escolher a pasta aberta  `.` pastas ocultas",
    ));
    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), hints_area);
}
