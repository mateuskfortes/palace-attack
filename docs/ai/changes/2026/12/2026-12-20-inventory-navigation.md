# Navegação do inventário por linha e coluna

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: inventário, controles, interface, grade

## Mudança

- Setas e D-pad movem o foco por linha e coluna. Na tela de troca, movimentos horizontais na borda também mudam de painel. Os títulos dos dois painéis usam a capacidade real dos inventários.
- Layout e navegação têm módulos próprios no inventário e em Configurações. A navegação do inventário resolve o foco antes da ativação por Enter ou A.
- A grade de debug usa o tamanho da célula, a dimensão da grade e a dimensão do chunk definidas no mundo.

## Validação e pendências

- O teste de navegação cobre as grades de 3 e 9 colunas, a borda inferior e a troca de painel sem renderização.
