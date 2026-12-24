# Atalhos nos cantos da interface

- Data: 2026-12-23
- Commit: pendente
- Domínios: HUD, controles, Configurações

## Mudança

- O HUD separa atalhos gerais no canto superior esquerdo e ações contextuais no direito. A barra inferior indica a seleção. A prévia informa bloqueios junto da mira.
- Configurações exibe as dicas no canto superior direito e permite trocar de aba por Page Up/Page Down e LB/RB.

## Decisões e impactos

- Os avisos alternam entre teclado e mouse e Xbox conforme uso na janela em foco. O controle segue a seleção de `ActiveGamepad`.
- A dica de abrir baú usa a mesma consulta de mira da interação. A prévia de construção usa o resultado da validação da grade para explicar impedimentos.

## Validação e pendências

- `cargo run --locked` compilou e abriu a janela no Linux usando Vulkan na NVIDIA. O Bevy reconheceu o controle Xbox.
- A leitura em 720p e o percurso dentro da partida com o controle físico ficam para validação manual.
