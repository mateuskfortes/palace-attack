# Catálogo visual das esteiras

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: esteiras, modelos, aquecimento, animação

## Mudança
- `CONVEYOR_CATALOG`, em `screens/in_game/building_models.rs`, associa cada variante ao caminho de seu GLB. O carregamento inicial cria os handles das cenas a partir desse catálogo, e a apresentação escolhe o handle a partir da topologia da esteira.

## Decisões e impactos
- O aquecimento e a animação recebem as mesmas cenas registradas em `BuildingModels`. A animação usa o ID da cena para localizar seu GLB e continua reutilizando o grafo de clipes entre instâncias.
- Ao trocar um GLB de uma variante existente, atualize o caminho apenas no catálogo.

## Validação e pendências
- `cargo check` e `cargo test screens::in_game::` passaram. As oito entradas têm caminhos distintos e os arquivos existem. A renderização em jogo não foi conferida nesta mudança.
