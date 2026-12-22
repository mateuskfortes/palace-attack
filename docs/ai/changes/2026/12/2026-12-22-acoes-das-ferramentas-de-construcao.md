# Ações das ferramentas de construção

- Data: 2026-12-22
- Commit: pendente
- Domínios: controles, interface, construção

## Mudança

- Atalhos e botões publicam `BuildAction`. O observador aplica as regras de seleção e rotação e traduz o uso da ferramenta em `PlaceBuilding` ou `RemoveBuilding`.
- A leitura dos atalhos independe da existência da barra. No mesmo quadro, a seleção da ferramenta e da peça e a rotação são processadas antes do uso.

## Validação

- Os testes locais exercitam ativação de botão, rolagem e envio de construção e demolição sem a barra.
