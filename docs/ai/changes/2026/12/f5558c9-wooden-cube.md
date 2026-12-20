# Cubo de madeira colocável

- Data: 2026-12-20
- Commit: f5558c9
- Domínios: construção, grade, interface

## Mudança
- Adicionado o cubo de madeira como quarta construção selecionável. Ele ocupa 1×1×1 célula e usa uma malha `Cuboid` e material marrom criados pelo Bevy.
- A seleção funciona pelas teclas 1–4 e pelo ciclo do D-pad. A prévia usa um cubo menor com o estado válido ou inválido.

## Decisões e impactos
- O cubo não precisa de GLB e compartilha o sistema existente de colocação e apoio. Ele não apoia outras construções.

## Validação e pendências
- `cargo fmt`, `cargo check`, `cargo test` e `git diff --check` passaram; 41 testes passaram.
- A aparência do cubo ainda precisa de conferência em jogo.
