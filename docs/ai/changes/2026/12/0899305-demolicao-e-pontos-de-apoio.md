# Pontos de apoio na demolição

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: grade, apoio, demolição

## Mudança
- Ao colocar uma construção, a grade marca as células já rotacionadas que dependem de outra construção imediatamente abaixo. Pontos apoiados no terreno dispensam essa marca.
- A demolição impede retirar uma peça somente se a célula acima pertencer a outra construção e estiver marcada como dependente daquele apoio.

## Validação e pendências
- `cargo test --quiet`: 67 testes passaram. O caso com uma máquina rotacionada sobre dois blocos confirma que a demolição libera o bloco opcional e conserva o obrigatório. A interação visual não foi conferida em jogo.
