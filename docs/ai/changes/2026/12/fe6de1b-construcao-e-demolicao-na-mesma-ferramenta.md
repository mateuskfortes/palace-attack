# Construção e demolição na mesma ferramenta

- Data: 2026-12-27
- Commit: `fe6de1b`
- Domínios: controles, construção, demolição

## Mudança

- Construção e demolição compartilham `ToolId::Build`. Clique esquerdo, C e LT usam a ferramenta ativa. Clique direito, E e RT solicitam demolição.
- O seletor de ferramentas mantém Construção e Terreno. LB/RB continuam alternando entre elas.

## Validação

- Os testes de controles cobrem a demolição pelo botão direito e os atalhos de teclado e controle.
