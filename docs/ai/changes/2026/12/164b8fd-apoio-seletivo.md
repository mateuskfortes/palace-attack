# Apoio seletivo entre construções

- Data: 2026-12-27
- Commit: 164b8fd
- Domínios: construção, grade

## Mudança

- A regra de apoio de cada `BuildKind` pode aceitar todos os tipos, uma lista de tipos ou nenhum.
- Esteiras e baús aceitam apenas funis. Cubos e funis aceitam todos os tipos, e coletores não oferecem apoio.

## Decisões e impactos

- A prévia e a colocação passam o tipo candidato à mesma validação da grade. A demolição usa a dependência de apoio registrada durante a colocação.

## Validação

- `cargo test --locked -j 2` passou com 81 testes. A cobertura verifica que esteiras e baús aceitam funis, rejeitam cubos e não podem ser demolidos enquanto sustentam um funil.
