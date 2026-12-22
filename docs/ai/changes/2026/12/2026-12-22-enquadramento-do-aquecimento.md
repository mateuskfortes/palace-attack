# Enquadramento dos modelos no aquecimento

- Data: 2026-12-22
- Commit: pendente
- Domínios: carregamento, renderização, construções

## Mudança

- Cada lote usa os limites das malhas após aplicar as transformações da cena. Os espaços acompanham largura e profundidade, e os modelos são centralizados pelo volume ocupado. Pivôs deslocados não definem a posição no lote.
- A câmera em perspectiva enquadra o volume do lote pela largura, profundidade e altura. A contagem de confirmação só começa após o enquadramento.

## Validação e pendências

- O teste monta um lote com um modelo largo, alto, rotacionado, escalado e deslocado. Ele confere a separação das peças e as extremidades dentro do campo de visão.
- Em Linux, o jogo concluiu o aquecimento dos GLBs atuais e abriu a partida em uma janela virtual.
- Os limites usados são os das malhas na pose medida. Uma animação que extrapole esses limites poderá exigir um volume de enquadramento maior.
