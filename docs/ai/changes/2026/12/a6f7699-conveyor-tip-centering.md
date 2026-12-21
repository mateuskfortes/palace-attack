# Centralização lateral das pontas da esteira

- Data: 2026-12-21
- Commit: `a6f7699`
- Domínios: esteiras, assets

## Mudança
- As raízes `conveyor_start` e `conveyor_end` tinham deslocamento transversal de 0,0176 m. Ele foi removido para alinhar a linha central das pontas com `conveyor_middle`.
- Eixos e rebites de borda foram reposicionados para manter a largura total em 1 m após centralizar as raízes.
- Os exports de início e fim foram atualizados; cada um mantém os dois clipes de animação.

## Decisões e impactos
- O alinhamento lateral é centrado em Y=0 no Blender. A geometria e o footprint da grade continuam com 1 m de largura.

## Validação e pendências
- Blender headless confirmou o centro da correia em Y=0 e bounds laterais de −0,5 m a +0,5 m para as pontas.
- Os exports de início e fim mantêm dois clipes cada; o jogo abriu em dev e concluiu o aquecimento dos modelos.
