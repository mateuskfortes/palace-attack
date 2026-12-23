# Alcance da atualização das conexões de esteiras

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: esteiras, construção, demolição

## Mudança
- A colocação e a demolição de uma esteira recalculam conexões em uma área de 5 × 5 no mesmo nível Y.

## Decisões e impactos
- Uma entrada concorrente pode mudar a forma de uma esteira vizinha e a conexão da esteira que a alimenta. O raio de duas células cobre essa dependência com 25 consultas iniciais à grade por alteração.

## Validação e pendências
- `cargo test gameplay::building`: 8 testes passaram. O caso de regressão confirma que a esteira a duas células perde a conexão quando surge uma entrada concorrente e recupera a conexão após a demolição.
