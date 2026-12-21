# Remoção dos rebites dos pés da esteira

- Data: 2026-12-21
- Commit: `7b33306`
- Domínios: esteiras, assets

## Mudança
- Removidos oito objetos `foot rivet` dos pés das variantes conectáveis `conveyor_start`, `conveyor_middle` e `conveyor_end`.
- As bases douradas, engrenagens e animações foram mantidas.

## Decisões e impactos
- Os pés das esteiras conectáveis ficam sem pontos dourados de rebite; o modelo isolado não mudou.

## Validação e pendências
- A prévia renderizada do `.blend` confirma a remoção nos três segmentos.
- Os três GLBs foram reexportados; cada um mantém dois clipes e não contém nós de rebite dos pés.
