# Ferramentas modulares por jogador

- Data: 2026-12-23
- Commit: pendente
- Domínios: controles, jogador, construção, demolição

## Mudança

- A ferramenta ativa e o estado de construção agora são componentes do jogador. A seleção comum encaminha o uso para módulos independentes de construção e demolição.
- Construção mantém seus atalhos de peça e rotação e sua prévia em módulo próprio. Construção e demolição enviam comandos identificados pela entidade do jogador.

## Decisões e impactos

- Uma ferramenta nova deve ganhar seu próprio módulo em `screens/in_game/build_controls/`, registrar seu `ToolId` e botão e reagir ao evento comum de uso. Estado, atalhos e apresentação específicos ficam no módulo da ferramenta.
- O controlador comum mantém seleção, ciclo entre ferramentas e uso primário. A ordem dos eventos garante que seleção e rotação sejam aplicadas antes do uso no mesmo quadro.

## Validação e pendências

- `cargo test --bin palace-attack`: 71 testes passaram.
- `cargo check`, `cargo fmt --check` e `git diff --check` passaram.
- A estrutura não adiciona ferramentas além de Construção e Demolição.
