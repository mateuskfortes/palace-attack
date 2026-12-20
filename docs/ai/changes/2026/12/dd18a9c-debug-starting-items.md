# Itens iniciais de debug

- Data: 2026-12-20
- Commit: `dd18a9c`
- Domínios: jogador, inventário, debug

## Mudança
- Os itens iniciais usados para testar o jogo ficam declarados em `gameplay/player/debug_inventory.rs` e só são adicionados em builds com `debug_assertions`.
- O inventário começa vazio no perfil release padrão.

## Decisões e impactos
- Novos itens temporários de teste devem ser incluídos na lista `DEBUG_STARTING_ITEMS`, sem misturar esses valores com a inicialização normal do jogador.

## Validação e pendências
- Verificado com `cargo check` e um teste unitário que confirma a madeira e sua quantidade no inventário de debug.
- Não foi compilado o perfil release.
