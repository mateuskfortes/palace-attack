# Etapas do aquecimento de modelos

- Data: 2026-12-22
- Commit: pendente
- Domínios: carregamento, renderização

## Mudança

- O aquecimento consulta os assets e remove as cenas que falharam. Um lote vazio é ignorado.
- Um lote com cenas prontas precisa ser enquadrado antes de contar os cinco quadros consecutivos de confirmação. Se o enquadramento falhar, o lote aguarda até ficar pronto ou alcançar o limite geral de 12 segundos.
- Uma cena pendente ou uma fila de renderização ocupada zera a contagem.

## Validação

- Os testes locais cobrem o enquadramento, a ordem das etapas, a contagem consecutiva e o lote vazio.
