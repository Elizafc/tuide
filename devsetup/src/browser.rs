//! Navegador de pastas usado em "Abrir outra pasta...".
//! Só guarda estado e lê o disco; o desenho fica em `ui/overlays.rs`.

use std::{
    fs,
    path::{Path, PathBuf},
};

use ratatui::widgets::ListState;

use crate::project::home_dir;

pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    /// A pasta tem um `.git` dentro.
    pub is_repo: bool,
    /// A entrada ".." que sobe um nível.
    pub is_parent: bool,
}

pub struct Browser {
    /// Pasta que está aberta no momento.
    pub dir: PathBuf,
    pub entries: Vec<Entry>,
    pub state: ListState,
    pub show_hidden: bool,
    /// Aviso para o estudante (ex.: sem permissão para ler a pasta).
    pub note: Option<String>,
}

impl Browser {
    pub fn new(start: PathBuf) -> Self {
        let mut browser = Self {
            dir: start,
            entries: Vec::new(),
            state: ListState::default(),
            show_hidden: false,
            note: None,
        };
        browser.reload(None);
        browser
    }

    /// Começa na pasta pessoal; se ela não existir, na pasta atual.
    pub fn start_dir() -> PathBuf {
        home_dir()
            .filter(|path| path.is_dir())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| PathBuf::from("/"))
    }

    /// Relê a pasta aberta. `select` é o nome da entrada a destacar (usado ao voltar).
    fn reload(&mut self, select: Option<&str>) {
        let show_hidden = self.show_hidden;
        let mut entries = Vec::new();
        let mut note = None;

        if let Some(parent) = self.dir.parent() {
            entries.push(Entry {
                name: "..".to_string(),
                path: parent.to_path_buf(),
                is_repo: false,
                is_parent: true,
            });
        }

        match fs::read_dir(&self.dir) {
            Ok(read) => {
                let mut dirs: Vec<Entry> = read
                    .flatten()
                    .filter_map(|item| {
                        let name = item.file_name().to_string_lossy().into_owned();
                        let path = item.path();
                        if (!show_hidden && name.starts_with('.')) || !path.is_dir() {
                            return None;
                        }
                        let is_repo = path.join(".git").exists();
                        Some(Entry { name, path, is_repo, is_parent: false })
                    })
                    .collect();
                dirs.sort_by_key(|entry| entry.name.to_lowercase());
                entries.extend(dirs);
            }
            Err(_) => note = Some("Não tenho permissão para ler esta pasta.".to_string()),
        }

        // Por padrão destaca a primeira pasta de verdade, e não o "..".
        let default_index =
            if entries.first().is_some_and(|e| e.is_parent) && entries.len() > 1 { 1 } else { 0 };
        let index = select
            .and_then(|name| entries.iter().position(|e| e.name == name))
            .unwrap_or(default_index);

        self.state = ListState::default();
        self.state.select(if entries.is_empty() { None } else { Some(index) });
        self.entries = entries;
        self.note = note;
    }

    /// Move o destaque. `wrap` faz a lista dar a volta nas pontas.
    pub fn move_by(&mut self, delta: isize, wrap: bool) {
        let len = self.entries.len();
        if len == 0 {
            return;
        }
        let current = self.state.selected().unwrap_or(0) as isize;
        let next = if wrap {
            (current + delta).rem_euclid(len as isize)
        } else {
            (current + delta).clamp(0, len as isize - 1)
        };
        self.state.select(Some(next as usize));
    }

    /// Pasta destacada, se for uma pasta de verdade (o ".." não conta).
    pub fn selected_dir(&self) -> Option<PathBuf> {
        self.state
            .selected()
            .and_then(|i| self.entries.get(i))
            .filter(|entry| !entry.is_parent)
            .map(|entry| entry.path.clone())
    }

    /// Entra na pasta destacada (ou sobe, se for o "..").
    pub fn enter(&mut self) {
        let (is_parent, path) = match self.state.selected().and_then(|i| self.entries.get(i)) {
            Some(entry) => (entry.is_parent, entry.path.clone()),
            None => return,
        };
        if is_parent {
            self.go_up();
        } else {
            self.dir = path;
            self.reload(None);
        }
    }

    pub fn go_up(&mut self) {
        let Some(parent) = self.dir.parent().map(Path::to_path_buf) else {
            return;
        };
        // Ao voltar, destaca a pasta de onde viemos.
        let came_from = self
            .dir
            .file_name()
            .map(|name| name.to_string_lossy().into_owned());
        self.dir = parent;
        self.reload(came_from.as_deref());
    }

    pub fn toggle_hidden(&mut self) {
        let current = self
            .state
            .selected()
            .and_then(|i| self.entries.get(i))
            .map(|entry| entry.name.clone());
        self.show_hidden = !self.show_hidden;
        self.reload(current.as_deref());
    }
}
