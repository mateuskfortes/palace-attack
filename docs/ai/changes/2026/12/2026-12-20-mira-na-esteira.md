# Mira no topo da esteira

- Data: 2026-12-20
- Commit: pendente
- Domínios: construção, grade, mira

## Mudança
- A esteira reserva uma célula inteira, mas o raio de mira usa o topo do modelo, a 0,4071 m da base. Ao atingir o topo visível, a prévia usa a célula acima. O raio pode passar pela região vazia da célula.
- A altura de mira faz parte do footprint e só afeta sua última camada. Se o modelo da esteira mudar de altura, atualize `MODEL_HEIGHT` a partir do GLB. As regras de apoio da grade continuam valendo.

## Validação e pendências
- Os 35 testes de gameplay passaram, incluindo acertos no topo e na lateral da esteira e passagem do raio acima do modelo. A aparência da prévia ainda precisa ser conferida em jogo.
