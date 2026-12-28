# NitroFiles Ultra Lite

## [NitroFiles Micro 0.1.4-alpha.1](micro/README.md)

Edição experimental em Rust para Linux x86_64 com X11 local ou XWayland. O [executável estático](micro/nitrofiles-micro) usa o protocolo X11 diretamente e não depende de crates externos. A versão original continua na raiz.

Para experimentar a Micro sem substituir a instalação atual, execute na raiz do repositório clonado

```sh
./micro/nitrofiles-micro "$HOME"
```

Para recompilar, rode `./micro/build.sh`. O instalador da raiz continua instalando a versão 0.1.0.

Nos [testes locais](micro/resultados.txt), a mediana da memória residente do processo foi de 60 KiB em uma pasta vazia e 84 KiB com 1.000 arquivos de nomes curtos. O consumo varia com o conteúdo da pasta e exclui o servidor gráfico e ferramentas auxiliares. Consulte os [limites da Micro](micro/README.md#limites) antes de usar.

## NitroFiles Ultra Lite 0.1.0
Gerenciador de arquivos em Rust para Linux x86_64 com X11 ou XWayland. Testado no Debian 13. Use libX11.so.6, xdg-open, gio e GNU coreutils com suporte a --update=none-fail.

Execute `./nitrofiles "$HOME"` ou passe outra pasta. Para compilar e testar use `cargo build --release --locked` e `cargo test --locked`. O executável compilado fica em target/release.

Setas, Home, End, Page Up/Down e roda do mouse navegam. Enter ou clique duplo abre. Backspace sobe. Ctrl+H alterna ocultos. F5 atualiza. Esc cancela ou fecha. Ctrl+N cria pasta. F2 edita o nome. Ctrl+C/X/V copia, recorta e cola um item na mesma janela. Del pede confirmação para a lixeira com Enter. Destinos existentes são recusados.

A janela espera eventos, processa até 64 por lote e repinta as linhas da seleção quando a lista permanece parada. A rolagem redesenha a área visível. Sem miniaturas, monitoramento periódico ou indexação. Todos os nomes da pasta são carregados e ordenados em RAM. Diretórios grandes aumentam o uso. Operações longas bloqueiam a janela. A fonte X11 básica tem repertório limitado, com escapes para caracteres fora de Latin-1. A entrada de nomes é mais confiável em ASCII.

Execute `./medir.sh /caminho` sem interagir. Uma amostra local após 0,5 s mostrou PSS de 893 KiB para pasta vazia e 875 KiB para 1.000 arquivos .txt vazios. RSS de 3052 e 3068 KiB. Zero ticks em dois segundos ociosos nos dois casos. A parcela compartilhada varia conforme o ambiente. A medição considera apenas o processo principal e exclui o servidor gráfico e ferramentas externas.

## Instalação para o usuário

```sh
git clone https://github.com/FelipeSeiji/nitrofiles-ultra-lite.git
cd nitrofiles-ultra-lite
./instalar.sh
```

O instalador copia o binário para `~/.local/bin` e cria uma entrada no menu de aplicativos. Para recompilar com Rust e Cargo, rode `./build.sh` antes da instalação.
