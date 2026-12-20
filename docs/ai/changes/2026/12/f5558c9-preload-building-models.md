# Carregamento antecipado dos modelos de construção

- Data: 2026-12-20
- Commit: f5558c9
- Domínios: construção, modelos

## Mudança
- Esteira, baú e coletor começam a carregar na inicialização. `BuildingModels` mantém as referências vivas para reaproveitar os modelos nas próximas colocações.
- A construção reserva suas células imediatamente, mas a cena GLB é anexada só quando suas dependências estão prontas. Uma falha de carregamento remove a entidade e libera as células.

## Validação e pendências
- `cargo check` e `git diff --check` passaram. A primeira colocação ainda precisa de conferência visual na GPU.
