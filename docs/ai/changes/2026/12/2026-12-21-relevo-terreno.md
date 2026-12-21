# Relevo no terreno

- Data: 2026-12-21
- Commit: pendente
- Domínios: terreno, caminhada, construção

## Mudança

- A área inicial tem piso plano, três elevações arredondadas com patamares de 2 m e 3 m e encostas caminháveis. As malhas são geradas na entrada da partida, uma por chunk de 16 × 16 m.
- Malha, caminhada e mira compartilham as amostras de altura, espaçadas em 1 m, e a mesma diagonal dentro de cada célula. A caminhada acessa as quatro amostras da célula sob o jogador. A mira percorre as células ao longo do raio.
- Cores de vértice formam manchas simples de grama, terra e pedra sem adicionar mapas de textura.
- O pouso considera uma superfície ascendente que o próximo passo vertical atravessa, evitando que o personagem caia abaixo de uma encosta durante o salto.

## Decisões e impactos

- O terreno fica fora do índice de ocupação. Para apoiar um ponto da base, os quatro cantos da célula precisam estar na altura exata da base. Todas as células ocupadas pelo footprint ficam acima do terreno.
- A primeira elevação tem encostas suaves. A amostra de altura representa uma superfície por posição XZ.

## Validação e pendências

- `cargo check` e os 46 testes unitários passaram. Os casos novos cobrem mira na encosta, colocação no patamar, rejeição de construções na inclinação e pouso em declive.
- O teste de movimento cobre um salto que encontra um declive entre frames.
- A conferência visual em jogo fica pendente.
