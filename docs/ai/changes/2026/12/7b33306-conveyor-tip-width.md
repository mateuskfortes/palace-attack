# Alinhamento da largura das pontas da esteira

- Data: 2026-12-21
- Commit: `7b33306`
- Domínios: esteiras, assets

## Mudança
- As raízes `conveyor_start` e `conveyor_end` agora usam a mesma escala transversal de `conveyor_middle`. Isso iguala a largura das correias móveis a 0,6351 m.
- Os eixos e um rebite que passavam do limite lateral foram reposicionados para manter cada modelo dentro de 1 m de largura.

## Decisões e impactos
- Os footprints e a grade não mudam. A correção fica nos modelos Blender e nos exports GLB.
- Os exports de início e fim continuam com os dois clipes de animação.

## Validação e pendências
- Blender headless confirmou 0,635135 m para as correias móveis dos três segmentos e nenhum vértice além de ±0,5 m na largura.
- Os GLBs de início e fim foram reexportados; ambos mantêm dois clipes de animação.
