# Controle ativo

- Data: 2026-12-22
- Commit: pendente
- Domínios: entrada local, controles, menus

## Mudança

- `controls.rs` atualiza o controle ativo depois que o Bevy processa as conexões e antes que os menus leiam os botões. A seleção permanece enquanto o dispositivo estiver conectado e passa para outro disponível na desconexão.
- Partida, menus, inventário e ferramentas de depuração consultam `ActiveGamepad`. Cada contexto mantém seus próprios atalhos.

## Validação

- Um teste com dois controles simulados confirma que o segundo não abre nem navega nos menus enquanto o primeiro está ativo e assume após a desconexão.
- O remapeamento de botões ainda não faz parte do módulo.
