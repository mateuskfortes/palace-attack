# Colocação, transferência e identidade da esteira

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: construção, inventário, esteiras

## Mudança

- A tela solicita a construção por `PlaceBuilding`. O módulo de construção escolhe o modelo e anexa os componentes após a validação da grade. A prévia usa o mesmo cálculo do footprint e da posição desejada. O cenário de teste passou para o módulo de mundo.
- A UI solicita `TransferStack` com origem, destino e slot. O observador de logística resolve as duas entidades e chama a regra de pilhas do inventário.
- `ConveyorBelt` identifica a entidade raiz da esteira para iniciar a animação. O nome de exibição pode mudar e a atualização das malhas ao voltar à visão continua ativa.

## Validação e pendências

- `cargo check` e testes unitários, incluindo transferência por evento sem UI. O fluxo na janela ainda precisa de verificação manual.
