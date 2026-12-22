# Interação com baú por comando

- Data: 2026-12-22
- Commit: pendente
- Domínios: armazenamento, inventário, controles

## Mudança

- A UI lê F e X e solicita a abertura ou o fechamento por `ChestInteraction`. A mesma solicitação de fechamento encerra o acesso ao sair do painel por outro atalho.
- O armazenamento valida a mira e o alcance e mantém `OpenChest` na entidade do jogador. A UI usa esse componente para acompanhar o resultado da interação.

## Validação

- Os testes exercitam os comandos de dois jogadores sem tela ou entrada local, incluindo rejeição por alcance. Os testes de interface cobrem abertura por F e X, fechamento por X e B e transferências nos dois sentidos.
