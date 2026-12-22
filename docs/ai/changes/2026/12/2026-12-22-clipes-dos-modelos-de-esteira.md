# Clipes dos modelos de esteira

- Data: 2026-12-22
- Commit: pendente
- Domínios: esteiras, animação, assets

## Mudança

- O carregamento começa na inicialização e mantém uma referência ao GLB de cada segmento. Quando uma cena de esteira fica pronta, a lista de clipes do GLB fornece o grafo de animação usado em jogo e no aquecimento.
- Cada modelo reutiliza seu grafo entre instâncias. Modelos sem clipes ficam estáticos.

## Validação

- O teste sem renderização cobre um modelo estático e um modelo com três clipes tocando em loop.
- Em uma janela virtual no Linux, o aquecimento terminou e uma esteira isolada colocada na partida animou.
