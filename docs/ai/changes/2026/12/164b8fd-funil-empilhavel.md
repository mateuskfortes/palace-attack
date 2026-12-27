# Funil de madeira empilhável

- Data: 2026-12-27
- Commit: 164b8fd
- Domínios: construção, logística, modelos 3D

## Mudança
- O funil virou uma construção 1 × 1 × 1, selecionável na barra de construção, com modelos `solo`, `top`, `middle` e `bottom`.
- O índice da grade escolhe apoio no chão, esteira, baú, cubo ou outro funil; funis podem apoiar módulos acima.
- A topologia consulta apenas as três células verticais próximas quando um funil é colocado ou removido. A variante visual muda conforme existam funis acima e abaixo, com `top` no alto e `bottom` na base.
- Cada módulo verifica os vizinhos relativos à própria célula, para que uma alteração não aplique o mesmo segmento a toda a pilha.
- A consulta de vizinhos calcula Y−1 somente quando Y é maior que zero, evitando underflow no nível do chão.
- As quatro variantes entram no aquecimento de modelos.

## Decisões e impactos
- Uma pilha de quatro peças usa `top`, dois `middle` e `bottom`; a peça isolada usa `solo`.
- O sistema ainda não transfere itens através do funil.

## Validação e pendências
- Exports GLB foram conferidos pelo agente Blender: dimensões de 1 m, materiais e normais.
- `cargo fmt --all` e `cargo check --locked` passaram.
- `cargo run --locked` recompilou e iniciou após a correção do underflow; o processo permaneceu ativo na conferência.
- `cargo test --locked -j 2 gameplay::building::` passou com 10 testes. A regressão do funil cobre quatro módulos colocados a partir de Y=0 e a atualização após demolir o topo. O teste de demolição de apoio usa a configuração compartilhada da construção.
