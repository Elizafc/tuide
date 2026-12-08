//! Estado da TUI e a máquina de estados que o faz evoluir.
//!
//! O estado tem três eixos independentes:
//!
//! - `step`: em qual tela do assistente estamos (Editor -> Projeto -> Resumo);
//! - `overlay`: qual janela está por cima da tela (ajuda, confirmação de saída,
//!   campo de texto, navegador de pastas), ou nenhuma;
//! - `status`: se o assistente continua rodando, foi confirmado ou cancelado.
//!
//! Tudo muda por um único caminho, `App::update(Msg)`. O diagrama completo das
//! transições está em `docs/tui-estados.md`.

use std::path::PathBuf;

use ratatui::widgets::ListState;

use crate::{
    browser::Browser,
    data::{self, Editor},
    msg::Msg,
    project::{self, Action, InputKind, Project, Repo},
};

/// Abas do painel de informações do editor.
pub const INFO_TABS: [&str; 3] = ["Sobre", "Atalhos", "Comparar"];

/// A dica do rodapé troca a cada 40 ticks (40 x 250 ms = 10 s).
const TICKS_PER_TIP: u64 = 40;

// ---------------------------------------------------------------------------
// Estados
// ---------------------------------------------------------------------------

/// Telas do assistente. Para adicionar uma (ex.: Shell, Ambiente), crie a variante
/// aqui, uma tela em `ui/step_*.rs`, um `update_*` abaixo e a regra em `go_to`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Editor,
    Project,
    Summary,
}

impl Step {
    pub const ALL: [Step; 3] = [Step::Editor, Step::Project, Step::Summary];

    pub fn index(self) -> usize {
        match self {
            Step::Editor => 0,
            Step::Project => 1,
            Step::Summary => 2,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Step::Editor => "Editor",
            Step::Project => "Projeto",
            Step::Summary => "Resumo",
        }
    }
}

/// Situação geral do assistente. Fora de `Running`, o loop termina.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Running,
    /// O estudante confirmou o resumo.
    Confirmed,
    /// O estudante saiu sem confirmar.
    Cancelled,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Actions,
    Repos,
}

pub struct InputState {
    pub kind: InputKind,
    pub value: String,
    pub error: Option<String>,
}

impl InputState {
    pub fn new(kind: InputKind) -> Self {
        Self { kind, value: String::new(), error: None }
    }
}

/// Janela por cima da tela atual. Enquanto houver uma, ela recebe todas as mensagens.
#[derive(Default)]
pub enum Overlay {
    #[default]
    None,
    Help { scroll: u16 },
    ConfirmQuit,
    Input(InputState),
    /// Navegador de pastas (ação "Abrir outra pasta...").
    Browse(Browser),
}

// ---------------------------------------------------------------------------
// Resultado final
// ---------------------------------------------------------------------------

pub struct Selection {
    pub editor: Editor,
    pub project: Project,
}

impl Selection {
    /// Formato pensado para scripts (`devsetup --print`):
    ///
    /// ```bash
    /// out=$(devsetup --print) || exit 1
    /// eval "$out"
    /// echo "$DEVSETUP_EDITOR"
    /// ```
    pub fn to_env(&self) -> String {
        format!(
            "DEVSETUP_EDITOR={}\nDEVSETUP_PROJECT_ACTION={}\nDEVSETUP_PROJECT_VALUE={}\n",
            sh_quote(self.editor.id()),
            sh_quote(self.project.action_id()),
            sh_quote(&self.project.value()),
        )
    }
}

fn sh_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

// ---------------------------------------------------------------------------
// App
// ---------------------------------------------------------------------------

pub struct App {
    pub step: Step,
    pub overlay: Overlay,
    pub status: Status,
    /// Ticks recebidos desde o início; alimenta a troca de dicas.
    pub tick_count: u64,

    // Passo 1: editor
    pub editor_state: ListState,
    pub chosen_editor: Option<Editor>,
    pub info_tab: usize,
    /// Rolagem dos painéis de texto (editor e projeto).
    pub info_scroll: u16,

    // Passo 2: projeto
    pub focus: Focus,
    pub action_state: ListState,
    pub repo_state: ListState,
    pub repos: Vec<Repo>,
    pub cwd: PathBuf,
    pub cwd_is_repo: bool,
    pub project: Option<Project>,
}

impl App {
    /// Lê o ambiente real (pasta atual e repositórios do disco).
    pub fn new() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let cwd_is_repo = cwd.join(".git").exists();
        Self::with_context(cwd, cwd_is_repo, project::discover_repos())
    }

    /// Constrói o estado inicial a partir de dados já conhecidos (útil nos testes).
    pub fn with_context(cwd: PathBuf, cwd_is_repo: bool, repos: Vec<Repo>) -> Self {
        let mut repo_state = ListState::default();
        if !repos.is_empty() {
            repo_state.select(Some(0));
        }

        Self {
            step: Step::Editor,
            overlay: Overlay::None,
            status: Status::Running,
            tick_count: 0,

            editor_state: ListState::default().with_selected(Some(0)),
            chosen_editor: None,
            info_tab: 0,
            info_scroll: 0,

            focus: Focus::Actions,
            action_state: ListState::default().with_selected(Some(0)),
            repo_state,
            repos,
            cwd,
            cwd_is_repo,
            project: None,
        }
    }

    // --- Consultas ---------------------------------------------------------

    pub fn should_quit(&self) -> bool {
        self.status != Status::Running
    }

    pub fn highlighted_editor(&self) -> Editor {
        let index = self.editor_state.selected().unwrap_or(0);
        Editor::ALL[index.min(Editor::ALL.len() - 1)]
    }

    pub fn highlighted_action(&self) -> Action {
        let index = self.action_state.selected().unwrap_or(0);
        Action::ALL[index.min(Action::ALL.len() - 1)]
    }

    pub fn highlighted_repo(&self) -> Option<&Repo> {
        self.repo_state.selected().and_then(|i| self.repos.get(i))
    }

    pub fn current_tip(&self) -> &'static str {
        let tips = data::tips(self.step);
        let index = (self.tick_count / TICKS_PER_TIP) as usize % tips.len();
        tips[index]
    }

    /// Só existe depois que o resumo foi confirmado.
    pub fn selection(&self) -> Option<Selection> {
        if self.status != Status::Confirmed {
            return None;
        }
        Some(Selection {
            editor: self.chosen_editor?,
            project: self.project.clone()?,
        })
    }

    // --- Máquina de estados --------------------------------------------------

    /// Único ponto de entrada para mudar o estado.
    pub fn update(&mut self, msg: Msg) {
        // Mensagens que valem em qualquer estado.
        match msg {
            Msg::Tick => {
                self.tick_count = self.tick_count.wrapping_add(1);
                return;
            }
            Msg::Interrupt => {
                if matches!(self.overlay, Overlay::ConfirmQuit) {
                    self.status = Status::Cancelled;
                } else {
                    self.overlay = Overlay::ConfirmQuit;
                }
                return;
            }
            _ => {}
        }

        // Se há uma janela aberta, só ela recebe a mensagem. Cada `update_*` recoloca
        // a janela em `self.overlay` quando ela deve continuar aberta.
        match std::mem::take(&mut self.overlay) {
            Overlay::None => self.update_screen(msg),
            Overlay::Help { scroll } => self.update_help(msg, scroll),
            Overlay::ConfirmQuit => self.update_confirm_quit(msg),
            Overlay::Input(input) => self.update_input(msg, input),
            Overlay::Browse(browser) => self.update_browse(msg, browser),
        }
    }

    // Janelas ------------------------------------------------------------------

    fn update_help(&mut self, msg: Msg, scroll: u16) {
        let scroll = match msg {
            Msg::Cancel | Msg::Confirm | Msg::Help | Msg::Quit => return, // fecha
            Msg::Down => scroll.saturating_add(1),
            Msg::Up => scroll.saturating_sub(1),
            Msg::PageDown => scroll.saturating_add(8),
            Msg::PageUp => scroll.saturating_sub(8),
            _ => scroll,
        };
        self.overlay = Overlay::Help { scroll };
    }

    fn update_confirm_quit(&mut self, msg: Msg) {
        match msg {
            Msg::Yes => self.status = Status::Cancelled,
            Msg::No | Msg::Cancel => {}
            _ => self.overlay = Overlay::ConfirmQuit,
        }
    }

    fn update_input(&mut self, msg: Msg, mut input: InputState) {
        match msg {
            Msg::Cancel => return,
            Msg::Confirm => match project::validate(input.kind, &input.value) {
                Ok(project) => {
                    self.project = Some(project);
                    self.go_to(Step::Summary);
                    return;
                }
                Err(message) => input.error = Some(message),
            },
            Msg::Backspace => {
                input.value.pop();
                input.error = None;
            }
            Msg::ClearInput => {
                input.value.clear();
                input.error = None;
            }
            Msg::Char(c) => {
                input.value.push(c);
                input.error = None;
            }
            _ => {}
        }
        self.overlay = Overlay::Input(input);
    }

    fn update_browse(&mut self, msg: Msg, mut browser: Browser) {
        match msg {
            Msg::Cancel => return,
            Msg::Up => browser.move_by(-1, true),
            Msg::Down => browser.move_by(1, true),
            Msg::PageUp => browser.move_by(-8, false),
            Msg::PageDown => browser.move_by(8, false),
            Msg::Right => browser.enter(),
            Msg::Left => browser.go_up(),
            Msg::ToggleHidden => browser.toggle_hidden(),
            // Escolhe a pasta que está aberta no momento.
            Msg::UseThisDir => {
                self.choose_existing(browser.dir.clone());
                return;
            }
            // Escolhe a pasta destacada; se for o ".." ou não houver nada, apenas volta.
            Msg::Confirm => match browser.selected_dir() {
                Some(path) => {
                    self.choose_existing(path);
                    return;
                }
                None => browser.go_up(),
            },
            _ => {}
        }
        self.overlay = Overlay::Browse(browser);
    }

    // Telas --------------------------------------------------------------------

    fn update_screen(&mut self, msg: Msg) {
        match msg {
            Msg::Help => self.overlay = Overlay::Help { scroll: 0 },
            Msg::Quit => self.overlay = Overlay::ConfirmQuit,
            _ => match self.step {
                Step::Editor => self.update_editor(msg),
                Step::Project => self.update_project(msg),
                Step::Summary => self.update_summary(msg),
            },
        }
    }

    fn update_editor(&mut self, msg: Msg) {
        match msg {
            Msg::Up => {
                move_selection(&mut self.editor_state, Editor::ALL.len(), -1);
                self.info_scroll = 0;
            }
            Msg::Down => {
                move_selection(&mut self.editor_state, Editor::ALL.len(), 1);
                self.info_scroll = 0;
            }
            Msg::Number(n) => {
                let index = (n as usize).wrapping_sub(1);
                if index < Editor::ALL.len() {
                    self.editor_state.select(Some(index));
                    self.info_scroll = 0;
                }
            }
            Msg::Right | Msg::NextPane => self.change_tab(1),
            Msg::Left | Msg::PrevPane => self.change_tab(-1),
            Msg::PageDown => self.info_scroll = self.info_scroll.saturating_add(5),
            Msg::PageUp => self.info_scroll = self.info_scroll.saturating_sub(5),
            Msg::Confirm => {
                self.chosen_editor = Some(self.highlighted_editor());
                self.go_to(Step::Project);
            }
            // No primeiro passo não há para onde voltar: pergunta se quer sair.
            Msg::Cancel => self.overlay = Overlay::ConfirmQuit,
            _ => {}
        }
    }

    fn update_project(&mut self, msg: Msg) {
        match msg {
            Msg::Up => {
                self.move_in_focus(-1);
                self.info_scroll = 0;
            }
            Msg::Down => {
                self.move_in_focus(1);
                self.info_scroll = 0;
            }
            Msg::Left | Msg::Right | Msg::NextPane | Msg::PrevPane => {
                self.toggle_focus();
                self.info_scroll = 0;
            }
            Msg::PageDown => self.info_scroll = self.info_scroll.saturating_add(5),
            Msg::PageUp => self.info_scroll = self.info_scroll.saturating_sub(5),
            Msg::Confirm => self.confirm_project_choice(),
            Msg::Back | Msg::Cancel => self.go_to(Step::Editor),
            _ => {}
        }
    }

    fn update_summary(&mut self, msg: Msg) {
        match msg {
            Msg::Confirm if self.chosen_editor.is_some() && self.project.is_some() => {
                self.status = Status::Confirmed;
            }
            Msg::Back | Msg::Cancel => self.go_to(Step::Project),
            _ => {}
        }
    }

    // --- Transições e ajudantes ------------------------------------------------

    /// Troca de tela. Transições inválidas são ignoradas: não se chega ao
    /// Projeto sem editor, nem ao Resumo sem editor e projeto.
    fn go_to(&mut self, step: Step) {
        let allowed = match step {
            Step::Editor => true,
            Step::Project => self.chosen_editor.is_some(),
            Step::Summary => self.chosen_editor.is_some() && self.project.is_some(),
        };
        if allowed {
            self.step = step;
            self.info_scroll = 0;
        }
    }

    fn choose_existing(&mut self, path: PathBuf) {
        self.project = Some(Project::Existing(path));
        self.go_to(Step::Summary);
    }

    fn change_tab(&mut self, delta: isize) {
        let len = INFO_TABS.len() as isize;
        self.info_tab = (self.info_tab as isize + delta).rem_euclid(len) as usize;
        self.info_scroll = 0;
    }

    fn move_in_focus(&mut self, delta: isize) {
        match self.focus {
            Focus::Actions => move_selection(&mut self.action_state, Action::ALL.len(), delta),
            Focus::Repos => move_selection(&mut self.repo_state, self.repos.len(), delta),
        }
    }

    fn toggle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Actions if !self.repos.is_empty() => Focus::Repos,
            _ => Focus::Actions,
        };
    }

    fn confirm_project_choice(&mut self) {
        match self.focus {
            Focus::Repos => {
                let path = self.highlighted_repo().map(|repo| repo.path.clone());
                if let Some(path) = path {
                    self.choose_existing(path);
                }
            }
            Focus::Actions => match self.highlighted_action() {
                Action::UseCurrent => {
                    self.project = Some(Project::Current(self.cwd.clone()));
                    self.go_to(Step::Summary);
                }
                Action::Skip => {
                    self.project = Some(Project::Skip);
                    self.go_to(Step::Summary);
                }
                Action::OpenFolder => {
                    self.overlay = Overlay::Browse(Browser::new(Browser::start_dir()));
                }
                Action::CloneRepo => self.overlay = Overlay::Input(InputState::new(InputKind::Url)),
                Action::NewProject => self.overlay = Overlay::Input(InputState::new(InputKind::Name)),
            },
        }
    }
}

/// Move a seleção de uma lista com "volta ao começo" nas pontas.
fn move_selection(state: &mut ListState, len: usize, delta: isize) {
    if len == 0 {
        return;
    }
    let current = state.selected().unwrap_or(0) as isize;
    let next = (current + delta).rem_euclid(len as isize) as usize;
    state.select(Some(next));
}

// ---------------------------------------------------------------------------
// Testes das transições (rodam sem terminal: `cargo test`)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::with_context(PathBuf::from("/tmp/projeto"), false, Vec::new())
    }

    fn send(app: &mut App, msgs: &[Msg]) {
        for &msg in msgs {
            app.update(msg);
        }
    }

    #[test]
    fn fluxo_completo_ate_confirmar() {
        let mut app = app();
        assert_eq!(app.step, Step::Editor);

        send(&mut app, &[Msg::Down, Msg::Confirm]); // escolhe o Helix
        assert_eq!(app.step, Step::Project);
        assert_eq!(app.chosen_editor, Some(Editor::Helix));

        // A lista dá a volta: Up no primeiro item leva a "Pular por enquanto".
        send(&mut app, &[Msg::Up, Msg::Confirm]);
        assert_eq!(app.step, Step::Summary);
        assert_eq!(app.project, Some(Project::Skip));

        app.update(Msg::Confirm);
        assert_eq!(app.status, Status::Confirmed);
        assert!(app.should_quit());

        let selection = app.selection().expect("seleção confirmada");
        assert_eq!(selection.editor, Editor::Helix);
        assert_eq!(selection.project, Project::Skip);
    }

    #[test]
    fn voltar_retorna_um_passo_sem_perder_a_escolha() {
        let mut app = app();
        send(&mut app, &[Msg::Confirm, Msg::Back]);
        assert_eq!(app.step, Step::Editor);
        assert_eq!(app.chosen_editor, Some(Editor::Neovim));
    }

    #[test]
    fn nao_chega_ao_resumo_sem_escolher_projeto() {
        let mut app = app();

        app.go_to(Step::Project); // sem editor escolhido
        assert_eq!(app.step, Step::Editor);

        app.update(Msg::Confirm); // escolhe o editor e vai para Projeto
        app.go_to(Step::Summary); // ainda sem projeto
        assert_eq!(app.step, Step::Project);
    }

    #[test]
    fn selection_so_existe_depois_de_confirmar() {
        let mut app = app();
        send(&mut app, &[Msg::Confirm, Msg::Up, Msg::Confirm]);
        assert_eq!(app.step, Step::Summary);
        assert!(app.selection().is_none());
    }

    #[test]
    fn sair_pede_confirmacao() {
        let mut app = app();

        app.update(Msg::Cancel); // Esc no primeiro passo
        assert!(matches!(app.overlay, Overlay::ConfirmQuit));
        app.update(Msg::No);
        assert!(matches!(app.overlay, Overlay::None));
        assert!(!app.should_quit());

        send(&mut app, &[Msg::Quit, Msg::Yes]);
        assert_eq!(app.status, Status::Cancelled);
        assert!(app.selection().is_none());
    }

    #[test]
    fn ctrl_c_duas_vezes_sai_de_vez() {
        let mut app = app();
        app.update(Msg::Interrupt);
        assert!(matches!(app.overlay, Overlay::ConfirmQuit));
        assert!(!app.should_quit());

        app.update(Msg::Interrupt);
        assert!(app.should_quit());
    }

    #[test]
    fn ajuda_abre_e_fecha_sem_mudar_de_passo() {
        let mut app = app();
        app.update(Msg::Help);
        assert!(matches!(app.overlay, Overlay::Help { .. }));

        app.update(Msg::Cancel);
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.step, Step::Editor);
    }

    #[test]
    fn janela_aberta_bloqueia_a_tela_de_tras() {
        let mut app = app();
        send(&mut app, &[Msg::Help, Msg::Confirm]); // Enter fecha a ajuda
        assert_eq!(app.step, Step::Editor); // e não escolheu o editor
        assert!(app.chosen_editor.is_none());
    }

    #[test]
    fn campo_de_url_valida_antes_de_avancar() {
        let mut app = app();
        // Editor -> Projeto -> "Clonar repositório..."
        send(&mut app, &[Msg::Confirm, Msg::Down, Msg::Down, Msg::Confirm]);
        assert!(matches!(app.overlay, Overlay::Input(_)));

        for c in "abc".chars() {
            app.update(Msg::Char(c));
        }
        app.update(Msg::Confirm);
        match &app.overlay {
            Overlay::Input(input) => assert!(input.error.is_some()),
            _ => panic!("o campo deveria continuar aberto com a mensagem de erro"),
        }
        assert_eq!(app.step, Step::Project);

        app.update(Msg::ClearInput);
        for c in "https://github.com/ana/app.git".chars() {
            app.update(Msg::Char(c));
        }
        app.update(Msg::Confirm);

        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.step, Step::Summary);
        assert_eq!(
            app.project,
            Some(Project::CloneUrl { url: "https://github.com/ana/app.git".to_string() })
        );
    }

    #[test]
    fn esc_fecha_o_campo_sem_escolher_nada() {
        let mut app = app();
        send(&mut app, &[Msg::Confirm, Msg::Down, Msg::Down, Msg::Confirm, Msg::Cancel]);
        assert!(matches!(app.overlay, Overlay::None));
        assert_eq!(app.step, Step::Project);
        assert!(app.project.is_none());
    }

    #[test]
    fn navegador_escolhe_a_pasta_aberta() {
        let root = std::env::temp_dir().join(format!("devsetup-teste-{}", std::process::id()));
        std::fs::create_dir_all(root.join("a")).unwrap();

        let mut app = app();
        app.update(Msg::Confirm); // vai para o passo Projeto
        app.overlay = Overlay::Browse(Browser::new(root.clone()));

        send(&mut app, &[Msg::Right, Msg::UseThisDir]); // entra em "a" e escolhe
        assert_eq!(app.step, Step::Summary);
        assert_eq!(app.project, Some(Project::Existing(root.join("a"))));

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_dica_troca_com_o_passar_dos_ticks() {
        let mut app = app();
        let first = app.current_tip();
        for _ in 0..TICKS_PER_TIP {
            app.update(Msg::Tick);
        }
        assert_ne!(app.current_tip(), first);
    }
}
