# Índice de superfícies caminháveis

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: mundo, chunks, movimentação

## Mudança
- Cada `WalkableSurface` é registrada nos chunks XZ cobertos pelo retângulo que envolve seus quatro cantos em coordenadas do mundo. A consulta usa os candidatos do chunk dos pés e confirma a altura com `height_at`.
- Antes da movimentação, o índice processa mudanças de componente, mudanças no `GlobalTransform` já propagado pelo Bevy e remoções. O terreno continua usando sua consulta direta.

## Validação e pendências
- `cargo test --quiet`: 68 testes passaram. O teste do índice cobre uma plataforma rotacionada em dois chunks, mudança de posição e remoção. O ganho de desempenho ainda não foi medido.
