<p align="center"><img src="crates/app/assets/brand/fylix-vine.svg" width="96" alt="Logotipo de Fylix"></p>

<h1 align="center">Fylix</h1>

<p align="center"><b>Un explorador de archivos rápido para Windows, renderizado por GPU, que nunca se congela.</b><br>
Escrito en Rust, impulsado por GPUI, distribuido en un único ejecutable independiente.</p>

<p align="center">
  <a href="https://github.com/seanmars/fylix/releases"><img src="https://img.shields.io/github/v/release/seanmars/fylix?label=download" alt="Última versión"></a>
  <a href="https://github.com/seanmars/fylix/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/seanmars/fylix/ci.yml?label=CI" alt="CI"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4" alt="Windows 10 y 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <b>Español</b> · <a href="README.pt-BR.md">Português (Brasil)</a></p>

<p align="center"><img src=".github/assets/preview.png" alt="Fylix en modo oscuro con el panel de vista previa abierto"></p>

## Por qué Fylix

**Siempre fluido.** El listado de carpetas, la ordenación, las miniaturas, el cálculo de tamaños,
la búsqueda y las operaciones con archivos se ejecutan fuera del hilo de la interfaz. Ni un recurso
compartido desconectado ni una carpeta con 100.000 archivos bloquean el desplazamiento, la escritura
o el cambio de pestañas.

**Búsqueda instantánea.** Filtra la carpeta actual de forma difusa mientras escribes, recorre
subcarpetas a velocidad nativa o busca en todo tu equipo mediante un índice local de nombres. Con el
servicio opcional en segundo plano, Fylix lee directamente la tabla maestra de archivos NTFS (MFT) y
sigue el diario de cambios USN para mantener el índice siempre al día.

**Operaciones de archivos rápidas y fiables.** Las carpetas locales grandes pasan a la Papelera de
reciclaje de Windows en una fracción de segundo y se restauran con normalidad. Las copias y
movimientos muestran progreso en vivo, se encolan por disco físico, admiten pausa y deshacer, y
copian lotes de archivos pequeños en paralelo en SSD locales.

**Diseñado para trabajar con muchas carpetas.** Las pestañas verticales en la barra lateral pueden
fijarse o guardarse como espacios de trabajo con nombre. Cualquier pestaña se divide en doble panel
con navegación sincronizada y comparación de carpetas. Arrastra archivos sobre pestañas, favoritos o
segmentos de la ruta para soltarlos allí al instante.

**Respeta tu sistema y privacidad.** Cero telemetría y sin conexiones ocultas. Fylix solo escribe en
el registro si activas «Abrir carpetas en Fylix» (respaldando los valores previos para restaurarlos
al desactivarlo), y las extensiones del shell de terceros se ejecutan en un proceso aislado para que
ninguna pueda colgar Fylix.

Si Fylix te resulta útil, una ⭐ en GitHub ayuda a que más personas descubran el proyecto.

## Características

<table>
  <tr>
    <td width="50%"><img src=".github/assets/split-view.png" alt="Vista dividida con detalles a la izquierda e iconos a la derecha"></td>
    <td width="50%"><img src=".github/assets/context-menu.png" alt="Menú contextual nativo de Fylix con Establecer como fondo de Fylix"></td>
  </tr>
  <tr>
    <td>Divide cualquier pestaña en dos paneles con navegación sincronizada, comparación de carpetas y vistas independientes.</td>
    <td>Un menú contextual propio y veloz, con comandos fijados de Windows y el menú completo del shell a un clic.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/quick-look.png" alt="Vista rápida renderizando un archivo Markdown con lista de tareas, tabla y código"></td>
    <td width="50%"><img src=".github/assets/properties.png" alt="Ventana de Propiedades de Fylix mostrando el desglose de espacio"></td>
  </tr>
  <tr>
    <td>Vista rápida (Espacio) para Markdown estilo GitHub, imágenes, PDF, Office y código con resaltado de sintaxis.</td>
    <td>Ventana de Propiedades propia (Alt+Enter) con desglose visual de espacio, hashes SHA-256 y desbloqueo de descargas.</td>
  </tr>
  <tr>
    <td width="50%"><img src=".github/assets/icons-light.png" alt="Vista de iconos en tema claro con panel de vista previa"></td>
    <td width="50%"><img src=".github/assets/themes.png" alt="Configuración de apariencia con temas, materiales de fondo y colores de acento"></td>
  </tr>
  <tr>
    <td>Vistas de detalles, iconos (hasta 256 px) y columnas con panel de vista previa redimensionable.</td>
    <td>Temas claro, oscuro, gris oscuro y del sistema, materiales Mica/Acrylic/Sólido, acentos personalizados e imagen de fondo.</td>
  </tr>
</table>

### Navegar y organizar

- **Tres vistas**: Detalles, iconos (ajustables hasta 256 px con `Ctrl+rueda`) y columnas. Detalles
  admite árboles expandibles en línea, ordenación por varias columnas, reordenación de columnas,
  destinos de enlaces y agrupación plegable. Cada carpeta recuerda su propia vista y ordenación.
- **Pestañas, espacios de trabajo y doble panel**: Fija pestañas, guarda conjuntos como espacios de
  trabajo, arrastra una pestaña fuera para crear su propia ventana o divide cualquier pestaña en dos
  paneles con vista previa compartida, navegación sincronizada y comparación. Clic central o
  `Ctrl+clic` abre en una nueva pestaña.
- **Ventana única por defecto**: Las carpetas abiertas desde otras apps, `Win+E` o relanzar Fylix
  añaden una pestaña a la ventana activa (desactivable en Configuración). Con «Las ventanas nuevas se
  abren en: Últimas pestañas», tus ventanas y pestañas regresan tras reiniciar.
- **Favoritos, Inicio y Estante**: Fija carpetas como mosaicos o lista, reordena o quita arrastrando
  y asigna alias sin renombrar las carpetas reales. Las carpetas fijadas en Acceso rápido de Windows
  aparecen automáticamente. Usa el Estante para reunir archivos de varias carpetas y las carpetas
  automáticas al arrastrar.
- **Interfaz flexible y gestos**: Redimensiona o colapsa la barra lateral a iconos (`Ctrl+B`), oculta
  secciones, salta con `›` en la barra de ruta, desliza con dos dedos en el panel táctil para ir
  atrás/adelante y ajusta la escala (80%–150%) sobre el DPI de Windows.
- **Paleta de comandos y atajos**: Pulsa `Ctrl+Mayús+P` para ejecutar cualquier comando y personaliza
  cada atajo en Configuración › Atajos de teclado.

### Vista previa y Vista rápida

- Panel de vista previa redimensionable y **Vista rápida (`Espacio`)** para imágenes (incluido SVG),
  PDF, Word, Excel, PowerPoint, Markdown, código y texto con resaltado, archivos comprimidos, `.gz` y
  carpetas.
- Miniaturas reales de fotogramas de vídeo y primera página de PDF. Haz zoom con `Ctrl+rueda` en
  Vista rápida o delega `Espacio` a un visor externo como QuickLook.

### Búsqueda

- Filtrado difuso instantáneo en la carpeta actual, búsqueda recursiva rápida en subcarpetas y
  búsqueda indexada en todo el PC con filtros por tipo, extensión, tamaño y fecha
  ([sintaxis de búsqueda](#sintaxis-de-búsqueda)).
- Búsqueda de contenido dentro de archivos de texto, código, PDF y documentos de Office.
- Los resultados globales priorizan los elementos que abres con frecuencia (solo local; desactivable
  en Configuración › Búsqueda).

### Operaciones de archivos

- Respaldadas por el motor de Windows con progreso en vivo, pausa, deshacer y rehacer. Las tareas en
  el mismo disco físico se encolan automáticamente. Incluye verificación opcional tras copiar, copia
  paralela de archivos pequeños en SSD locales y delegación a herramientas externas como TeraCopy
  *(experimental)*.
- Renombrado por lotes, «Mover a nueva carpeta» y menú de mover/copiar/acceso directo al arrastrar
  con el botón derecho o soltar con `Alt`.
- **Ventana de Propiedades (`Alt+Enter`)** con desglose de espacio por categoría y subcarpeta,
  atributos, app predeterminada, SHA-256 y desbloqueo de archivos descargados.
- **Papelera rápida**: En unidades locales, carpetas masivas pasan a la Papelera en milisegundos y
  se restauran normalmente; unidades de red, OneDrive, archivos en uso o políticas recurren al motor
  estándar de Windows (desactivable en Configuración).

### Red, nube, dispositivos y archivos comprimidos

- **Red y ubicaciones remotas**: Los recursos SMB sin conexión fallan rápido y muestran el último
  contenido conocido; `\\servidor` lista los recursos compartidos. Soporte integrado de SFTP y WebDAV
  *(experimental; HTTP plano solo con aprobación explícita por ubicación)*.
- **Nube y USB**: Estado de sincronización de OneDrive sin descargar archivos solo en la nube al
  previsualizar. Teléfonos y dispositivos MTP por USB bajo Este equipo (solo lectura).
- **Archivos comprimidos**: Explora y extrae ZIP, 7z (incluidos protegidos con contraseña), tar
  (`.gz`, `.xz`, `.bz2`, `.zst`) y RAR; comprime a ZIP. RAR y tar `.xz`/`.bz2`/`.zst` usan la
  `libarchive` integrada en Windows (mejor en Windows 11 23H2+).

### Integración con Windows y eficiencia

- **Menús aislados**: Los menús abren en ventanas emergentes propias para no cortarse en los bordes.
  Fija comandos desde «Más opciones» (Git Bash, Windows Terminal, VS Code, 7-Zip, NanaZip…) al menú
  principal; `Mayús+clic derecho` añade opciones extendidas.
- **API de integración**: Lanzadores y scripts (Listary, ALTRun, AutoHotkey, PowerShell) pueden leer
  ventanas, pestañas y selección o ejecutar comandos vía JSON ([docs/integration.md](docs/integration.md)).
- **Eficiente en reposo**: Cero redibujos sin cambios, indexación en modo eficiencia de Windows y
  liberación de caché en la bandeja del sistema.
- **Manejador de carpetas opcional *(experimental)***: Abre carpetas y «Mostrar en carpeta» en Fylix
  en lugar del Explorador (con opción para `Win+E` y barra de tareas); al desactivarlo todo vuelve a
  su estado original.
- **Actualizaciones e idiomas**: Actualizaciones firmadas en segundo plano que se aplican al reiniciar.
  Compilaciones nativas x64 y ARM64, lista de accesos directos, expulsión segura USB, respaldo de
  ajustes, soporte para lectores de pantalla y 7 idiomas.

## Rendimiento

<p align="center"><img src=".github/assets/responsive.gif" alt="Fylix abriendo una carpeta con 100.000 archivos, desplazándose, reordenando por tamaño y filtrando en tiempo real"></p>

<p align="center"><img src=".github/assets/search-compare.gif" alt="Buscando un documento entre 100.000 archivos y subcarpetas en el Explorador de Windows frente a Fylix (velocidad 2×; reloj en segundos reales)"></p>

<p align="center"><img src=".github/assets/delete-compare.gif" alt="Enviando 20.000 archivos (~320 MB) a la Papelera de reciclaje de Windows: Fylix 0.1.0 en 0,19 s frente al Explorador de Windows en 2,8 s (tiempo real)"></p>

| Prueba | Fylix 0.1.0 | Explorador de Windows |
| --- | --- | --- |
| Abrir carpeta con 100.000 archivos (arranque en frío) | **0,23 s** hasta listado completo (primer fotograma 142 ms; listado + orden headless 80 ms, 31 MB RAM pico) | — |
| Buscar 1 archivo entre 100.000 archivos y subcarpetas | **< 1,2 s** (resultados al escribir) | 8,5 s |
| Enviar 20.000 archivos (~320 MB) a la Papelera | **0,19 s** (restaurable desde la Papelera) | 2,8 s |

<details>
<summary>Cómo se midió</summary>

Medido en un PC con Windows 11 Pro (compilación 26300), AMD Ryzen 7 9800X3D, 128 GB de RAM y SSD
NVMe, con Windows Defender activo y cachés del sistema de archivos calientes.

- **Carpeta de 100.000 archivos**: Generada con `cargo run --release -p genfiles -- 100000` (100.001
  entradas). Arranque en frío como mediana de tres ejecuciones de `fylix <carpeta> --bench startup`
  (`first_frame_ms`: 141,9 ms, `first_listing_ms`: 225,2 ms, p95 de fotogramas al cargar: 17,0 ms).
  Medición sin interfaz con `fylix <carpeta> --bench list` (`list_total_ms`: 79,7 ms, memoria pico:
  30,7 MB).
- **Búsqueda de 100.000 archivos**: Ambos programas buscaron un PDF dentro de una subcarpeta en el
  mismo árbol de 100.000 archivos fuera del índice de Windows Search.
- **Papelera de reciclaje**: Dos carpetas idénticas de 20.000 archivos (20 subcarpetas × 1.000
  archivos, ~320 MB cada una) en el mismo NVMe: Fylix (`0,187 s`) frente al Explorador de Windows
  (`2,795 s`), ambas restaurables con normalidad.

Puedes medir tu propio equipo en cualquier momento:

```bash
fylix --bench list     # listar y ordenar 100.000 elementos sin interfaz
fylix --bench index    # medir el índice de búsqueda de todo el equipo
```

</details>

## Instalación

Descarga la última versión desde [Releases](https://github.com/seanmars/fylix/releases):

- **Ejecutable independiente** (`fylix-<version>.exe`): Sin dependencias externas, funciona desde
  cualquier carpeta. Guarda ajustes en `%APPDATA%\Fylix` y caché/logs en `%LOCALAPPDATA%\Fylix`.
  Para un **modo 100 % portable**, crea un archivo vacío llamado `portable` (o una carpeta `data`)
  junto a `fylix.exe`.
- **Instalador** (`fylix-<version>-setup.exe`): Instala por usuario sin permisos de administrador o
  para todos en Archivos de programa, con menú Inicio y entrada en Configuración › Aplicaciones.

Para equipos ARM64 utiliza los archivos `-arm64` (`fylix-<version>-arm64.exe` o
`fylix-<version>-arm64-setup.exe`). Las compilaciones aún no cuentan con firma Authenticode; consulta
[Verificar descargas](#verificar-descargas).

<details>
<summary><b>Servicio de búsqueda opcional en segundo plano</b></summary>

Activar **Configuración › Búsqueda › Actualizaciones en vivo** instala un servicio ligero de Windows
(`FylixIndex`, requiere aprobación de administrador una sola vez). Solo lee la MFT y el diario USN
de NTFS — nunca el contenido de archivos — y puede desinstalarse desde el mismo ajuste.

</details>

## Sintaxis de búsqueda

Pulsa `Ctrl+F` y usa `Tab` para elegir alcance (**esta carpeta**, **subcarpetas** o **este equipo**)
y filtros. En la carpeta actual el filtrado es difuso (`rprt` encuentra `report`); anteponiendo `'`
(`'report`) solo devuelve coincidencias exactas.

| Filtro | Ejemplo | Significado |
| --- | --- | --- |
| `type:` | `type:image;video`, `type:folder` | Categoría: `folder`, `document`, `image`, `audio`, `video`, `archive`, `code`, `app` |
| `ext:` o `*.` | `ext:pdf;docx`, `*.png` | Extensión de archivo |
| `size:` | `size:>10mb`, `size:1mb..10mb`, `size:large` | Tamaño (`empty`, `tiny`, `small`, `medium`, `large`, `huge`, `gigantic`) |
| `dm:` | `dm:today`, `dm:7d`, `dm:2026-12`, `dm:>2026-01-01` | Fecha de modificación: palabra clave, intervalo relativo o rango |
| `file:` / `folder:` | `folder: photos` | Solo archivos o solo carpetas |
| `carpeta\nombre` | `docs\report` | Elemento dentro de una carpeta que coincida con `docs` |
| `content:` | `content:"fecha límite"` | Texto dentro de archivos, incluidos PDF y Office (carpeta y subcarpetas) |

## Teclado

<details>
<summary>Atajos</summary>

| Teclas | Acción |
| --- | --- |
| `Ctrl+T` | Ir a una carpeta (recientes, pestañas abiertas y rutas) |
| `Ctrl+Mayús+P` | Paleta de comandos (personaliza atajos en Configuración) |
| `Ctrl+N` | Nueva ventana en la carpeta actual |
| `Ctrl+W` · `Ctrl+Mayús+T` | Cerrar pestaña (o panel activo) · reabrir pestaña cerrada |
| `Ctrl+Tab` · `Ctrl+Mayús+Tab` · `Ctrl+1…9` | Cambiar de pestaña |
| `Ctrl+Mayús+S` · `Ctrl+Mayús+D` | Doble panel: navegación sincronizada · comparar carpetas |
| `Alt+C` · `Alt+M` | Vista dividida: copiar · mover selección al otro panel |
| `Ctrl+F` · `Ctrl+Mayús+F` · `Ctrl+K` | Buscar en esta carpeta · subcarpetas · todo el equipo |
| `Ctrl+L` · `Alt+D` | Editar la ruta |
| `F6` · `Mayús+F6` | Alternar regiones principales |
| `Tab` · `Mayús+Tab` | Recorrer elementos enfocables |
| `Alt+←` · `Alt+→` · `Alt+↑` | Atrás · adelante · subir nivel |
| `F5` · `Ctrl+R` | Actualizar |
| `Espacio` | Vista rápida |
| `Alt+Enter` | Propiedades |
| `F2` | Renombrar (varios seleccionados: renombrado por lotes) |
| `Mayús+F10` | Menú contextual |
| `Ctrl+Mayús+N` | Nueva carpeta |
| `Ctrl+C` · `Ctrl+X` · `Ctrl+V` | Copiar · cortar · pegar |
| `Ctrl+Mayús+C` | Copiar ruta completa |
| `Ctrl+Z` · `Ctrl+Y` / `Ctrl+Mayús+Z` | Deshacer · rehacer última operación |
| `Ctrl+Mayús+A` | Añadir al Estante |
| `Supr` · `Mayús+Supr` | Papelera · eliminar permanentemente |
| `Ctrl+H` | Mostrar/ocultar elementos ocultos |
| `Ctrl+B` | Colapsar/expandir barra lateral |
| `Ctrl+Mayús+1…4` · `Ctrl+Mayús+6` | Iconos (muy grandes a pequeños) · detalles |
| `Ctrl+,` | Configuración |

</details>

## Accesibilidad

Fylix funciona con lectores de pantalla de Windows mediante UI Automation (Narrador, NVDA y JAWS) y
ha sido verificado con NVDA. Consulta la [guía de teclado](docs/keyboard.md) completa e informa
cualquier problema en [Issues](https://github.com/seanmars/fylix/issues) indicando tu lector de
pantalla y versión.

## Preguntas frecuentes

<details>
<summary><b>¿AGPL-3.0 restringe usar Fylix en casa o en el trabajo?</b></summary>

No. AGPL-3.0 solo añade obligaciones si distribuyes una versión modificada o la ofreces como servicio
en red. El uso personal o profesional no tiene restricciones.

</details>

<details>
<summary><b>¿Qué cambia Fylix en mi sistema?</b></summary>

Nada sin tu consentimiento. Los datos viven en `%APPDATA%\Fylix` y `%LOCALAPPDATA%\Fylix` (o en
`data` en modo portable). El servicio opcional registra `FylixIndex`; la opción «Abrir carpetas en
Fylix» escribe solo en `HKEY_CURRENT_USER\Software\Classes` (con respaldo para restaurar mediante
`fylix --restore-explorer`) y solicita UAC una vez para registrar una clase COM no elevada para
programas ejecutados como administrador.

</details>

<details>
<summary><b>¿Cómo desinstalo Fylix por completo?</b></summary>

Desde **Configuración › Acerca de › Eliminar Fylix de este equipo** (o Configuración › Aplicaciones
si usaste el instalador), o en terminal con `fylix --uninstall` (`--keep-settings`, `--quiet`,
`--dry-run`). Si borras el ejecutable manualmente, desactiva antes «Abrir carpetas en Fylix» o
ejecuta `fylix --restore-explorer`.

</details>

<details>
<summary><b>¿Por qué advierte SmartScreen o mi antivirus?</b></summary>

Los ejecutables aún no tienen firma Authenticode. Cada lanzamiento incluye sumas SHA-256, firmas
minisign, atestación de compilación de GitHub (`gh attestation verify fylix-<version>.exe -R seanmars/fylix`)
y análisis en VirusTotal, además de poder compilar desde el código fuente.

</details>

<details>
<summary><b>¿Habrá versión para Linux o macOS?</b></summary>

No por ahora. Aunque `crates/core` y `crates/formats` son mayormente independientes de la plataforma,
la velocidad de Fylix depende de APIs propias de Windows (MFT/USN de NTFS, aislamiento de menús del
shell, Papelera rápida).

</details>

## Límites de diseño

Para preservar velocidad, estabilidad y mantenibilidad, quedan fuera del alcance:

- **Complementos dentro del proceso**: El código de terceros dentro del gestor provoca cierres y
  bloqueos. **Usa en su lugar:** la [API de integración](docs/integration.md) JSON externa.
- **Inyección de código en otras apps** (reemplazo de diálogos Abrir/Guardar).
- **Autoelevación a administrador**: Fylix corre siempre con permisos estándar; Windows UAC maneja
  acciones puntuales que requieran elevación.
- **Parches para una sola app**, **acceso a red no solicitado**, **navegador web integrado** y
  **funciones que ralenticen el programa**.
- **Pull requests (por ahora)**: No se aceptan PR externos de momento (ver
  [CONTRIBUTING.md](CONTRIBUTING.md)); reportes e ideas son bienvenidos en
  [Issues](https://github.com/seanmars/fylix/issues).

## Informar un problema

Usa **Configuración › Acerca de › Informar un problema › Abrir un issue en GitHub** (limpia datos
personales automáticamente) o revisa `%LOCALAPPDATA%\Fylix\fylix.log`.

## Compilar desde el código fuente

Requisitos: Windows 10 o 11, herramientas de compilación Visual Studio MSVC y `rustup`.

```bash
cargo fylix                                     # compilar y ejecutar
cargo fylix -- "C:\Windows"                     # abrir una carpeta
cargo nextest run --workspace --test-threads 1  # pruebas en serie
cargo lint                                      # clippy estricto como en CI
```

| Ruta | Descripción |
| --- | --- |
| `crates/core` | Modelo independiente de la plataforma: listado, ordenación, filtros, búsqueda e índice |
| `crates/formats` | Analizadores de vista previa y contenido: Office, Markdown, texto PDF, EXIF, codificaciones, resaltado |
| `crates/remote` | Backends remotos (SFTP y WebDAV) |
| `crates/platform` | Capa de sistema operativo sin UI: operaciones, menús aislados, unidades, Papelera |
| `crates/ui` | Sistema de diseño y componentes GPUI |
| `crates/app` | Aplicación de escritorio GPUI e integración con Windows |
| `crates/indexd` | Servicio opcional en segundo plano (NTFS MFT y USN) |
| `crates/notes` | Notas de lanzamiento y changelogs localizados |
| `tools/xtask` | Automatización de lanzamientos, licencias y empaquetado |

## Verificar descargas

- **Atestación de GitHub**: `gh attestation verify fylix-<version>.exe -R seanmars/fylix`
- **Firma Minisign**: Cada archivo incluye su `.minisig`; el actualizador solo instala binarios
  firmados con la clave de Fylix.

## Privacidad

Fylix no recopila telemetría ni datos sobre tus archivos. Solo accede a la red para buscar
actualizaciones en GitHub Releases (desactivable), descargar una actualización que apruebes y
conectar a ubicaciones SMB, SFTP o WebDAV que tú abras. Puedes definir un espejo HTTPS o proxy HTTP
en **Configuración › Acerca de › Actualizaciones › Ruta de descarga** manteniendo la verificación
criptográfica minisign.

## Agradecimientos

Fylix está construido sobre [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) de
Zed y los crates listados en [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). La sintaxis de
búsqueda se inspira en [Everything](https://www.voidtools.com/), el estilo visual en
[Files](https://files.community/) y las pestañas verticales en Arc.

Fylix comenzó originalmente como una bifurcación de [Arke](https://github.com/Koimsurai/Arke) por
Koimsurai y sus colaboradores. Agradecemos la base sobre la que se construye.

## Licencia

Bajo licencia [AGPL-3.0](LICENSE). Fylix es una versión modificada de
[Arke](https://github.com/Koimsurai/Arke), bifurcada desde el commit `fff996f` (2026-12-05) y
renombrada a Fylix el 2026-12-06; se conservan los avisos de copyright originales. Los avisos de
terceros están en [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) y los textos completos de
licencias en [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
