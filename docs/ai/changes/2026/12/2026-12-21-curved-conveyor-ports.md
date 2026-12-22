# Encaixe da esteira curva com as retas

- Data: 2026-12-21
- Commit: `pendente`
- Domínios: assets, esteiras, animação

## Mudança

- As bocas da curva de 90° agora chegam às bordas da célula de 1 × 1 m. A correia e o retorno reproduzem a seção transversal dos segmentos retos.
- A cena de prévia monta `conveyor_start`, curva e `conveyor_end` em três células. As duas retas são cópias para apresentação e o GLB exporta somente a curva.
- O início fornece o conjunto da entrada. A curva fornece o conjunto externo da saída. O canto interno compartilha o apoio da entrada para evitar sobreposição.

## Validação e pendências

- No Blender, as seções da correia e do retorno coincidiram nas duas bordas e os três segmentos mantiveram a animação.
- O GLB mantém um clipe de 2 segundos. A integração da curva no jogo continua pendente.
