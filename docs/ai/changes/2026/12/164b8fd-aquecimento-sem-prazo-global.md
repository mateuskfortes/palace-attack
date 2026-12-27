# Aquecimento sem prazo global

- Data: 2026-12-27
- Commit: 164b8fd
- Domínios: carregamento, modelos 3D

## Mudança

- O aquecimento percorre a fila inteira mesmo quando o tempo total ultrapassa 30 segundos.
- O prazo de 6 segundos sem progresso por lote continua valendo. Lotes pulados são registrados no log.
