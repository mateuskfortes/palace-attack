# Inventário inicial de madeira

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: inventário, itens, UI, controle

## Mudança
- Adicionado inventário de 9 slots, catálogo inicial de Madeira e tela aberta por I ou Y. Setas e D-pad navegam pelos slots; I, Y ou B fecha a tela.
- A partida começa com 10 Madeiras para tornar o primeiro item visível.

## Decisões e impactos
- Cada slot contém uma pilha de um item; a pilha de Madeira comporta até 99. O inventário empilha itens iguais e distribui excedentes por slots vazios. Ao lotar, `add` devolve a quantidade que não coube.
- A árvore continua decorativa. Coleta, transferência para baús, receitas e ícones de itens ainda não existem.

## Validação e pendências
- `cargo check` e testes unitários de empilhamento e remoção.
