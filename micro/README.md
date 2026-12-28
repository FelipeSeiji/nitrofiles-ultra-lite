# NitroFiles Micro 0.1.4-alpha.1

Edição experimental para Linux x86_64. Execute `./nitrofiles-micro "$HOME"` ou indique uma pasta. Use Esc para fechar. Não substitui a versão instalada. Teste primeiro em pastas de trabalho descartáveis.

O binário estático usa Rust sem std, pequenas rotinas em assembly, chamadas diretas ao Linux e o protocolo X11 local. Para recompilar, use `./build.sh` com Rust, Cargo e o linker do sistema. Não há crates externos. O script usa flags específicas de link. Testado no Debian 13, com XWayland e DISPLAY=:0. Requer socket X11 local, visual TrueColor e fonte 9x15. A autenticação aceita MIT-MAGIC-COOKIE-1 local no início do arquivo Xauthority (primeiros 4096 bytes).

## Controles

Use os botões Novo arquivo e Nova pasta, digite o nome e confirme em Criar. Esc cancela. Ctrl+N abre Nova pasta. Clique para selecionar, clique duplo ou Enter para abrir. Use setas, roda, Home, End e Page Up/Down. Backspace sobe um nível. Ctrl+H alterna ocultos. F5 atualiza. F2 renomeia. Ctrl+C, Ctrl+X e Ctrl+V operam em um item na mesma janela. Delete pede Enter antes da lixeira.

## Limites

A interface usa caracteres ASCII para entrada. Nomes Unicode podem aparecer incorretamente. A janela foi projetada para 800 × 510. Pastas têm limite de 65.536 itens e 2 MiB para nomes com dois bytes adicionais por item. A reserva é virtual e as páginas físicas são ocupadas conforme o uso. Nomes longos, diretórios maiores ou páginas já usadas em visitas anteriores podem elevar o consumo acima de 100 kB. Caminhos são limitados a 4095 bytes. Atualize com F5 após mudanças externas.

Abrir, enviar à lixeira, copiar e mover usam respectivamente xdg-open, gio, cp e mv em /usr/bin. Requer GNU coreutils com --update=none-fail. Transferências bloqueiam a interface. A RAM dos processos auxiliares e do servidor X11 é separada. O modo experimental não instala nem altera associações.

## Comparação

Os resultados publicados comparam a versão 0.1.3 com a Micro. A raiz do repositório contém a 0.1.0. Para repetir o teste, entre em `micro/` e rode `python3 compare.py /caminho/para/0.1.3/nitrofiles ./nitrofiles-micro` com Python 3, libX11, xwininfo e import do ImageMagick. Deixe as janelas visíveis sem interação. O script usa pastas temporárias com zero ou mil arquivos de nomes curtos. Cada versão é iniciada três vezes por cenário. O teste lê /proc/PID/smaps_rollup e schedstat. A primeira coluna é o número de arquivos e a segunda é 0 para 0.1.3 ou 1 para Micro. As listas contêm USS, PSS e RSS em KiB, tempo de CPU em ms durante 0,5 s de repouso, tempo de CPU durante 240 setas em 2 s mais 50 ms de espera (só na pasta com arquivos), e USS, PSS e RSS finais. As últimas quatro linhas mostram medianas.
