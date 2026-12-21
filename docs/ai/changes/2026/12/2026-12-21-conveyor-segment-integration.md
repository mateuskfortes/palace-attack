# Integração dos segmentos de esteira

- Data: 2026-12-21
- Commit: `pendente`
- Domínios: esteiras, construção, animação, assets

## Mudança
- A construção carrega e aquece os GLBs `conveyor_single`, `conveyor_start`, `conveyor_middle` e `conveyor_end`.
- Esteiras retas com a mesma direção escolhem o segmento pela presença de vizinhos imediatos. Ao inserir uma peça, o próprio segmento e as esteiras alinhadas adjacentes são atualizados.
- Cada modelo toca todos os clipes de animação exportados junto dele.
- Os GLBs conectáveis separam rotação de engrenagens e morph da correia em clipes distintos; o player anterior iniciava só o primeiro. Agora o grafo inclui os dois.
- Os exports mantêm 1 m de largura. A engrenagem e o apoio da junção ficam centrados na borda entre células e cruzam visualmente a borda; a grade continua reservando um footprint de 1 × 1 por construção. O deslocamento de apresentação em X não entra no GLB.
- A largura dos segmentos conectáveis foi normalizada para 1 m, igual à esteira isolada, para não afinar na junção.

## Decisões e impactos
- Uma esteira isolada usa o modelo de ponta dupla arredondada. Curvas e cruzamentos não são representados nesta etapa.
- A substituição de modelo usa o `WorldAssetRoot` existente; a grade mantém a identidade da construção e sua ocupação.

## Validação e pendências
- `cargo check` concluiu sem erro. Os GLBs foram conferidos: single 0,9958 × 1,0 m, end 0,9864 × 1,0 m, start 1,0972 × 1,0 m e middle 1,1108 × 1,0 m no plano XZ. Os pivôs das engrenagens ficam em X=0,5002 m, no centro da borda da célula.
- `cargo run` abriu na GPU NVIDIA com os exports ajustados e completou o aquecimento dos modelos.
