# Precisão da mira no piso

- Data: 2026-12-27
- Commit: a4d7de1
- Domínios: terreno, mira, construção

## Mudança

- A travessia vertical da grade e o cálculo da interseção com o piso podiam arredondar para distâncias ligeiramente diferentes e perder o alvo.
- A consulta de terreno aceita uma diferença de até 0,00001 m ao cruzar um nível Y, respeitando o alcance do raio. A prévia continua respondendo a cada quadro.

## Validação

- O teste reproduz a perda do chão plano antes da correção e verifica o acerto em 120 direções, incluindo a rejeição de alvos fora de alcance.
