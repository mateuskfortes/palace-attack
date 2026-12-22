# Avisos do Clippy nos sistemas do Bevy

- Data: 2026-12-22
- Commit: pendente
- Domínios: manutenção, Bevy ECS

## Mudança

- A atualização de junções usa uma consulta de esteiras com acessos de leitura e escrita em sequência. As configurações separam a aparência das abas da seleção do foco. A grade de inventário recebe dimensões e ordem dos slots em um único parâmetro de layout.
- Sistemas que ganham clareza com as consultas ou recursos explícitos usam `#[expect]` com justificativa local para os avisos de quantidade de parâmetros ou complexidade do tipo.

## Validação

- `cargo clippy --locked --all-targets -- -D warnings` passa com as exceções locais. A suíte testa junções, animação de esteiras, navegação das configurações e transferências no inventário.
