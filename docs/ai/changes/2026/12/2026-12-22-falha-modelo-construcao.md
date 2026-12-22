# Preservação da construção quando o modelo falha

- Data: 2026-12-22
- Commit: pendente
- Domínios: construção, esteiras, armazenamento

## Mudança

- Falhas de carregamento da cena ou das dependências encerram o pedido visual e preservam a entidade, as células, as conexões e o inventário. Esta decisão substitui a remoção por falha registrada em f5558c9.

## Decisões e impactos

- Uma troca que falha mantém o modelo anterior, mesmo que a junção visual fique desatualizada. Sem cena anterior, um bloco filho ocupa as dimensões do footprint e respeita a altura visível da esteira.
- Um novo pedido bem-sucedido remove o bloco. Não há repetição automática após a falha.

## Validação e pendências

- Os 49 testes passaram com `cargo test --locked`. O teste sem renderização usa arquivos ausentes, um baú com madeira, duas esteiras conectadas e uma troca posterior bem-sucedida.
- A aparência do bloco em jogo ainda precisa de conferência visual.
