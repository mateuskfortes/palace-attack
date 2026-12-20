# Pré-carregamento da animação da esteira

- Data: 2026-12-20
- Commit: 11b371d
- Domínios: construção, animação, assets

## Mudança
- O clip de morph da esteira começa a carregar no `Startup`, junto dos modelos de construção, em vez de esperar a entrada na tela de jogo.

## Validação e pendências
- `cargo check` e `git diff --check` passaram. A colocação inicial precisa de conferência visual em jogo.
