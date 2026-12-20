# Inventário e troca com o baú

- Data: 2026-12-20
- Commit: `pendente`
- Domínios: armazenamento, inventário, interação, controle

## Mudança
- Baús colocados no mundo recebem um `Inventory` com 27 slots. O inventário do jogador continua com 9.
- F ou X abre o baú próximo à frente do jogador. A interface mostra os dois inventários; clique ou Enter/A transfere a pilha do slot, e B fecha.

## Decisões e impactos
- Os dois tipos de inventário usam o mesmo componente, configurado com quantidades diferentes de slots.
- A transferência move o máximo que couber e deixa o excedente no slot de origem. Cada slot continua aceitando uma pilha de um único item.

## Validação e pendências
- `cargo check` e `cargo test` (26 testes passaram). `cargo run` abriu o jogo usando Vulkan na GPU NVIDIA.
- O fluxo de abrir e transferir ainda não foi conferido manualmente dentro da janela.
- Baús ainda não recebem itens de esteiras ou coletores automaticamente.
