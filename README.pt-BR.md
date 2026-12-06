<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Logotipo do Fylix"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>Um explorador de arquivos rápido para Windows, renderizado por GPU, que nunca trava.</b><br>
Escrito em Rust, com base no GPUI, distribuído em um único executável independente.</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="Última versão"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 e 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <b>Português (Brasil)</b></p>

<p align="center"><img src=".github/assets/preview.png" alt="Fylix no modo escuro com o painel de pré-visualização aberto"></p>

## Por que o Fylix

**Sempre responsivo.** Listagem de diretórios, ordenação, miniaturas, cálculo de tamanho de pastas,
busca e operações de arquivo rodam fora da thread de interface. Um compartilhamento de rede offline
ou uma pasta com 100.000 arquivos nunca travam a rolagem, a digitação ou a troca de abas.

**Busca instantânea.** Filtre a pasta atual de forma aproximada enquanto digita, percorra subpastas
em velocidade nativa ou pesquise todo o computador com um índice local de nomes. Com o serviço
opcional em segundo plano, o Fylix lê diretamente a tabela mestra de arquivos NTFS (MFT) e acompanha
o diário USN para manter o índice sempre atualizado.

**Operações rápidas e confiáveis.** Pastas locais grandes vão para a Lixeira do Windows em uma
fração de segundo e podem ser restauradas normalmente. Cópias e movimentações exibem progresso ao
vivo, entram em fila por disco físico, permitem pausar e desfazer, e copiam arquivos pequenos em
paralelo em SSDs locais.

**Feito para trabalhar com muitas pastas.** Abas verticais na barra lateral podem ser fixadas ou
salvas como espaços de trabalho nomeados. Qualquer aba se divide em dois painéis com navegação
sincronizada e comparação de pastas. Arraste arquivos para abas, favoritos ou segmentos da barra de
caminho para movê-los direto ao destino.

**Respeita seu sistema e privacidade.** Zero telemetria e sem conexões ocultas. O Fylix só escreve
no Registro se você ativar “Abrir pastas no Fylix” (fazendo backup dos valores anteriores para
restaurar tudo ao desativar), e extensões de shell de terceiros rodam em processo isolado para nunca
derrubar o Fylix.

Se o Fylix for útil para você, uma ⭐ no GitHub ajuda outras pessoas a descobrirem o projeto.

## Recursos

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Visualização dividida com detalhes à esquerda e ícones à direita"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Menu de contexto nativo do Fylix mostrando Definir como fundo do Fylix"></td>
  </tr>
  <tr>
    <td>Divida qualquer aba em dois painéis com navegação sincronizada, comparação de pastas e modos independentes.</td>
    <td>Um menu de contexto próprio e veloz, com comandos fixados do Windows e o menu completo do shell a um clique.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Visualização rápida renderizando Markdown com checklist, tabela e bloco de código"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Janela de Propriedades do Fylix exibindo uso de espaço por categoria"></td>
  </tr>
  <tr>
    <td>Visualização rápida (Espaço) para Markdown estilo GitHub, imagens, PDFs, Office e código com realce de sintaxe.</td>
    <td>Janela de Propriedades própria (Alt+Enter) com gráfico de uso de espaço, hash SHA-256 e desbloqueio de downloads.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Visualização em ícones no tema claro com painel de pré-visualização"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Configurações de aparência com temas, materiais de fundo e cores de destaque"></td>
  </tr>
  <tr>
    <td>Modos de detalhes, ícones (até 256 px) e colunas com painel de pré-visualização redimensionável.</td>
    <td>Temas claro, escuro, cinza escuro e do sistema, materiais Mica/Acrylic/Sólido, cores personalizadas e imagem de fundo.</td>
  </tr>
</table>

### Navegar e organizar

- **Três modos de exibição**: Detalhes, ícones (até 256 px via `Ctrl+roda do mouse`) e colunas.
  Detalhes oferece árvores expansíveis, ordenação por múltiplas colunas, reordenação de colunas,
  destinos de atalhos e grupos recolhíveis. Cada pasta lembra sua própria visualização e ordenação.
- **Abas, espaços de trabalho e painel duplo**: Fixe abas, salve grupos como espaços de trabalho,
  arraste uma aba para fora para abrir uma janela própria ou divida qualquer aba em dois painéis com
  pré-visualização compartilhada, navegação sincronizada e comparação. Clique do meio ou `Ctrl+clique`
  abre em uma nova aba.
- **Janela única por padrão**: Pastas abertas por outros apps, `Win+E` ou abrir o Fylix novamente
  adicionam uma aba à janela ativa (pode ser desativado nas Configurações). Com “Novas janelas abrem
  em: Últimas abas”, suas janelas e abas retornam ao reiniciar.
- **Favoritos, Início e Prateleira**: Fixe pastas como blocos ou lista, reordene ou remova arrastando
  e defina apelidos sem renomear a pasta no disco. Itens do Acesso Rápido do Windows aparecem
  automaticamente. Reúna arquivos de várias pastas na Prateleira e conte com pastas que abrem
  automaticamente ao arrastar.
- **Interface flexível e gestos**: Redimensione ou recolha a barra lateral para ícones (`Ctrl+B`),
  oculte seções, navegue rápido pelo `›` na barra de caminho, deslize com dois dedos no touchpad para
  voltar/avançar e ajuste a escala (80%–150%) sobre o DPI do Windows.
- **Paleta de comandos e atalhos**: Pressione `Ctrl+Shift+P` para qualquer comando e personalize todos
  os atalhos em Configurações › Atalhos de teclado.

### Pré-visualização e Visualização rápida

- Painel redimensionável e **Visualização rápida (`Espaço`)** para imagens (inclusive SVG), PDFs,
  Word, Excel, PowerPoint, Markdown, código e texto com realce, arquivos compactados, `.gz` e pastas.
- Miniaturas reais de quadros de vídeo e primeira página de PDF. Dê zoom com `Ctrl+roda` ou configure
  `Espaço` para delegar a um visualizador externo como o QuickLook.

### Busca

- Filtragem aproximada instantânea na pasta atual, busca recursiva rápida em subpastas e busca
  indexada em todo o PC com filtros por tipo, extensão, tamanho e data ([sintaxe de busca](#sintaxe-de-busca)).
- Busca de conteúdo dentro de arquivos de texto, código, PDFs e documentos do Office.
- Resultados globais priorizam arquivos e pastas abertos com frequência (apenas local; configurável em
  Configurações › Busca).

### Operações de arquivo

- Baseadas no mecanismo do Windows com progresso ao vivo, pausa, desfazer e refazer. Tarefas no mesmo
  disco físico entram em fila automaticamente. Verificação opcional após cópia, cópia paralela de
  pequenos arquivos em SSDs locais ou integração com ferramentas externas como TeraCopy *(experimental)*.
- Renomeação em lote, “Mover para nova pasta” e menu ao arrastar com botão direito ou soltar com `Alt`.
- **Janela de Propriedades (`Alt+Enter`)** com detalhamento de espaço, atributos, aplicativo padrão,
  SHA-256 e desbloqueio de arquivos baixados.
- **Lixeira rápida**: Em unidades locais, pastas enormes vão para a Lixeira em milissegundos e
  restauram normalmente; unidades de rede, OneDrive, arquivos em uso ou políticas usam o mecanismo do
  Windows automaticamente (pode ser desativado nas Configurações).

### Rede, nuvem, dispositivos e arquivos compactados

- **Rede e locais remotos**: Compartilhamentos SMB offline falham rápido e exibem o último conteúdo
  conhecido; `\\servidor` lista os compartilhamentos. Suporte nativo a SFTP e WebDAV *(experimental;
  HTTP simples exige permissão explícita por local)*.
- **Nuvem e USB**: Status de sincronização do OneDrive sem baixar arquivos somente online durante a
  pré-visualização. Celulares e dispositivos MTP via USB em Este Computador (somente leitura).
- **Arquivos compactados**: Visualize e extraia ZIP, 7z (inclusive com senha), tar (`.gz`, `.xz`,
  `.bz2`, `.zst`) e RAR; compacte para ZIP. RAR e tar `.xz`/`.bz2`/`.zst` utilizam a `libarchive`
  embutida no Windows (melhor no Windows 11 23H2+).

### Integração com o Windows e eficiência

- **Menus isolados**: Menus abrem em janelas pop-up dedicadas para nunca cortar nas bordas. Fixe
  comandos de “Mais opções” (Git Bash, Windows Terminal, VS Code, 7-Zip, NanaZip…) no menu principal;
  `Shift+botão direito` mostra opções estendidas.
- **API de integração**: Lançadores e scripts (Listary, ALTRun, AutoHotkey, PowerShell) leem janelas,
  abas e seleção ou disparam comandos via JSON ([docs/integration.md](docs/integration.md)).
- **Econômico em repouso**: Zero redesenhos sem mudança na tela, indexação no modo de eficiência do
  Windows e liberação de cache na bandeja do sistema.
- **Manipulador de pastas opcional *(experimental)***: Abre pastas e “Mostrar na pasta” no Fylix em
  vez do Explorador (com opção para `Win+E` e barra de tarefas); ao desligar, tudo é restaurado.
- **Atualizações e idiomas**: Atualizações assinadas em segundo plano aplicadas ao reiniciar. Builds
  nativos x64 e ARM64, lista de atalhos da barra de tarefas, ejeção segura de USB, backup de
  configurações, suporte a leitores de tela e 7 idiomas.

## Desempenho

<p align="center"><img src=".github/assets/responsive.gif" alt="Fylix abrindo uma pasta com 100.000 arquivos, rolando suavemente, reordenando por tamanho e filtrando em tempo real"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Buscando um documento em 100.000 arquivos e subpastas no Explorador do Windows versus Fylix (velocidade 2×; cronômetro em segundos reais)"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Enviando 20.000 arquivos (~320 MB) para a Lixeira do Windows: Fylix 0.1.0 em 0,19 s versus Explorador do Windows em 2,8 s (tempo real)"></p>

| Benchmark | Fylix 0.1.0 | Explorador do Windows |
| --- | --- | --- |
| Abrir pasta com 100.000 arquivos (inicialização a frio) | **0,23 s** até listagem completa (1.º quadro 142 ms; listar + ordenar headless 80 ms, 31 MB RAM pico) | — |
| Buscar 1 arquivo em 100.000 arquivos e subpastas | **< 1,2 s** (resultados enquanto digita) | 8,5 s |
| Enviar 20.000 arquivos (~320 MB) para a Lixeira | **0,19 s** (restaurável pela Lixeira) | 2,8 s |

<details>
<summary>Como foi medido</summary>

Medido em um PC Windows 11 Pro (build 26300) com AMD Ryzen 7 9800X3D, 128 GB de RAM e SSD NVMe, com
proteção em tempo real do Windows Defender ativa e caches de sistema de arquivos aquecidos.

- **Pasta de 100.000 arquivos**: Gerada com `cargo run --release -p genfiles -- 100000` (100.001
  itens). Inicialização a frio é a mediana de três execuções de `fylix <pasta> --bench startup`
  (`first_frame_ms`: 141,9 ms, `first_listing_ms`: 225,2 ms, p95 de quadro ao carregar: 17,0 ms).
  Medição sem interface via `fylix <pasta> --bench list` (`list_total_ms`: 79,7 ms, pico de memória:
  30,7 MB).
- **Busca em 100.000 arquivos**: Ambos os programas pesquisaram um PDF dentro de uma subpasta na
  mesma árvore de 100.000 arquivos fora do índice do Windows Search.
- **Lixeira**: Duas pastas idênticas de 20.000 arquivos (20 subpastas × 1.000 arquivos, ~320 MB cada)
  no mesmo NVMe: Fylix (`0,187 s`) versus Explorador do Windows (`2,795 s`), ambas restauráveis.

Meça no seu próprio computador quando quiser:

```bash
fylix --bench list     # listar e ordenar 100.000 itens sem interface
fylix --bench index    # medir a indexação completa do disco
```

</details>

## Instalação

Baixe a versão mais recente em [Releases](https://github.com/seanmars/fylix/releases):

- **Executável avulso** (`fylix-<version>.exe`): Sem dependências externas, roda de qualquer pasta.
  Salva configurações em `%APPDATA%\Fylix` e cache/logs em `%LOCALAPPDATA%\Fylix`. Para **modo
  totalmente portátil**, crie um arquivo vazio `portable` (ou uma pasta `data`) ao lado de
  `fylix.exe`.
- **Instalador** (`fylix-<version>-setup.exe`): Instala para seu usuário sem administrador ou para
  todos em Arquivos de Programas, adicionando menu Iniciar e entrada em Configurações › Aplicativos.

Para PCs ARM64, use os arquivos `-arm64` (`fylix-<version>-arm64.exe` ou
`fylix-<version>-arm64-setup.exe`). Os builds ainda não possuem assinatura Authenticode; veja
[Verificar downloads](#verificar-downloads).

<details>
<summary><b>Serviço opcional de busca em segundo plano</b></summary>

Ativar **Configurações › Busca › Atualizações ao vivo** instala um serviço leve do Windows
(`FylixIndex`, exige aprovação de administrador uma vez). Lê apenas a MFT e o diário USN do NTFS —
nunca o conteúdo dos arquivos — e pode ser removido no mesmo local.

</details>

## Sintaxe de busca

Pressione `Ctrl+F` e use `Tab` para alternar o escopo (**esta pasta**, **subpastas** ou **este PC**)
e os filtros. A pasta atual filtra de modo aproximado (`rprt` encontra `report`); iniciar com `'`
(`'report`) exige correspondência exata.

| Filtro | Exemplo | Significado |
| --- | --- | --- |
| `type:` | `type:image;video`, `type:folder` | Categoria: `folder`, `document`, `image`, `audio`, `video`, `archive`, `code`, `app` |
| `ext:` ou `*.` | `ext:pdf;docx`, `*.png` | Extensão do arquivo |
| `size:` | `size:>10mb`, `size:1mb..10mb`, `size:large` | Tamanho (`empty`, `tiny`, `small`, `medium`, `large`, `huge`, `gigantic`) |
| `dm:` | `dm:today`, `dm:7d`, `dm:2026-12`, `dm:>2026-01-01` | Data de modificação: palavra-chave, período relativo ou intervalo |
| `file:` / `folder:` | `folder: photos` | Apenas arquivos ou apenas pastas |
| `pasta\nome` | `docs\report` | Item dentro de uma pasta que corresponda a `docs` |
| `content:` | `content:"prazo"` | Texto dentro de arquivos, incluindo PDF e Office (pasta e subpastas) |

## Teclado

<details>
<summary>Atalhos</summary>

| Teclas | Ação |
| --- | --- |
| `Ctrl+T` | Ir para uma pasta (recentes, abas abertas e caminhos) |
| `Ctrl+Shift+P` | Paleta de comandos (personalize atalhos nas Configurações) |
| `Ctrl+N` | Nova janela na pasta atual |
| `Ctrl+W` · `Ctrl+Shift+T` | Fechar aba (ou painel ativo) · reabrir aba fechada |
| `Ctrl+Tab` · `Ctrl+Shift+Tab` · `Ctrl+1…9` | Alternar abas |
| `Ctrl+Shift+S` · `Ctrl+Shift+D` | Painel duplo: navegação sincronizada · comparar pastas |
| `Alt+C` · `Alt+M` | Visualização dividida: copiar · mover seleção para o outro painel |
| `Ctrl+F` · `Ctrl+Shift+F` · `Ctrl+K` | Buscar nesta pasta · subpastas · computador inteiro |
| `Ctrl+L` · `Alt+D` | Editar o caminho |
| `F6` · `Shift+F6` | Alternar regiões principais |
| `Tab` · `Shift+Tab` | Percorrer paradas de foco |
| `Alt+←` · `Alt+→` · `Alt+↑` | Voltar · avançar · subir nível |
| `F5` · `Ctrl+R` | Atualizar |
| `Espaço` | Visualização rápida |
| `Alt+Enter` | Propriedades |
| `F2` | Renomear (vários selecionados: renomeação em lote) |
| `Shift+F10` | Menu de contexto |
| `Ctrl+Shift+N` | Nova pasta |
| `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | Copiar · recortar · colar |
| `Ctrl+Shift+C` | Copiar caminho completo |
| `Ctrl+Z` · `Ctrl+Y` / `Ctrl+Shift+Z` | Desfazer · refazer última operação |
| `Ctrl+Shift+A` | Adicionar à Prateleira |
| `Delete` · `Shift+Delete` | Lixeira · excluir permanentemente |
| `Ctrl+H` | Mostrar/ocultar itens ocultos |
| `Ctrl+B` | Recolher/expandir barra lateral |
| `Ctrl+Shift+1…4` · `Ctrl+Shift+6` | Ícones (extragrandes a pequenos) · detalhes |
| `Ctrl+,` | Configurações |

</details>

## Acessibilidade

O Fylix oferece suporte a leitores de tela do Windows via UI Automation (Narrador, NVDA e JAWS) e
foi verificado com o NVDA. Consulte o [guia de teclado](docs/keyboard.md) completo e relate falhas
em [Issues](https://github.com/seanmars/fylix/issues) informando seu leitor de tela e versão.

## Perguntas frequentes

<details>
<summary><b>A licença AGPL-3.0 restringe o uso do Fylix em casa ou no trabalho?</b></summary>

Não. A AGPL-3.0 impõe obrigações apenas se você distribuir uma versão modificada ou oferecê-la como
serviço em rede. O uso pessoal ou corporativo é livre.

</details>

<details>
<summary><b>O que o Fylix altera no meu sistema?</b></summary>

Nada sem sua permissão. Configurações e cache ficam em `%APPDATA%\Fylix` e `%LOCALAPPDATA%\Fylix`
(ou na pasta `data` em modo portátil). O serviço opcional registra `FylixIndex`; a opção “Abrir
pastas no Fylix” escreve apenas em `HKEY_CURRENT_USER\Software\Classes` (com backup para restaurar
com `fylix --restore-explorer`) e solicita UAC uma vez para registrar uma classe COM sem elevação
para programas executados como administrador.

</details>

<details>
<summary><b>Como removo o Fylix completamente?</b></summary>

Em **Configurações › Sobre › Remover o Fylix deste PC** (ou Configurações › Aplicativos no caso do
instalador), ou no terminal com `fylix --uninstall` (`--keep-settings`, `--quiet`, `--dry-run`). Ao
excluir o executável manualmente, desative antes “Abrir pastas no Fylix” ou execute
`fylix --restore-explorer`.

</details>

<details>
<summary><b>Por que o SmartScreen ou meu antivírus exibem um alerta?</b></summary>

Os executáveis ainda não possuem assinatura Authenticode. Cada versão traz checksums SHA-256,
assinaturas minisign, atestação de build do GitHub (`gh attestation verify fylix-<version>.exe -R seanmars/fylix`)
e links do VirusTotal, além da opção de compilar direto do código-fonte.

</details>

<details>
<summary><b>Haverá versão para Linux ou macOS?</b></summary>

Não há planos no momento. Embora `crates/core` e `crates/formats` sejam amplamente portáveis, os
ganhos centrais de velocidade do Fylix dependem de APIs nativas do Windows (MFT/USN do NTFS,
isolamento de extensões do shell, Lixeira rápida).

</details>

## Limites de design

Para manter o Fylix rápido, previsível e sustentável, alguns pedidos ficam fora de escopo:

- **Plugins dentro do processo**: Código de terceiros no processo principal traz travamentos e
  quebras. **Use em vez disso:** a [API de integração](docs/integration.md) JSON externa.
- **Injeção de código em outros apps** (substituição de diálogos Abrir/Salvar).
- **Execução automática como administrador**: O Fylix roda sempre com permissões padrão; o UAC do
  Windows cuida apenas de ações pontuais que exijam elevação.
- **Atalhos para um único app**, **acesso de rede não solicitado**, **navegador embutido** e
  **recursos que deixem o programa mais lento**.
- **Pull requests (por enquanto)**: PRs externos não são aceitos no momento (veja
  [CONTRIBUTING.md](CONTRIBUTING.md)); relatos e sugestões são bem-vindos em
  [Issues](https://github.com/seanmars/fylix/issues).

## Relatar um problema

Use **Configurações › Sobre › Relatar um problema › Abrir uma issue no GitHub** (anonimiza dados
pessoais automaticamente) ou consulte `%LOCALAPPDATA%\Fylix\fylix.log`.

## Compilar do código-fonte

Requisitos: Windows 10 ou 11, ferramentas MSVC do Visual Studio e `rustup`.

```bash
cargo fylix                                     # compilar e executar
cargo fylix -- "C:\Windows"                     # abrir uma pasta
cargo nextest run --workspace --test-threads 1  # testes em série
cargo lint                                      # clippy estrito como no CI
```

| Caminho | Descrição |
| --- | --- |
| `crates/core` | Modelo independente de plataforma: listagem, ordenação, filtros, busca e índice |
| `crates/formats` | Parsers de pré-visualização e conteúdo: Office, Markdown, texto PDF, EXIF, codificações, realce |
| `crates/remote` | Backends remotos (SFTP e WebDAV) |
| `crates/platform` | Camada de sistema operacional sem UI: operações, menus isolados, unidades, Lixeira |
| `crates/ui` | Sistema de design e componentes GPUI |
| `crates/app` | Aplicativo desktop GPUI e integração com o Windows |
| `crates/indexd` | Serviço opcional em segundo plano (NTFS MFT e USN) |
| `crates/notes` | Notas de versão e changelogs localizados |
| `tools/xtask` | Automação de release, licenças e empacotamento |

## Verificar downloads

- **Atestação do GitHub**: `gh attestation verify fylix-<version>.exe -R seanmars/fylix`
- **Assinatura Minisign**: Todo artefato traz `.minisig`; o atualizador interno só instala arquivos
  assinados com a chave do Fylix.

## Privacidade

O Fylix não coleta telemetria nem envia dados sobre seus arquivos. Conecta-se à rede apenas para
verificar atualizações no GitHub Releases (desativável), baixar uma atualização aprovada por você e
acessar locais SMB, SFTP ou WebDAV que você abrir. Em **Configurações › Sobre › Atualizações › Rota
de download** é possível definir um espelho HTTPS ou proxy HTTP próprio, mantendo a verificação
criptográfica minisign.

## Agradecimentos

O Fylix é construído sobre o [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) da
Zed e os crates listados em [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). A sintaxe de busca
se inspira no [Everything](https://www.voidtools.com/), o visual no [Files](https://files.community/)
e a barra lateral de abas no Arc.

O Fylix nasceu originalmente como um fork do [Arke](https://github.com/Koimsurai/Arke), de Koimsurai
e seus colaboradores. Obrigado pela base sobre a qual foi construído.

## Licença

Licenciado sob [AGPL-3.0](LICENSE). O Fylix é uma versão modificada do
[Arke](https://github.com/Koimsurai/Arke), derivada do commit `fff996f` (2026-12-05) e renomeada
para Fylix em 2026-12-06; os avisos de direitos autorais originais são preservados. Avisos de
terceiros constam em [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) e os textos completos das
licenças em [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
