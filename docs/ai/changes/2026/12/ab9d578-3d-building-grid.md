# Grade 3D de construções

- Data: 2026-12-20
- Commit: `ab9d578`
- Domínios: grade, construção, suporte, colocação

## Mudança
- A ocupação passou a usar células 1×1×1 m, com 32×32 células XZ e níveis Y de 0 a 255. Cada chunk 16×16 cobre toda a altura e é alocado sob demanda.
- Esteira e coletor ocupam 1×1×1; baú ocupa 2×2×2. A colocação usa a face atingida pela mira e a célula adjacente.
- Quando a mira não atinge uma face em 2 m, a prévia e a colocação usam o piso à frente. Isso mantém a construção acessível com a câmera na horizontal.

## Decisões e impactos
- Formas declaram células ocupadas e pontos inferiores de apoio; rotação continua em quartos de volta no eixo Y.
- As construções atuais exigem apoio do piso em Y=0. O baú requer as quatro células inferiores. Nenhuma construção atual apoia outra; o topo das construções também não é caminhável.
- F3 mostra a camada Y da prévia e volumes ocupados. Rampas e plataformas fixas continuam fora do índice de ocupação.

## Validação e pendências
- `cargo fmt`, `cargo check` e `cargo test` passaram; 40 testes passaram.
- A cena precisa de conferência visual em execução.
