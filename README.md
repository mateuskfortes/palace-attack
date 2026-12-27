# Palace Attack

Jogo 3D em primeira pessoa, feito em Rust com Bevy. A proposta combina produção e logística de fábrica com defesa contra ondas de inimigos, num cenário de fantasia acolhedora com visual de diorama.

O protótipo atual é para um jogador no Linux. Já dá para explorar o terreno, construir e demolir esteiras, baús, coletores e cubos de madeira, além de transferir itens entre o inventário e os baús. Produção automatizada e ondas de inimigos fazem parte da proposta.

## Como rodar no Linux

Use Rust 1.97.1 ou mais recente, com Cargo. Para instalar ou atualizar a ferramenta, consulte o [guia oficial do Rust](https://rust-lang.org/tools/install/).

No Ubuntu, o Bevy usa os pacotes abaixo para compilar e rodar o jogo.

```sh
sudo apt update
sudo apt install g++ pkg-config libx11-dev libasound2-dev libudev-dev \
  libxkbcommon-x11-0 libwayland-dev libxkbcommon-dev
```

A lista para outras distribuições e as orientações de driver gráfico estão no [guia de dependências do Bevy para Linux](https://github.com/bevyengine/bevy/blob/v0.20.1/docs/linux_dependencies.md).

Execute o jogo na raiz do repositório.

```sh
cargo run --locked
```

## Como rodar no Windows x64

Instale as [Ferramentas de Build do Visual Studio](https://visualstudio.microsoft.com/downloads/) com a carga de trabalho **Desenvolvimento para desktop com C++**, incluindo o compilador MSVC para x64 e o SDK do Windows. Use [Rust](https://rust-lang.org/tools/install/) 1.97.1 ou mais recente com a toolchain `x86_64-pc-windows-msvc`.

No PowerShell, execute os comandos na raiz do repositório para que o jogo encontre os arquivos em `assets/`.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc
cargo +stable-x86_64-pc-windows-msvc run --locked
```

## Primeira partida

Selecione **Novo jogo**. O perfil de desenvolvimento começa com madeira no inventário para testar as transferências. No perfil release, o inventário inicial fica vazio.

## Controles

| Ação | Teclado e mouse | Xbox |
|---|---|---|
| Mover e olhar | WASD e mouse | Analógicos esquerdo e direito |
| Pular | Espaço | A |
| Selecionar construção ou demolição | Q ou E | LB ou RB |
| Usar a ferramenta | Clique esquerdo ou C | RT |
| Escolher a peça | Rolagem vertical | D-pad esquerdo ou direito |
| Girar a peça | R | B |
| Abrir ou fechar o inventário pessoal | I | Y para abrir ou fechar, B para fechar |
| Abrir ou fechar um baú | F | X para abrir ou fechar, B para fechar |
| Navegar pelos slots | Setas | D-pad |
| Transferir a pilha selecionada | Clique ou Enter | A |
| Abrir ou fechar as configurações da partida | Esc | Start |

Para abrir um baú, mire nele de perto. No painel do baú, a transferência vai do inventário do slot selecionado para o outro inventário.

## Verificações

```sh
cargo test --locked
cargo fmt --check
cargo clippy --locked --all-targets
```

## Documentação

- [Design da campanha](docs/design/campanha/README.md)
- [Organização e convenções do projeto](AGENTS.md)
- [Organização dos assets](docs/technical/assets.md)
- [Versionamento](docs/technical/versioning.md)
- [Paleta do menu](docs/design/paleta-menu.md)
