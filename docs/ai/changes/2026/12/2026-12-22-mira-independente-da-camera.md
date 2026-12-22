# Mira independente da câmera

- Data: 2026-12-22
- Commit: pendente
- Domínios: jogador, câmera

## Mudança

- A atualização da mira usa a entrada e o corpo do jogador da sessão local. A câmera aplica a inclinação depois, quando existe.
- Uma câmera substituta recebe a orientação que o jogador já tinha, mesmo sem novo movimento do mouse ou do analógico.

## Validação

- Os testes conferem a mira sem câmera, a sincronização da câmera substituta e a preservação das demais câmeras.
