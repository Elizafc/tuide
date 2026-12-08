use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{List, ListItem, Paragraph, Wrap},
    Frame,
};

use super::widgets::{accent, bold, dim, panel, render_scrollable, rich, selected};
use crate::{
    app::{App, Focus},
    project::{pretty_path, Action, PROJECTS_DIR},
};

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let [left, right] =
        Layout::horizontal([Constraint::Length(36), Constraint::Min(30)]).areas(area);
    let [actions_area, repos_area] =
        Layout::vertical([Constraint::Length(7), Constraint::Min(4)]).areas(left);

    draw_actions(frame, actions_area, app);
    draw_repos(frame, repos_area, app);
    draw_details(frame, right, app);
}

/// Lista "Começar", como na tela de boas-vindas do VS Code ou do Zed.
fn draw_actions(frame: &mut Frame, area: Rect, app: &mut App) {
    let focused = app.focus == Focus::Actions;

    let items: Vec<ListItem> = Action::ALL
        .iter()
        .map(|action| ListItem::new(action.label()))
        .collect();

    let list = List::new(items)
        .block(panel("Começar", focused))
        .highlight_style(if focused { selected() } else { Style::default() })
        .highlight_symbol(if focused { "> " } else { "  " });
    frame.render_stateful_widget(list, area, &mut app.action_state);
}

/// Lista "Recentes": repositórios Git achados nas pastas comuns.
fn draw_repos(frame: &mut Frame, area: Rect, app: &mut App) {
    let focused = app.focus == Focus::Repos;
    let block = panel(&format!("Repositórios encontrados ({})", app.repos.len()), focused);

    if app.repos.is_empty() {
        let text = vec![
            rich("Nenhum repositório Git em `~`, `~/projetos`, `~/dev`..."),
            Line::from(""),
            rich("Use `Clonar` ou `Criar novo projeto` ao lado."),
        ];
        frame.render_widget(
            Paragraph::new(text).wrap(Wrap { trim: true }).block(block),
            area,
        );
        return;
    }

    let items: Vec<ListItem> = app
        .repos
        .iter()
        .map(|repo| {
            let parent = repo.path.parent().map(pretty_path).unwrap_or_default();
            ListItem::new(Line::from(vec![
                Span::styled(repo.name.clone(), bold()),
                Span::styled(format!("  {parent}"), dim()),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .highlight_style(if focused { selected() } else { Style::default() })
        .highlight_symbol(if focused { "> " } else { "  " });
    frame.render_stateful_widget(list, area, &mut app.repo_state);
}

/// Explica o item destacado, esteja ele em qualquer das duas listas.
fn draw_details(frame: &mut Frame, area: Rect, app: &mut App) {
    let editor_name = app.chosen_editor.map(|e| e.name()).unwrap_or("editor");
    let mut lines: Vec<Line<'static>> = Vec::new();

    match app.focus {
        Focus::Actions => {
            let action = app.highlighted_action();
            lines.push(Line::from(Span::styled(
                action.label(),
                accent().add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(""));

            for paragraph in action.details() {
                lines.push(rich(paragraph));
                lines.push(Line::from(""));
            }

            match action {
                Action::UseCurrent => {
                    lines.push(Line::from(vec![
                        Span::styled("Pasta: ", bold()),
                        Span::raw(pretty_path(&app.cwd)),
                    ]));
                    lines.push(if app.cwd_is_repo {
                        Line::from(Span::styled(
                            "[x] Já é um repositório Git.",
                            Style::new().fg(Color::Green),
                        ))
                    } else {
                        Line::from(Span::styled(
                            "[ ] Ainda não é um repositório Git (sem problema, dá para iniciar depois).",
                            Style::new().fg(Color::Yellow),
                        ))
                    });
                }
                Action::NewProject => {
                    lines.push(rich(&format!("Será criado em `~/{PROJECTS_DIR}/<nome>`.")));
                }
                _ => {}
            }
        }
        Focus::Repos => {
            if let Some(repo) = app.highlighted_repo() {
                lines.push(Line::from(Span::styled(
                    repo.name.clone(),
                    accent().add_modifier(Modifier::BOLD),
                )));
                lines.push(Line::from(""));
                lines.push(Line::from(vec![
                    Span::styled("Caminho: ", bold()),
                    Span::raw(pretty_path(&repo.path)),
                ]));
                lines.push(Line::from(""));
                lines.push(rich(&format!(
                    "O {editor_name} vai abrir nesta pasta quando a configuração terminar."
                )));
                lines.push(Line::from(""));
                lines.push(rich(
                    "Este é um repositório Git: o histórico das suas alterações já está guardado nele.",
                ));
            }
        }
    }

    let block = panel("Detalhes", false);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    render_scrollable(frame, inner, lines, &mut app.info_scroll);
}
