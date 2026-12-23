# Camadas de ocupação dos chunks

- Data: 2026-12-22
- Commit: `0899305`
- Domínios: grade, chunks, construção

## Mudança
- O índice de ocupação aloca uma camada de 16 × 16 células na primeira colocação em cada combinação de chunk XZ e nível Y. Cada consulta usa essa combinação como chave e calcula o índice local em XZ.

## Decisões e impactos
- A remoção de `GridPlacement` libera as células da entidade. Um contador permite descartar a camada vazia sem percorrer as 256 posições.
- Os limites da grade e as regras de colocação, apoio e mira continuam usando as mesmas coordenadas.

## Validação e pendências
- `cargo test gameplay::world`: 21 testes passaram, incluindo liberação seletiva e recriação de camadas. O consumo total de RAM ainda não foi medido.
