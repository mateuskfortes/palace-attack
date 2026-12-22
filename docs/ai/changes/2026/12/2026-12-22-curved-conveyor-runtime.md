# Curva de 90° no runtime

- Data: 2026-12-22
- Commit: `pendente`
- Domínios: esteiras, construção, assets, animação

## Mudança
- Os GLBs normal e espelhado da curva entram no catálogo, no aquecimento de `Screen::Loading` e no registro de clipes de animação.
- Uma esteira que recebe exatamente um fluxo perpendicular pela lateral troca automaticamente para a curva e mantém a direção de saída escolhida. A orientação e o espelhamento cobrem curvas para a esquerda e para a direita.
- Esteiras retas vizinhas atualizam seus segmentos como conectadas à entrada ou saída da curva.

## Decisões e impactos
- A curva continua sendo uma esteira de um footprint e não adiciona um novo item à seleção de construção.
- Entradas perpendiculares simultâneas são ambíguas e não geram curva. Rotas de 180° também não usam o modelo de curva.
- Cada variante curva toca seu clipe `ConveyorLoop` em repetição, pelo sistema existente de animação de esteiras.

## Validação e pendências
- `rustfmt` e `git diff --check` passaram nos arquivos alterados.
- O auto-check direcional confirmou as duas mãos e os dois GLBs têm o clipe `ConveyorLoop`.
- `cargo run` compilou e abriu o jogo no perfil dev, usando Vulkan na NVIDIA GTX 1650 SUPER.
- Não foi feita uma colocação manual da curva dentro da partida, nem executados testes Rust.
