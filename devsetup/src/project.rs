//! Tudo sobre "qual projeto o estudante vai abrir": ações da tela inicial,
//! validação das entradas e descoberta de repositórios Git já existentes.

use std::{
    env, fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// Pasta (dentro de `~`) onde projetos novos e clonados são guardados.
pub const PROJECTS_DIR: &str = "projetos";

/// Pastas (dentro de `~`) onde procuramos repositórios. "" significa o próprio `~`.
const SEARCH_DIRS: &[&str] = &[
    "", "projetos", "projects", "dev", "code", "repos", "git", "src", "Documentos", "Documents",
];

// ---------------------------------------------------------------------------
// Resultado da escolha
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Project {
    /// Pasta em que o terminal estava aberto.
    Current(PathBuf),
    /// Pasta existente (digitada ou escolhida na lista de repositórios).
    Existing(PathBuf),
    /// Repositório remoto que será clonado.
    CloneUrl { url: String },
    /// Projeto novo, a ser criado do zero.
    NewProject { name: String },
    /// Sem projeto por enquanto.
    Skip,
}

impl Project {
    /// Identificador estável, usado no contrato com o script de instalação.
    pub fn action_id(&self) -> &'static str {
        match self {
            Project::Current(_) => "current",
            Project::Existing(_) => "existing",
            Project::CloneUrl { .. } => "clone",
            Project::NewProject { .. } => "new",
            Project::Skip => "skip",
        }
    }

    pub fn value(&self) -> String {
        match self {
            Project::Current(path) | Project::Existing(path) => path.display().to_string(),
            Project::CloneUrl { url } => url.clone(),
            Project::NewProject { name } => name.clone(),
            Project::Skip => String::new(),
        }
    }

    /// Texto curto para a tela de resumo.
    pub fn title(&self) -> String {
        match self {
            Project::Current(path) => format!("Pasta atual (`{}`)", pretty_path(path)),
            Project::Existing(path) => format!("Pasta existente (`{}`)", pretty_path(path)),
            Project::CloneUrl { url } => format!("Clonar `{url}`"),
            Project::NewProject { name } => format!("Novo projeto `{name}`"),
            Project::Skip => "Nenhum por enquanto".to_string(),
        }
    }

    /// O que será feito com o projeto, em linguagem simples.
    pub fn plan(&self) -> Option<String> {
        match self {
            Project::Current(path) | Project::Existing(path) => {
                Some(format!("Entrar na pasta `{}`.", pretty_path(path)))
            }
            Project::CloneUrl { .. } => Some(format!(
                "Clonar o repositório em `~/{PROJECTS_DIR}` (se ainda não estiver lá)."
            )),
            Project::NewProject { name } => Some(format!(
                "Criar `~/{PROJECTS_DIR}/{name}` e iniciar o Git nela."
            )),
            Project::Skip => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Ações da tela "Começar" (estilo tela de boas-vindas de IDE)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    UseCurrent,
    OpenFolder,
    CloneRepo,
    NewProject,
    Skip,
}

impl Action {
    pub const ALL: [Action; 5] = [
        Action::UseCurrent,
        Action::OpenFolder,
        Action::CloneRepo,
        Action::NewProject,
        Action::Skip,
    ];

    /// Opções com "..." pedem mais uma informação (convenção das IDEs).
    pub fn label(self) -> &'static str {
        match self {
            Action::UseCurrent => "Usar a pasta atual",
            Action::OpenFolder => "Abrir outra pasta...",
            Action::CloneRepo => "Clonar repositório...",
            Action::NewProject => "Criar novo projeto...",
            Action::Skip => "Pular por enquanto",
        }
    }

    pub fn details(self) -> &'static [&'static str] {
        match self {
            Action::UseCurrent => &[
                "Usa a pasta em que você está agora no terminal como o seu projeto.",
                "É a opção mais simples se você já abriu o terminal dentro da pasta do seu trabalho.",
            ],
            Action::OpenFolder => &[
                "Abre uma lista de pastas para você navegar pelo computador e escolher a do seu projeto, sem digitar o caminho.",
                "Use `→` para entrar numa pasta, `←` para voltar e `Enter` para escolher. Pastas com `[git]` já são repositórios.",
            ],
            Action::CloneRepo => &[
                "Baixa uma cópia de um repositório que está na internet (GitHub, GitLab...) para o seu computador.",
                "Você precisa da URL dele. No GitHub, clique no botão verde `Code` e copie o endereço HTTPS.",
                "É preciso ter o `git` instalado no computador.",
            ],
            Action::NewProject => &[
                "Cria uma pasta vazia para começar um projeto do zero e já inicia o controle de versão (Git) nela.",
                "Dê um nome curto, sem espaços. Exemplo: `meu-primeiro-app`.",
            ],
            Action::Skip => &[
                "Continua sem escolher um projeto. Você poderá abrir qualquer pasta depois, direto pelo editor.",
                "Boa opção se você só quer instalar e configurar o ambiente agora.",
            ],
        }
    }
}

// ---------------------------------------------------------------------------
// Campos de texto (janelinha que pede caminho, URL ou nome)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InputKind {
    Url,
    Name,
}

impl InputKind {
    pub fn title(self) -> &'static str {
        match self {
            InputKind::Url => " Clonar repositório ",
            InputKind::Name => " Novo projeto ",
        }
    }

    pub fn prompt(self) -> &'static str {
        match self {
            InputKind::Url => "Cole a URL do repositório:",
            InputKind::Name => "Dê um nome ao projeto:",
        }
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            InputKind::Url => "https://github.com/usuario/projeto.git",
            InputKind::Name => "meu-primeiro-app",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            InputKind::Url => "Dica: para colar no terminal use `Ctrl+Shift+V`.",
            InputKind::Name => "Dica: use letras, números, `-` e `_` (sem espaços).",
        }
    }
}

/// Valida o texto digitado e devolve o `Project` correspondente,
/// ou uma mensagem de erro amigável.
pub fn validate(kind: InputKind, raw: &str) -> Result<Project, String> {
    let value = raw.trim();
    if value.is_empty() {
        return Err("Este campo não pode ficar vazio.".to_string());
    }

    match kind {
        InputKind::Url => {
            let known_start = ["https://", "http://", "ssh://", "git://", "git@"]
                .iter()
                .any(|prefix| value.starts_with(prefix));
            if known_start && !value.contains(char::is_whitespace) {
                Ok(Project::CloneUrl { url: value.to_string() })
            } else {
                Err("Isso não parece uma URL de repositório. Exemplo: https://github.com/usuario/projeto.git".to_string())
            }
        }
        InputKind::Name => {
            let valid = !value.starts_with('.')
                && value
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'));
            if valid {
                Ok(Project::NewProject { name: value.to_string() })
            } else {
                Err("Use apenas letras, números, - e _ (sem espaços ou barras).".to_string())
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Descoberta de repositórios
// ---------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct Repo {
    pub name: String,
    pub path: PathBuf,
}

/// Procura repositórios Git um nível abaixo das pastas comuns (`SEARCH_DIRS`).
/// Os mais recentemente alterados aparecem primeiro, como em "Projetos recentes".
pub fn discover_repos() -> Vec<Repo> {
    let Some(home) = home_dir() else {
        return Vec::new();
    };

    let mut found: Vec<(SystemTime, Repo)> = Vec::new();

    for dir in SEARCH_DIRS {
        let Ok(entries) = fs::read_dir(home.join(dir)) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();

            if name.starts_with('.') || !path.is_dir() {
                continue;
            }
            let git_dir = path.join(".git");
            if !git_dir.exists() || found.iter().any(|(_, repo)| repo.path == path) {
                continue;
            }

            let modified = fs::metadata(&git_dir)
                .and_then(|meta| meta.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            found.push((modified, Repo { name, path }));
        }
    }

    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, repo)| repo).take(30).collect()
}

// ---------------------------------------------------------------------------
// Utilitários de caminho
// ---------------------------------------------------------------------------

pub fn home_dir() -> Option<PathBuf> {
    env::var_os("HOME").map(PathBuf::from)
}

/// `/home/ana/projetos/app` vira `~/projetos/app`.
pub fn pretty_path(path: &Path) -> String {
    if let Some(home) = home_dir() {
        if let Ok(rest) = path.strip_prefix(&home) {
            return if rest.as_os_str().is_empty() {
                "~".to_string()
            } else {
                format!("~/{}", rest.display())
            };
        }
    }
    path.display().to_string()
}
