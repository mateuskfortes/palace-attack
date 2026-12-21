# Aquecimento de renderização da esteira

- Data: 2026-12-20
- Commit: 41a2e4c
- Domínios: assets, renderização, construção

## Mudança
- Ao abrir a partida, uma instância temporária e visível da esteira aquece os pipelines sob uma tela de carregamento. Os controles só são liberados após as dependências estarem carregadas e o `PipelineCache` ficar sem pipelines pendentes por cinco frames.
- O preload anterior cobria os dados CPU do GLB, mas não confirmava a compilação dos pipelines usados na primeira renderização. O exemplo oficial de loading screen do Bevy verifica ambos: [Loading Screen](https://bevy.org/examples/games/loading-screen/).

## Validação e pendências
- `cargo check` e `git diff --check` passaram. A primeira colocação ainda precisa de confirmação visual em jogo.
