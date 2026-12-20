# Retomada da animação da esteira ao voltar à visão

- Data: 2026-12-20
- Commit: e70207f
- Domínios: esteiras, renderização Bevy

## Mudança

- No Bevy 0.20.1, quando uma malha volta à visão, a preparação do descritor de morph pode ocorrer antes de a instância voltar ao mundo de renderização. A malha pode ficar visível sem o descritor, mesmo com o clipe em execução.
- Ao voltar à visão, as malhas de morph da esteira são sinalizadas para nova extração no quadro seguinte. O descarte pela câmera continua ativo.

## Validação

- `cargo build` concluiu e `cargo run` abriu o jogo com Vulkan. A transição ainda precisa de confirmação visual durante o jogo.
