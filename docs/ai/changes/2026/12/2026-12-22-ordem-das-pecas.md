# Ordem das peças de construção

- Data: 2026-12-22
- Commit: pendente
- Domínios: construção, controles, interface

## Mudança

- A barra, a rodinha e o D-pad compartilham a lista de peças em `build_controls.rs`.
- Os números de 1 a 4 deixam de selecionar peças. A seleção por clique continua disponível.

## Validação

- Os testes dos controles de construção cobrem a ativação por botão, o ciclo da rodinha e o uso da ferramenta. O teste de teclado confirma que a tecla 4 não troca a peça.
