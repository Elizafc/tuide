# TUI: loop de eventos e máquina de estados

## Visão geral

Cada volta do loop segue o mesmo caminho, e cada etapa vive em um arquivo:

```
terminal ──> Event ──> Msg ──> App::update ──> estado ──> ui::draw
           event.rs  keymap.rs     app.rs                  ui/*.rs
```

| Etapa | Arquivo | Responsabilidade |
| --- | --- | --- |
| `Event` | `src/event.rs` | Lê o terminal e entrega `Key`, `Resize` ou `Tick`. |
| `Msg` | `src/msg.rs`, `src/keymap.rs` | Traduz a tecla em uma intenção (`Up`, `Confirm`, `Cancel`...), conforme o contexto. |
| `update` | `src/app.rs` | Única função que muda o estado. Aplica as transições. |
| `draw` | `src/ui/` | Só lê o estado e desenha. Não decide nada. |

O loop em si está em `tui::run`: desenha, espera um evento, traduz, atualiza.

## Loop de eventos

- Roda numa única thread, sem canais. Quando a TUI termina, nada continua lendo o teclado em segundo plano. Isso importa porque, logo depois, o programa pode rodar `git clone` (que pode pedir senha) e abrir o editor.
- O **tick** acontece a cada 250 ms e tem prioridade sobre as teclas, então segurar uma tecla não congela a tela. Hoje o tick só troca as dicas do rodapé (a cada 40 ticks, 10 s).
- **Resize** apenas provoca um novo desenho; o ratatui ajusta o tamanho sozinho.
- Eventos de mouse, foco e "soltar tecla" são ignorados.

## Estados

O estado tem três eixos independentes:

| Eixo | Valores | Significado |
| --- | --- | --- |
| `step` | `Editor`, `Project`, `Summary` | Tela atual do assistente. |
| `overlay` | `None`, `Help`, `ConfirmQuit`, `Input`, `Browse` | Janela por cima da tela. Enquanto houver uma, só ela recebe mensagens. |
| `status` | `Running`, `Confirmed`, `Cancelled` | Fora de `Running`, o loop termina. |

### Telas

```mermaid
stateDiagram-v2
    [*] --> Editor
    Editor --> Project: Enter (escolhe o editor)
    Project --> Editor: Esc / Backspace
    Project --> Summary: projeto definido
    Summary --> Project: Esc / Backspace
    Summary --> Confirmed: Enter
    Confirmed --> [*]
```

Regras de proteção (`App::go_to`): não se chega a `Project` sem editor escolhido, nem a `Summary` sem editor e projeto. Transições inválidas são ignoradas.

### Janelas sobrepostas

Valem para qualquer tela. Voltar de uma janela não muda o `step`.

```mermaid
stateDiagram-v2
    [*] --> SemJanela
    SemJanela --> Ajuda: ? / F1
    Ajuda --> SemJanela: Esc / Enter / ?
    SemJanela --> ConfirmaSaida: q / Esc no 1º passo / Ctrl+C
    ConfirmaSaida --> SemJanela: n / Esc
    ConfirmaSaida --> Cancelled: s / Ctrl+C de novo
    SemJanela --> CampoDeTexto: Clonar... / Criar novo projeto...
    CampoDeTexto --> SemJanela: Esc
    CampoDeTexto --> SemJanela: Enter com valor válido (vai ao Resumo)
    SemJanela --> NavegadorDePastas: Abrir outra pasta...
    NavegadorDePastas --> SemJanela: Esc
    NavegadorDePastas --> SemJanela: Enter ou s (vai ao Resumo)
    Cancelled --> [*]
```

## Mapa de teclas

| Tecla | Telas | Campo de texto | Navegador de pastas | Confirmação de saída | Ajuda |
| --- | --- | --- | --- | --- | --- |
| `↑` `↓` / `k` `j` | mover | (letra) | mover | | rolar |
| `←` `→` / `h` `l` | trocar aba ou lista | (letra) | voltar / entrar | | |
| `Tab` / `Shift+Tab` | trocar aba ou lista | | | | |
| `PgUp` `PgDn` | rolar texto | | mover 8 | | rolar |
| `1` `2` | escolher editor | (letra) | | | |
| `Enter` | confirmar | confirmar | escolher a destacada | | fechar |
| `Esc` | voltar (no 1º passo, pergunta se quer sair) | cancelar | cancelar | continuar | fechar |
| `Backspace` | voltar | apagar | voltar uma pasta | | |
| `s` | | (letra) | escolher a pasta aberta | sim, sair | |
| `n` | | (letra) | | continuar | |
| `.` | | (letra) | ocultas | | |
| `?` / `F1` | ajuda | (letra) | | | fechar |
| `q` | pedir para sair | (letra) | | | fechar |
| `Ctrl+U` | | limpar campo | | | |
| `Ctrl+C` | pedir para sair (duas vezes sai) | idem | idem | sai de vez | idem |

As teclas ficam todas em `src/keymap.rs`. Para mudar um atalho, só esse arquivo precisa ser editado.

## Como adicionar um passo novo (ex.: Shell)

1. Adicione a variante em `Step` (`app.rs`) e inclua em `Step::ALL`, `index` e `title`.
2. Adicione a regra de pré-condição em `App::go_to`.
3. Crie `update_shell` e chame-o em `update_screen`.
4. Crie a tela em `src/ui/step_shell.rs` e chame-a em `ui::draw`.
5. Se for preciso uma tecla nova, crie uma variante em `Msg` e mapeie em `keymap.rs`.
6. Acrescente um teste em `app.rs` (`cargo test`).
