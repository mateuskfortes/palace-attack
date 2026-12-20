# Botão voltar e testes de entrada nos menus

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: menus, controle Xbox, inventário

## Mudança

- O sistema de retorno das telas durante a partida trata B conforme a tela aberta. Inventário, baú e Configurações retornam ao jogo. Start e Esc continuam abrindo ou fechando Configurações.
- Os testes dos menus carregam os plugins de navegação, inventário, pausa, Configurações e fábrica sem renderização. Eles simulam abertura e fechamento, navegação nas abas e transferência nos dois sentidos, incluindo movimento e confirmação no mesmo quadro.

## Validação e pendências

- Os testes simulam a entrada a partir do componente `Gamepad`. A janela e o controle físico ficam fora dessa cobertura.
