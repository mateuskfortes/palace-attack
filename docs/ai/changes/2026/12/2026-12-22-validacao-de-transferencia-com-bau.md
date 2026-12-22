# Validação da transferência com baú

- Data: 2026-12-22
- Commit: pendente
- Domínios: armazenamento, inventário, logística

## Mudança

- `OpenChest` guarda o baú aberto na entidade do jogador. Fechar a interface remove o acesso desse jogador.
- `TransferStack` identifica o jogador. A simulação autoriza apenas trocas entre ele e seu baú aberto, desde que a mira ainda encontre esse baú dentro de 2,5 m. Os dois sentidos usam as mesmas regras de pilha.

## Validação

- A suíte testa transferências nos dois sentidos por controle simulado. Também testa pedidos diretos com o baú fechado, fora de alcance, para outro baú ou em nome de outro jogador.
