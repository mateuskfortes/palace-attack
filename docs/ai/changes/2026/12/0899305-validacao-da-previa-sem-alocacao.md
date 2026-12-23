# Validação da prévia sem lista temporária

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: grade, prévia, construção

## Mudança
- A prévia e a colocação usam a mesma validação de limites, ocupação, terreno e apoio. A validação consulta as células do footprint conforme aplica a rotação e pode parar no primeiro bloqueio.
- A lista persistente de células só é criada após a validação da colocação. Ela continua sendo usada para registrar e liberar a ocupação da construção.

## Validação e pendências
- `cargo test gameplay::`: 44 testes passaram. O impacto no tempo por quadro ainda não foi medido.
