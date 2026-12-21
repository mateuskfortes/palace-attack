# Aquecimento em cena isolada

- Data: 2026-12-20
- Commit: 5c50eea
- Domínios: renderização, carregamento, construções

## Mudança
- Novo jogo passa por `Screen::Loading` antes de entrar em `Screen::InGame`. A câmera 3D de aquecimento renderiza em uma textura com uma camada própria. O jogador e a grade são gerados depois da limpeza da cena temporária.
- Os modelos glTF de construção usam os mesmos handles da colocação. A fila aquece até seis cenas por lote e inclui o caminho visual de animação da esteira.

## Decisões e impactos
- O lote termina quando suas cenas e dependências estão prontas e a fila de pipelines fica vazia por cinco frames. Essa espera aproxima a prontidão visual. O processo tem um limite total de 12 segundos e continua a partida se não terminar a tempo.
- Cada posição temporária tem espaço de 4 m. Para modelos maiores, ajuste a disposição conforme as dimensões. Ao crescer o catálogo, selecione os modelos relevantes à partida antes de preencher a fila.

## Validação e pendências
- Compilação, formatação e diff verificados. A primeira colocação ainda precisa de confirmação visual.
