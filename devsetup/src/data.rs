//! Todo o texto informativo fica aqui, separado da lógica e do desenho.
//! Para ajustar um texto ou adicionar um editor, não é preciso mexer na interface.
//!
//! Trechos entre crases (`assim`) são destacados automaticamente na tela.

use crate::app::Step;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Editor {
    Neovim,
    Helix,
}

/// Critérios do comparativo. A ordem aqui é a ordem de `Editor::ratings`.
pub const CRITERIA: [&str; 5] = [
    "Facilidade de aprender",
    "Recursos de fábrica",
    "Personalização",
    "Plugins e extensões",
    "Comunidade e tutoriais",
];

impl Editor {
    pub const ALL: [Editor; 2] = [Editor::Neovim, Editor::Helix];

    pub fn name(self) -> &'static str {
        match self {
            Editor::Neovim => "Neovim",
            Editor::Helix => "Helix",
        }
    }

    /// Identificador estável, usado no contrato com o script de instalação.
    pub fn id(self) -> &'static str {
        match self {
            Editor::Neovim => "neovim",
            Editor::Helix => "helix",
        }
    }

    /// Comando que o estudante digitará no terminal.
    pub fn command(self) -> &'static str {
        match self {
            Editor::Neovim => "nvim",
            Editor::Helix => "hx",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            Editor::Neovim => "Flexível e extensível",
            Editor::Helix => "Simples e completo",
        }
    }

    pub fn about(self) -> &'static [&'static str] {
        match self {
            Editor::Neovim => &[
                "O `Neovim` é um editor de texto moderno que roda dentro do terminal. É uma evolução do famoso Vim e pode ser personalizado em Lua.",
                "É um editor modal: no modo Normal as teclas são comandos (mover, apagar, copiar). Para escrever, aperte `i`; para voltar, `Esc`.",
                "A configuração do projeto já traz tema, autocompletar, avisos de erro (LSP), busca rápida de arquivos e execução de código com um atalho.",
            ],
            Editor::Helix => &[
                "O `Helix` é um editor modal moderno escrito em Rust. Já vem com autocompletar, avisos de erro (LSP) e realce de código funcionando, sem instalar plugins.",
                "Aqui a lógica é: primeiro você seleciona, depois age. Exemplo: `w` seleciona a próxima palavra e `d` apaga o que está selecionado. Você vê o que vai mudar antes de mudar.",
                "Quase não precisa de configuração. Para conferir o suporte a cada linguagem, rode `hx --health` no terminal.",
            ],
        }
    }

    pub fn ideal_for(self) -> &'static str {
        match self {
            Editor::Neovim => {
                "Quem quer um editor que cresce junto com você e não se importa de investir um tempo aprendendo atalhos."
            }
            Editor::Helix => {
                "Quem quer começar a programar logo, com pouca configuração e sem precisar gerenciar plugins."
            }
        }
    }

    pub fn caution(self) -> &'static str {
        match self {
            Editor::Neovim => {
                "O começo é estranho: ele não funciona como um bloco de notas. Reserve 10 minutos para o tutorial interno: digite `:Tutor` e aperte Enter."
            }
            Editor::Helix => {
                "Não tem um ecossistema de plugins como o do Neovim, e os atalhos diferem do Vim. Para o tutorial interno, rode `hx --tutor`."
            }
        }
    }

    pub fn shortcuts(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Editor::Neovim => &[
                ("i", "Digitar texto (modo inserção)"),
                ("Esc", "Voltar ao modo normal"),
                (":w Enter", "Salvar"),
                (":q Enter", "Sair"),
                (":q! Enter", "Sair sem salvar"),
                ("Space e", "Abrir o explorador de arquivos"),
                ("Space f f", "Buscar arquivo pelo nome"),
                ("Space f g", "Buscar texto em todo o projeto"),
                ("Space r f", "Executar o arquivo atual"),
                ("Space u", "Ver histórico de desfazer"),
            ],
            Editor::Helix => &[
                ("i", "Digitar texto (modo inserção)"),
                ("Esc", "Voltar ao modo normal"),
                (":w Enter", "Salvar"),
                (":q Enter", "Sair"),
                (":q! Enter", "Sair sem salvar"),
                ("Space f", "Buscar arquivo pelo nome"),
                ("Space /", "Buscar texto em todo o projeto"),
                ("Space e", "Abrir o explorador de arquivos"),
                ("Space ?", "Lista de todos os comandos"),
                ("g d", "Ir para a definição (LSP)"),
            ],
        }
    }

    /// Notas de 1 a 5, na mesma ordem de `CRITERIA`. São aproximadas, só para orientar.
    pub fn ratings(self) -> [u8; 5] {
        match self {
            Editor::Neovim => [2, 3, 5, 5, 5],
            Editor::Helix => [3, 5, 3, 2, 3],
        }
    }
}

/// Termos explicados na janela de ajuda (tecla `?`).
pub const GLOSSARY: &[(&str, &str)] = &[
    ("Terminal", "Janela onde você digita comandos em vez de clicar. É onde tudo isto acontece."),
    ("Shell", "Programa que lê o que você digita no terminal e executa (bash, zsh, fish)."),
    ("Editor modal", "Editor com \"modos\": em um você navega e dá comandos, em outro você digita texto."),
    ("Repositório", "Pasta de um projeto cujo histórico de mudanças é controlado pelo Git."),
    ("Git", "Ferramenta que guarda o histórico do seu código e permite voltar no tempo."),
    ("Clonar", "Baixar uma cópia de um repositório da internet (GitHub, por exemplo) para o seu computador."),
    ("LSP", "Serviço que dá ao editor autocompletar e avisos de erro específicos de cada linguagem."),
    ("tmux", "Divide o terminal em painéis e janelas e mantém sua sessão viva se você fechar tudo."),
];

/// Dicas que se alternam no rodapé, de acordo com o passo atual.
pub fn tips(step: Step) -> &'static [&'static str] {
    match step {
        Step::Editor => &[
            "Nenhum é \"melhor\": o Neovim premia quem gosta de personalizar, o Helix premia quem quer começar logo.",
            "Os dois têm \"modos\": se você digitar e nada aparecer, aperte `i`. Se se perder, aperte `Esc`.",
            "Dá para mudar de ideia: rode este assistente de novo para instalar o outro editor.",
            "Os dois são leves e rodam bem até em computadores mais antigos.",
            "Use `←` `→` para ver os atalhos e o comparativo de cada editor.",
        ],
        Step::Project => &[
            "Repositório é só uma pasta de projeto com um histórico (`.git`) das suas alterações.",
            "Opções com `...` pedem mais uma informação antes de continuar.",
            "Em `Abrir outra pasta...`, `→` entra numa pasta e `←` volta uma pasta.",
            "Para colar texto no terminal use `Ctrl+Shift+V`. O `Ctrl+V` comum não funciona.",
            "Sem projeto ainda? `Criar novo projeto` é o jeito mais fácil de começar do zero.",
            "Pode pular esta etapa: depois é só abrir qualquer pasta direto pelo editor.",
        ],
        Step::Summary => &[
            "Nada foi alterado ainda. Use `Esc` para voltar e mudar qualquer escolha.",
            "Depois, sempre que quiser abrir o editor, digite o comando dele no terminal (`nvim` ou `hx`).",
            "Para abrir um arquivo: `nvim arquivo.txt` ou `hx arquivo.txt`.",
        ],
    }
}
