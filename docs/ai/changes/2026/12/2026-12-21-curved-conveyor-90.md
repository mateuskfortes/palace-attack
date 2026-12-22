# Esteira curva de 90°

- Data: 2026-12-21
- Commit: `pendente`
- Domínios: esteiras, assets, animação

## Mudança

- Criados o arquivo-fonte Blender e o export GLB de uma esteira curva de 90° para uma célula, com interior aberto, roletes expostos e acabamento de borracha, latão e madeira.
- A correia tem UV `ArcFlow_UV`, seguindo a curva em U e atravessando a largura em V.
- O clipe `ConveyorLoop` move 32 nervuras ao redor do percurso e gira as quatro engrenagens em 48 quadros a 24 fps.

## Decisões e impactos

- Os pés, engrenagens, eixos, roletes, tambores e nervuras têm objetos separados para permitir animação e ajustes por componente.
- O GLB existe como asset, mas ainda não é carregado pelo sistema de construção do Bevy.
- A UV está pronta para fluxo via shader; o clipe não anima a transformação UV.

## Validação e pendências

- O Blender validou os limites da geometria: aproximadamente 0,80 × 0,80 m dentro da célula de 1 × 1 m, com altura máxima de 0,407 m.
- O GLB foi reimportado no Blender e contém um clipe NLA `ConveyorLoop`, com 36 objetos animados (32 nervuras e quatro engrenagens).
- A prévia de câmera e uma sequência de quadros foram conferidas no Blender 5.0.1.
- Falta integrar o GLB ao catálogo, aquecimento e animação das construções no Bevy.
