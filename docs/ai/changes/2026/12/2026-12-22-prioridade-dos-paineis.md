# Prioridade das transições de painel

- Data: 2026-12-22
- Commit: pendente
- Domínios: interface, controles

## Mudança

- `screens/in_game_overlay.rs` decide as transições da partida. O atalho de Configurações tem prioridade sobre voltar, inventário pessoal e baú. O inventário pessoal tem prioridade sobre o baú.
- A transição para o painel do baú depende do acesso validado pela simulação. O botão de Configurações solicita o retorno à partida via `ResumeGame`.

## Validação

- O teste de conflito pressiona Esc, I e F no mesmo quadro e verifica que Configurações abre e que o baú permanece fechado.
