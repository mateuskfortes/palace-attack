# Jogador e câmera da sessão local

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: jogador, câmera, construção, inventário

## Mudança

- `LocalSession` guarda as entidades do jogador e da câmera de primeira pessoa durante a partida. A entrada e a rotação da câmera usam esses IDs. A UI do inventário aponta para essa câmera.
- Prévia, colocação e acesso a baús consultam a mesma mira projetada no plano XZ. `PlaceBuilding` recebe a entidade do jogador e o ponto alvo. O acesso ao baú guarda o par jogador e baú para a tela de transferência.

## Validação e pendências

- O teste de câmera cobre duas câmeras de primeira pessoa e confirma que a entrada afeta apenas o par indicado pela sessão.
- O jogo ainda mantém uma sessão local e uma seleção de construção. A busca do baú ainda usa amostras no plano da grade.
