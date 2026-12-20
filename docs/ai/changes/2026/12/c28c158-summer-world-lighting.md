# Luz de verão na área jogável

- Data: 2026-12-20
- Commit: `c28c158`
- Domínios: mundo, renderização, direção visual

## Mudança
- A luz direcional da área jogável usa uma tonalidade quente, 11.000 lux e sombras para reduzir o aspecto lavado e dar mais volume aos objetos.

## Decisões e impactos
- A iluminação foi ajustada na cena de jogo; os materiais e a paleta do menu permanecem independentes.
- Sombras direcionais podem aumentar o custo de renderização.

## Validação e pendências
- `cargo fmt --check`, `cargo check` e `git diff --check` passaram.
- A aparência precisa de conferência visual no jogo em execução.
