//! Tudo o que pode acontecer na TUI, descrito como **intenção**, sem saber qual tecla a gerou.
//!
//! Fluxo: `Event` (event.rs) -> `Msg` (keymap.rs) -> `App::update` (app.rs).
//! Separar as três etapas deixa a lógica testável sem terminal e permite
//! trocar as teclas sem mexer nas transições de estado.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Passagem do tempo (um tick do loop de eventos).
    Tick,

    // --- Navegação ---------------------------------------------------------
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    /// Próximo painel, aba ou lista (Tab).
    NextPane,
    /// Painel, aba ou lista anterior (Shift+Tab).
    PrevPane,
    /// Atalho numérico para escolher um item (1 a 9).
    Number(u8),

    // --- Fluxo -------------------------------------------------------------
    /// Confirmar o item atual (Enter).
    Confirm,
    /// Voltar ao passo anterior (Backspace).
    Back,
    /// Cancelar ou fechar (Esc).
    Cancel,

    // --- Janelas sobrepostas -------------------------------------------------
    Help,
    /// Pedir para sair (abre a confirmação).
    Quit,
    /// Ctrl+C: pede para sair; repetido, sai de vez.
    Interrupt,
    Yes,
    No,

    // --- Navegador de pastas -------------------------------------------------
    ToggleHidden,
    UseThisDir,

    // --- Campo de texto ------------------------------------------------------
    Char(char),
    Backspace,
    ClearInput,
}
