# Transporte unitário na fábrica

- Data: 2026-12-27
- Commit: `212869a`
- Domínios: logística, inventário, configurações

## Mudança

- A fábrica transporta itens individuais em passos fixos. A esteira usa as faces de entrada e saída da topologia. Baús só enviam ou recebem itens através de um coletor alinhado; contato direto com uma esteira não transfere carga.
- O coletor deixa a carga passar sem armazenar itens nem acrescentar espera. O funil armazena uma unidade e entrega para baixo. Uma saída bloqueada conserva a carga na origem.
- O intervalo de saída do baú e a duração do percurso por célula de esteira são constantes em `flow.rs`. A apresentação desenha cargas separadamente da simulação.

## Validação

- A cobertura de logística inclui cadência unitária, alinhamento, coletor sem estoque, bloqueio de transferência direta entre baú e esteira, esteira parada sem saída, fila cheia e entrega quando o baú libera espaço.
