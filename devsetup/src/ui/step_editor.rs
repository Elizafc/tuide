use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Cell, List, ListItem, Padding, Paragraph, Row, Table, Tabs, Wrap},
    Frame,
};

use super::widgets::{
    accent, bar, bold, dim, key_line, key_style, panel, render_scrollable, rich, selected,
};
use crate::{
    app::{App, INFO_TABS},
    data::{Editor, CRITERIA},
};

pub fn draw(frame: &mut Frame, area: Rect, app: &mut App) {
    let [left, right] =
        Layout::horizontal([Constraint::Length(28), Constraint::Min(30)]).areas(area);

    draw_chooser(frame, left, app);
    draw_details(frame, right, app);
}

// --- Coluna da esquerda: lista + "não sabe qual escolher?" ------------------

fn draw_chooser(frame: &mut Frame, area: Rect, app: &mut App) {
    let [list_area, help_area] =
        Layout::vertical([Constraint::Length(6), Constraint::Min(0)]).areas(area);

    let items: Vec<ListItem> = Editor::ALL
        .iter()
        .enumerate()
        .map(|(i, editor)| {
            ListItem::new(vec![
                Line::from(vec![
                    Span::raw(format!("{} ", i + 1)),
                    Span::styled(editor.name(), bold()),
                ]),
                Line::from(format!("  {}", editor.tagline())),
            ])
        })
        .collect();

    let list = List::new(items)
        .block(panel("Escolha seu editor", true))
        .highlight_style(selected())
        .highlight_symbol("> ");
    frame.render_stateful_widget(list, list_area, &mut app.editor_state);

    let text = vec![
        Line::from(Span::styled("Não sabe qual escolher?", key_style())),
        rich("Começando do zero? `Helix`."),
        rich("Quer personalizar tudo? `Neovim`."),
        Line::from(Span::styled("Dá para trocar depois.", dim())),
    ];
    frame.render_widget(
        Paragraph::new(text).wrap(Wrap { trim: true }).block(
            Block::bordered()
                .border_style(dim())
                .padding(Padding::horizontal(1)),
        ),
        help_area,
    );
}

// --- Coluna da direita: abas ------------------------------------------------

fn draw_details(frame: &mut Frame, area: Rect, app: &mut App) {
    let editor = app.highlighted_editor();

    let block = panel(&format!("{} ({})", editor.name(), editor.command()), true);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let [tabs_area, content] =
        Layout::vertical([Constraint::Length(2), Constraint::Min(0)]).areas(inner);

    frame.render_widget(
        Tabs::new(INFO_TABS)
            .select(app.info_tab)
            .style(dim())
            .highlight_style(selected())
            .divider(" "),
        tabs_area,
    );

    match app.info_tab {
        0 => draw_about(frame, content, editor, &mut app.info_scroll),
        1 => draw_shortcuts(frame, content, editor, &mut app.info_scroll),
        _ => draw_compare(frame, content, editor),
    }
}

fn labeled(label: &str, color: Color, text: &str) -> Line<'static> {
    let mut spans = vec![Span::styled(
        label.to_string(),
        Style::new().fg(color).add_modifier(Modifier::BOLD),
    )];
    spans.extend(super::widgets::rich_spans(text));
    Line::from(spans)
}

fn draw_about(frame: &mut Frame, area: Rect, editor: Editor, scroll: &mut u16) {
    let mut lines: Vec<Line<'static>> = Vec::new();

    for paragraph in editor.about() {
        lines.push(rich(paragraph));
        lines.push(Line::from(""));
    }
    lines.push(labeled("Ideal para: ", Color::Green, editor.ideal_for()));
    lines.push(Line::from(""));
    lines.push(labeled("Atenção: ", Color::Yellow, editor.caution()));

    render_scrollable(frame, area, lines, scroll);
}

fn draw_shortcuts(frame: &mut Frame, area: Rect, editor: Editor, scroll: &mut u16) {
    let mut lines: Vec<Line<'static>> = vec![
        rich("Aperte as teclas em sequência: `Space f f` = Espaço, depois `f`, depois `f`."),
        Line::from(""),
    ];
    for (key, description) in editor.shortcuts() {
        lines.push(key_line(key, description, 12));
    }

    render_scrollable(frame, area, lines, scroll);
}

fn draw_compare(frame: &mut Frame, area: Rect, editor: Editor) {
    let [table_area, note_area] =
        Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(area);

    let column_style = |is_selected: bool| {
        if is_selected {
            accent().add_modifier(Modifier::BOLD)
        } else {
            dim()
        }
    };
    let neovim_selected = editor == Editor::Neovim;
    let helix_selected = editor == Editor::Helix;

    let header = Row::new([
        Cell::from(""),
        Cell::from("Neovim").style(column_style(neovim_selected)),
        Cell::from("Helix").style(column_style(helix_selected)),
    ])
    .bottom_margin(1);

    let rows = CRITERIA.iter().enumerate().map(|(i, name)| {
        Row::new([
            Cell::from(*name),
            Cell::from(bar(Editor::Neovim.ratings()[i])).style(column_style(neovim_selected)),
            Cell::from(bar(Editor::Helix.ratings()[i])).style(column_style(helix_selected)),
        ])
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(22),
            Constraint::Length(7),
            Constraint::Length(7),
        ],
    )
    .header(header)
    .column_spacing(2);
    frame.render_widget(table, table_area);

    frame.render_widget(
        Paragraph::new("Notas aproximadas, só para orientar. Mais barras = melhor.")
            .style(dim())
            .wrap(Wrap { trim: true }),
        note_area,
    );
}
