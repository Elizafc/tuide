mod app;
mod browser;
mod data;
mod event;
mod keymap;
mod launch;
mod msg;
mod project;
mod tui;
mod ui;

use std::{io, process::ExitCode};

use app::App;

/// Nome exibido no cabeçalho. Troque pelo nome definitivo do projeto.
pub const APP_NAME: &str = "devsetup";

const HELP: &str = "\
Uso: devsetup [--print]

Sem opções, abre o assistente e, ao final, abre o editor escolhido no projeto escolhido.

  --print   Em vez de abrir o editor, imprime a escolha no stdout (DEVSETUP_*),
            para ser lida por um script:  out=$(devsetup --print) && eval \"$out\"
  -h        Mostra esta ajuda.";

fn main() -> io::Result<ExitCode> {
    let print_only = match parse_args() {
        Ok(print_only) => print_only,
        Err(code) => return Ok(code),
    };

    let mut app = App::new();

    let mut terminal = tui::init()?;
    let result = tui::run(&mut terminal, &mut app);
    // Sempre restaura o terminal, mesmo se `run` falhou.
    tui::restore()?;
    result?;

    match app.selection() {
        Some(selection) if print_only => {
            // Contrato com scripts: pares CHAVE='valor' no stdout.
            print!("{}", selection.to_env());
            Ok(ExitCode::SUCCESS)
        }
        Some(selection) => Ok(launch::open_editor(&selection)),
        None => {
            eprintln!("Assistente cancelado. Nada foi alterado.");
            Ok(ExitCode::from(1))
        }
    }
}

/// Devolve `Ok(print_only)` ou `Err(código)` quando o programa deve sair já.
fn parse_args() -> Result<bool, ExitCode> {
    let mut print_only = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--print" => print_only = true,
            "-h" | "--help" => {
                println!("{HELP}");
                return Err(ExitCode::SUCCESS);
            }
            other => {
                eprintln!("Opção desconhecida: {other}\n\n{HELP}");
                return Err(ExitCode::from(2));
            }
        }
    }
    Ok(print_only)
}
