# Orientação visual das esteiras

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: esteiras, modelos, apresentação

## Mudança
- `screens/in_game/building_models.rs` converte direção e topologia em rotação do GLB. A simulação fornece as direções de fluxo na grade. A orientação dos modelos exportados é definida na apresentação.

## Decisões e impactos
- As retas exportadas têm fluxo ao longo de +X. Nas curvas, o fluxo entra ao longo de +Z. A rotação alinha o eixo correspondente com a direção na grade. Pontas arredondadas usam a mesma orientação de entrada das outras curvas.

## Validação e pendências
- `cargo test --quiet`: 69 testes passaram. O teste de rotação cobre as quatro orientações de reta e curva, com saída conectada e livre. O encaixe visual não foi conferido no jogo.
