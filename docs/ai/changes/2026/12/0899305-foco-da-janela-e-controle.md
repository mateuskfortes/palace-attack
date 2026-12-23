# Foco da janela e controle ativo

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: entrada local, controles, menus

## Mudança
- `ActiveGamepad` só entrega botões e analógicos quando existe uma janela principal com foco. A seleção do dispositivo continua acompanhando conexões e desconexões em segundo plano.

## Validação e pendências
- `cargo test`: 66 testes passaram. O teste de integração cobre Start sem foco, recuperação do foco com o mesmo dispositivo e troca após a desconexão.
- A troca de janela com um controle físico ainda não foi conferida em jogo.
