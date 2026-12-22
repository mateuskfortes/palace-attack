# Rolagem horizontal na construção

- Data: 2026-12-22
- Commit: pendente
- Domínios: construção, controles

## Mudança

- A seleção de peças descarta eventos de rolagem sem deslocamento vertical antes de calcular o sinal. O filtro importa também nos eventos individuais, já que `f32::signum()` trata zeros com sinal como passos de mais ou menos um.
- O teste sem janela envia eventos de rolagem em linhas e em pixels e confere a seleção em ambos os sentidos.
