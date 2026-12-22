# Perímetro de colisão do cenário

- Data: 2026-12-22
- Commit: pendente
- Domínios: mundo, colisão, movimentação

## Mudança

- O cenário registra o perímetro em `MovementBounds` ao entrar na partida e remove esse recurso ao sair.
- O módulo `gameplay/collision.rs` limita o centro do jogador pelo seu raio horizontal, preservando o movimento ao longo das bordas.

## Validação e pendências

- O teste de movimentação usa um retângulo deslocado para verificar o deslizamento na borda e a parada no canto.
- O perímetro atual é retangular. Obstáculos internos e colisões com construções ficam para quando essas regras entrarem no escopo.
