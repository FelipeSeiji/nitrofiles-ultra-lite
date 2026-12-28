# NitroFiles Ultra Lite — Micro 0.1.4-alpha.1

A Micro é a versão oficial do NitroFiles para Linux x86_64. O comando continua sendo `nitrofiles`. Esta edição ainda está em fase alfa. A [versão anterior 0.1.0](https://github.com/FelipeSeiji/nitrofiles-ultra-lite/tree/af6cfc5ba93757bd505294185dccce008f3317c1) permanece no histórico.

## Instalação

```sh
git clone https://github.com/FelipeSeiji/nitrofiles-ultra-lite.git
cd nitrofiles-ultra-lite
./instalar.sh
```

O instalador grava o [executável](nitrofiles) em `~/.local/bin/nitrofiles` e atualiza o atalho no menu do usuário. Para testar sem instalar, rode `./nitrofiles "$HOME"`. Esc fecha a janela.

O binário estático usa Rust sem std, pequenas rotinas em assembly, chamadas diretas ao Linux e o protocolo X11 local. Para recompilar, use `./build.sh` com Rust, Cargo e o linker do sistema. Não há crates externos. O script usa flags específicas de link. Testado no Debian 13, com XWayland e DISPLAY=:0. Requer socket X11 local, visual TrueColor e fonte 9x15. A autenticação aceita MIT-MAGIC-COOKIE-1 local no início do arquivo Xauthority (primeiros 4096 bytes).

## Controles

Use os botões Novo arquivo e Nova pasta, digite o nome e confirme em Criar. Esc cancela. Ctrl+N abre Nova pasta. Clique para selecionar, clique duplo ou Enter para abrir. Use setas, roda, Home, End e Page Up/Down. Backspace sobe um nível. Ctrl+H alterna ocultos. F5 atualiza. F2 renomeia. Ctrl+C, Ctrl+X e Ctrl+V operam em um item na mesma janela. Delete pede Enter antes da lixeira.

## Limites

A interface usa caracteres ASCII para entrada. Nomes Unicode podem aparecer incorretamente. A janela foi projetada para 800 × 510. Pastas têm limite de 65.536 itens e 2 MiB para nomes com dois bytes adicionais por item. Caminhos são limitados a 4095 bytes. Atualize com F5 após mudanças externas.

Abrir, enviar à lixeira, copiar e mover usam respectivamente xdg-open, gio, cp e mv em /usr/bin. Requer GNU coreutils com --update=none-fail. Transferências bloqueiam a interface. O modo experimental não instala nem altera associações.
