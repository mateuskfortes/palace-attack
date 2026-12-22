# Validação da mira de construção na simulação

- Data: 2026-12-22
- Commit: pendente
- Domínios: jogador, construção, demolição

## Mudança

- Os comandos de construção identificam o jogador. A colocação também informa a peça e a rotação.
- A simulação consulta a posição e `PlayerAim` para calcular o alvo. A câmera e a prévia usam a mesma mira. A demolição exige um acerto direto e a colocação mantém o encaixe perto da horizontal.

## Validação

- Os testes exercitam rejeição de entidades sem mira de jogador e de alvos além do alcance na colocação e na demolição. A suíte também compara a direção da câmera com a direção usada pela simulação.
- Em uma janela virtual no Linux, a prévia indicou a célula, C colocou um cubo de madeira e E seguido de C removeu o cubo mirando nele.
