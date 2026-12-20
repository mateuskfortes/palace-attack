# Transformação compartilhada pela prévia e pela construção

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: grade, construção, prévia

## Mudança

- A prévia e a entidade colocada usam `GridPose::transform` para obter o centro e a rotação. O centro usa as dimensões do footprint depois da rotação. A prévia acrescenta apenas seu deslocamento vertical.

## Validação e pendências

- Um teste cobre a peça de 2 × 1 girada 90° e compara a transformação compartilhada com a da entidade colocada.
- A marca continua retangular. A visualização de cada célula ocupada em footprints vazados fica para quando essas peças tiverem uma prévia própria.
