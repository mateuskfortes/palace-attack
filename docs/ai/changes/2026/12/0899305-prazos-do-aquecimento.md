# Prazos do aquecimento por lote

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: carregamento, renderização, modelos de construção

## Mudança
- Cada lote tem até 6 segundos sem progresso. O prazo reinicia quando diminui o número de modelos pendentes ou o enquadramento passa para a confirmação.
- Lotes que excedem o prazo são descartados com registro de seus modelos. A tela abre a partida ao terminar a fila ou atingir o limite total de 30 segundos, registrando nesse caso também os modelos que ainda estavam na fila.

## Decisões e impactos
- A fila atual usa o catálogo das construções disponíveis desde o início, incluindo todas as variantes das esteiras. A confirmação ainda exige cinco quadros consecutivos com a fila de renderização vazia.
- A janela de confirmação usa o prazo do lote. Oscilar entre fila ocupada e vazia sem concluir a confirmação não reinicia a espera.

## Validação e pendências
- `cargo test screens::loading`: 4 testes passaram. A duração real do aquecimento e a primeira colocação não foram medidas em jogo.
