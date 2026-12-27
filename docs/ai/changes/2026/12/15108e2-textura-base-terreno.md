# Textura base pictórica do terreno

- Data: 2026-12-27
- Commit: 15108e2
- Domínios: terreno, assets

## Mudança
- Chunks do terreno usam UVs globais repetidos a cada 2 m e compartilham `assets/textures/world/terrain/meadow/grass_base_color.png`.
- A textura de cor se combina com as cores de vértice existentes para preservar as variações de grama, terra e pedra.

## Decisões e impactos
- As coordenadas globais mantêm a repetição contínua nas bordas dos chunks.
- `grass_normal.png` está guardado, mas o normal map e o relevo ainda não são usados.

## Validação e pendências
- `cargo run --locked` compilou e iniciou o jogo no perfil dev.
- Não foram adicionados testes; o resultado visual depende da combinação da textura com as cores de vértice.
