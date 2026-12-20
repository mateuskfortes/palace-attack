# Modelos de construção alinhados à grade

- Data: 2026-12-20
- Commit: [`ce05771`](https://github.com/mateuskfortes/palace-attack/commit/ce05771ddd3e73243d31a750f9d5ca910dc2d3b4)
- Domínios: construção, logística, modelos Blender/GLB, controle Xbox

## Mudança

- Adicionado o coletor de esteira como construção colocável de 1 × 1 célula, com fonte Blender e export GLB em pastas espelhadas por domínio.
- Integrado ao seletor de construção do jogo: teclas `1`–`3` selecionam itens; o D-pad esquerdo/direito percorre a lista; `E`/`RT` coloca e `R`/`B` gira.
- Os footprints visuais dos modelos finais foram ajustados para corresponder aos footprints da grade: esteira e coletor com 1 × 1 m; baú com 2 × 2 m. As alturas dos modelos existentes foram preservadas.

## Decisões e impactos

- A grade continua sendo a fonte de ocupação. Esteira e coletor ocupam uma célula; o baú ocupa quatro. O tamanho visual do modelo não altera o índice de células.
- O coletor é apenas colocável. Transferência ou coleta de itens ainda não foi implementada.
- O GLB da esteira mantém o clipe `Conveyor loop` com 48 canais; a escala de footprint não deve remover sua animação ao reexportar.

## Validação e pendências

- `cargo run` abriu o jogo em dev usando Vulkan na GPU NVIDIA.
- Os bounds dos GLBs foram conferidos: esteira 1 × 1 m, coletor 1 × 1 m e baú 2 × 2 m no plano do chão.
- Não foram executados testes automatizados. A colocação manual do coletor dentro da partida não foi verificada.
