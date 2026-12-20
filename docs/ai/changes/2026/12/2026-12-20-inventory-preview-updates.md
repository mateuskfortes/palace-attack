# Atualização do inventário e reaproveitamento de footprints

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: inventário, construção, desempenho

## Mudança

- A sincronização da UI formata os textos e rótulos acessíveis de um inventário quando ele muda ou quando a tela cria novos slots. Mudanças em um inventário não exigem reformatar os slots do outro.
- Prévia e colocação reutilizam os footprints de 1 × 1 e 2 × 2, criados no primeiro uso. A prévia continua calculando a posição e validando a ocupação a cada quadro.

## Validação e pendências

- Compilação e testes unitários, incluindo a atualização de texto e rótulo ao abrir os slots e transferir uma pilha.
- A validação da grade ainda calcula as células ocupadas. O tempo por quadro e a aparência da UI não foram medidos em partida.
