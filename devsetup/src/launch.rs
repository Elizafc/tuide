//! Depois que o estudante confirma, prepara a pasta do projeto e abre o editor.
//! Usa `exec`: o devsetup é substituído pelo editor, que herda o terminal.

use std::{
    fs, io,
    os::unix::process::CommandExt,
    path::PathBuf,
    process::{Command, ExitCode},
};

use crate::{
    app::Selection,
    project::{home_dir, pretty_path, Project, PROJECTS_DIR},
};

/// Só retorna se algo der errado (se tudo der certo, o processo vira o editor).
pub fn open_editor(selection: &Selection) -> ExitCode {
    let editor = selection.editor;

    // Verifica antes de clonar ou criar qualquer coisa.
    if !command_exists(editor.command()) {
        eprintln!(
            "O {} (comando `{}`) não está instalado neste computador.\n\
             A instalação automática ainda não faz parte do assistente: \
             instale-o pelo gerenciador de pacotes da sua distribuição e rode de novo.",
            editor.name(),
            editor.command()
        );
        return ExitCode::from(1);
    }

    let dir = match prepare(&selection.project) {
        Ok(dir) => dir,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(1);
        }
    };

    if let Some(dir) = &dir {
        if !dir.is_dir() {
            eprintln!("A pasta {} não existe mais.", pretty_path(dir));
            return ExitCode::from(1);
        }
    }

    let mut command = Command::new(editor.command());
    if let Some(dir) = &dir {
        command.current_dir(dir);
        // Abre mostrando a pasta: explorador no Neovim, seletor de arquivos no Helix.
        command.arg(".");
    }

    let error = command.exec();
    eprintln!("Não consegui abrir o {}: {error}", editor.name());
    ExitCode::from(1)
}

/// Garante que a pasta do projeto exista. `None` significa "ficar onde está".
fn prepare(project: &Project) -> Result<Option<PathBuf>, String> {
    match project {
        Project::Skip => Ok(None),
        Project::Current(path) | Project::Existing(path) => Ok(Some(path.clone())),

        Project::CloneUrl { url } => {
            let dest = projects_root()?.join(repo_name_from_url(url));
            if dest.exists() {
                eprintln!(
                    "A pasta {} já existe; vou abrir ela sem clonar de novo.",
                    pretty_path(&dest)
                );
            } else {
                eprintln!("Clonando {url} ...");
                let status = Command::new("git")
                    .arg("clone")
                    .arg(url)
                    .arg(&dest)
                    .status()
                    .map_err(git_error)?;
                if !status.success() {
                    return Err(
                        "O `git clone` falhou. Confira a URL e a sua conexão e tente de novo."
                            .to_string(),
                    );
                }
            }
            Ok(Some(dest))
        }

        Project::NewProject { name } => {
            let dest = projects_root()?.join(name);
            fs::create_dir_all(&dest)
                .map_err(|e| format!("Não consegui criar {}: {e}", pretty_path(&dest)))?;
            if !dest.join(".git").exists() {
                let status = Command::new("git")
                    .arg("init")
                    .current_dir(&dest)
                    .status()
                    .map_err(git_error)?;
                if !status.success() {
                    return Err("O `git init` falhou.".to_string());
                }
            }
            Ok(Some(dest))
        }
    }
}

fn projects_root() -> Result<PathBuf, String> {
    let root = home_dir()
        .ok_or_else(|| "Não consegui descobrir a sua pasta pessoal (variável HOME).".to_string())?
        .join(PROJECTS_DIR);
    fs::create_dir_all(&root)
        .map_err(|e| format!("Não consegui criar {}: {e}", pretty_path(&root)))?;
    Ok(root)
}

fn git_error(error: io::Error) -> String {
    if error.kind() == io::ErrorKind::NotFound {
        "O `git` não está instalado neste computador. Instale-o e rode de novo.".to_string()
    } else {
        format!("Não consegui rodar o git: {error}")
    }
}

/// `https://github.com/ana/app.git` e `git@github.com:ana/app.git` viram `app`.
fn repo_name_from_url(url: &str) -> String {
    let trimmed = url.trim_end_matches('/');
    let last = trimmed
        .rsplit(|c: char| c == '/' || c == ':')
        .next()
        .unwrap_or(trimmed);
    let name = last.strip_suffix(".git").unwrap_or(last);
    if matches!(name, "" | "." | "..") {
        "repositorio".to_string()
    } else {
        name.to_string()
    }
}

/// Procura o comando nas pastas do PATH.
pub fn command_exists(name: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|dir| dir.join(name).is_file())
    })
}
