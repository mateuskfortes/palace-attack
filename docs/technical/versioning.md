# Versionamento do jogo

O jogo segue o versionamento semântico, no formato `MAJOR.MINOR.PATCH` (`MAIOR.MENOR.CORREÇÃO`). A versão atual de desenvolvimento é `0.1.0`.

## Como avançar a versão

- Enquanto a versão for `0.y.z`, o jogo ainda está em desenvolvimento e mudanças incompatíveis podem ocorrer. Avance `MINOR` para novos marcos de jogabilidade ou mudanças incompatíveis e zere `PATCH`; avance `PATCH` para correções e ajustes compatíveis.
- A primeira versão estável será `1.0.0`.
- A partir de `1.0.0`, avance `MAJOR` para mudanças incompatíveis, `MINOR` para conteúdo ou funcionalidades compatíveis e `PATCH` para correções compatíveis.
- Para pré-lançamentos, use sufixos como `0.2.0-alpha.1`, `0.2.0-beta.1` e `1.0.0-rc.1`.

## Fonte da versão e releases

O campo `version` em `Cargo.toml` é a única fonte da versão do jogo. A interface lê esse valor em tempo de compilação com `CARGO_PKG_VERSION`; não mantenha uma cópia manual em código ou assets.

Quando uma versão for publicada, crie uma tag Git correspondente com o prefixo `v`, como `v0.1.0`, apontando para o commit daquela versão. Commits comuns não precisam de tags.

Quando o jogo ganhar arquivos de save, a versão do formato de save deve ser mantida separada da versão do jogo, para permitir controlar compatibilidade sem forçar uma mudança de versão do aplicativo.
