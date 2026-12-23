# Edição de terreno por célula

- Data: 2026-12-23
- Commit: pendente
- Domínios: terreno, ferramentas, grade, caminhada

## Mudança

- Terreno nivela os quatro cantos da célula mirando diretamente no solo. Elevar e Abaixar escolhem o próximo nível inteiro de Y, entre 0 e 255, a partir da altura exata do raio. As amostras compartilhadas formam rampas nas células vizinhas.
- Prévia e execução calculam a mesma edição. A simulação rejeita invasão de construções, perda de apoio no solo e elevação acima dos pés de jogadores.

## Decisões e impactos

- Cada célula de apoio da construção registra se depende do terreno ou da peça abaixo. A edição consulta apenas as colunas e os níveis atingidos pela mudança.
- As amostras alteradas invalidam as malhas dos chunks que as usam, incluindo as normais nas bordas. A decoração ancorada acompanha a altura do solo. A caminhada consulta as mesmas amostras e impede avanço para uma encosta acima do alcance do passo.

## Validação e pendências

- `cargo test --locked` passou com 79 testes. A cobertura inclui teclado e Xbox simulado, limites Y, bordas de chunk, proteção de apoio e atualização da malha.
- Em uma sessão isolada com Vulkan na NVIDIA, conferi a prévia, a elevação com teclado e mouse, o rebaixamento, a caminhada e o bloqueio ao tentar elevar o solo sob o jogador.
- Os botões do controle físico ficam para conferência manual.
