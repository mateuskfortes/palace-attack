# Separação dos modelos de construção

- Data: 2026-12-22
- Commit: pendente
- Domínios: construção, esteiras, renderização

## Mudança

- A colocação, a demolição e o cálculo de junções usam a grade e os componentes de simulação. Esses sistemas podem rodar sem recursos de assets.
- `screens/in_game/building_models.rs` anexa os modelos quando a construção aparece ou a esteira muda de segmento. O aquecimento compartilha os mesmos handles.
- O cubo de madeira mantém o pivô da construção na base. Um filho visual posiciona a malha meio metro acima, como no modelo anterior. A falha de um modelo continua preservando a entidade, as junções e o inventário.

## Validação

- Os testes executam a colocação sem assets e conferem a atualização de junções, a preservação de dados em falhas de modelos e o deslocamento da malha do cubo.
- Em Linux, o aquecimento terminou e a janela virtual mostrou o cubo colocado, o cubo removido e a esteira colocada na mesma célula.
