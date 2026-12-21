# Ferramentas de construção e demolição

- Data: 2026-12-21
- Commit: `7f1f5c9`
- Domínios: HUD, construção, grade, logística

## Mudança

- A barra inferior escolhe a ferramenta e envia comandos aos observadores de construção e demolição. A seleção e as dicas ficam na tela de jogo, enquanto o custo futuro pertence ao observador de colocação. A ação é gratuita nesta etapa.
- Prévia e colocação descartam poses que ultrapassam a grade. Os modelos e o inventário existentes são reutilizados.

## Decisões e impactos

- A rodinha troca a peça por eventos de rolagem vertical. Aplicar `f32::signum()` ao acumulador em repouso convertia zero positivo em avanço a cada quadro.
- A demolição usa mira direta, protege baús com itens e preserva apoios enquanto há peças em cima. A remoção da entidade libera suas células pelo hook da grade.
- Colocação e demolição de esteiras enviam uma mudança de topologia. O sistema consulta a célula alterada e as duas células vizinhas no eixo da esteira.

## Validação e pendências

- A suíte unitária cobre o limite da prévia e a ordem de remoção de uma pilha com apoio.
- O fluxo com controle físico ainda precisa de validação em jogo.
