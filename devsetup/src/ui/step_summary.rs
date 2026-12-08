use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
    Frame,
};

use super::widgets::{accent, dim, heading, key_style, panel, rich_spans, selected};
use crate::{app::App, data::Editor, launch, project::Project};

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let editor = app.chosen_editor.unwrap_or(Editor::Neovim);
    let project = app.project.clone().unwrap_or(Project::Skip);

    let [left, right] =
        Layout::horizontal([Constraint::Percentage(42), Constraint::Percentage(58)]).areas(area);

    // --- Escolhas -----------------------------------------------------------
    let choices = vec![
        field("Editor", &format!("{} (comando: `{}`)", editor.name(), editor.command())),
        Line::from(""),
        field("Projeto", &project.title()),
        Line::from(""),
        Line::from(Span::styled("Nada foi alterado ainda. Aperte Esc para voltar e mudar algo.", dim())),
    ];
    frame.render_widget(
        Paragraph::new(choices)
            .wrap(Wrap { trim: true })
            .block(panel("Suas escolhas", false)),
        left,
    );

    // --- Próximos passos ----------------------------------------------------
    let mut steps: Vec<String> = Vec::new();
    if let Some(plan) = project.plan() {
        steps.push(plan);
    }
    steps.push(format!("Abrir o {} (comando `{}`).", editor.name(), editor.command()));

    let mut lines: Vec<Line<'static>> = vec![heading("Em seguida o assistente vai:"), Line::from("")];
    for (i, step) in steps.iter().enumerate() {
        let mut spans = vec![Span::styled(format!("{}. ", i + 1), key_style())];
        spans.extend(rich_spans(step));
        lines.push(Line::from(spans));
    }
    lines.push(Line::from(""));
    lines.push(if launch::command_exists(editor.command()) {
        Line::from(Span::styled(
            format!("[x] {} está instalado.", editor.name()),
            Style::new().fg(Color::Green),
        ))
    } else {
        Line::from(Span::styled(
            format!("[ ] {} não foi encontrado. Instale-o antes, senão ele não vai abrir.", editor.name()),
            Style::new().fg(Color::Yellow),
        ))
    });
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled("  Enter  Confirmar e abrir o editor  ", selected())));

    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: true })
            .block(panel("O que vai acontecer", true)),
        right,
    );
}

fn field(label: &str, value: &str) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!("{label}: "),
        accent().add_modifier(ratatui::style::Modifier::BOLD),
    )];
    spans.extend(rich_spans(value));
    Line::from(spans)
}
