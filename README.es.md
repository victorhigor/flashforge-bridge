# Flashforge Bridge — Conversor 3MF para Impresoras Flashforge

[Read in English](README.md)

Aplicación de escritorio desarrollada con **Rust + Tauri v2 + React + TypeScript + Three.js** para **macOS, Windows y Linux**, pensada para convertir archivos de proyecto `.3mf` descargados de MakerWorld, Bambu Studio, Printables u OrcaSlicer hacia **Flashforge Creator 5, Creator 5 Pro, AD5X, Adventurer 5M y Adventurer 5M Pro**, conservando los ajustes del autor y funcionando 100% de forma local.

## Demo

![Demostración del flujo de conversión en Flashforge Bridge (velocidad 2x)](docs/images/demo.webp)

## Capturas de pantalla

### Pantalla de inicio y selección de impresora

![Pantalla de inicio de Flashforge Bridge con selector de impresora y zona para arrastrar archivos 3MF](docs/images/home-screen.webp)

### Visor 3D interactivo y mapeo multicolor

![Visor 3D interactivo mostrando un modelo de 7 colores con cotas en milímetros y gestión de cambio de filamento](docs/images/preview-3d-multicolor.webp)

## Características principales

- **Perfiles oficiales embebidos**: incluye los perfiles de máquina, proceso y filamentos de **Creator 5**, **Creator 5 Pro**, **AD5X**, **Adventurer 5M** y **Adventurer 5M Pro** (boquillas `0.25`, `0.4`, `0.6` y `0.8 mm`) extraídos de Orca-Flashforge.
- **Conservación de ajustes del diseñador, velocidades y overrides**: mantiene altura de capa, perímetros, relleno, soportes (incluyendo *tree supports*), brim, planchado, costuras, placas y temperaturas personalizadas mediante `different_settings_to_system`. Detecta velocidades/aceleraciones personalizadas con un selector entre **Diseñador (`.3mf`)** y **Perfil de impresora**, y permite editar ajustes por archivo directamente desde el panel.
- **Gestión multicolor completa, reducción a 4 colores (OKLab) y editor de filamentos en vivo**:
  - Cuando el proyecto tiene menos de 4 filamentos, completa los 4 slots físicos de la Creator 5.
  - Cuando el proyecto tiene 5 o más colores/filamentos, **conserva todos sin truncarlos** junto con sus matrices de purga, permitiendo que la impresora gestione el cambio de filamento.
  - Reducción perceptual opcional a **4 colores (OKLab)** que agrupa colores similares en 4 cabezales (`T0`–`T3`) con reasignación manual.
  - **Editor en vivo de color y material** por filamento que actualiza la vista previa 3D al instante y aplica los cambios en la conversión.
- **Limpieza inteligente (*Smart cleanup*)**: poda automáticamente los filamentos sin usar, desactiva la torre de purga en impresiones monocromo, activa soportes cuando detecta reforzadores pintados y ajusta temperaturas fuera de rango mostrando advertencias explícitas.
- **Reporte de conversión**: modal interactivo con la hoja de carga física `T0`–`T3` y el desglose de ajustes **conservados**, **mapeados**, **ajustados** y **descartados**.
- **Detección local de presets de slicer**: detecta automáticamente presets de impresora instalados en **OrcaSlicer** y **Orca-Flashforge**, sanitizando claves privadas de red, API y credenciales.
- **Mapeo inteligente de materiales**: convierte perfiles de Bambu/MakerWorld (`PLA`, `PLA Matte`, `PLA Silk`, `PETG`, `ABS`, `ASA`, `TPU`, `PA-CF`, entre otros) al perfil equivalente `Generic @FF C5` o `Flashforge @FF C5`.
- **Selección de placas, espaciado, re-centrado y exportación dividida**: ajusta el espaciado entre placas al formato de Orca-Flashforge / OrcaSlicer (`307.2 mm` en camas de `256 mm`), permite re-centrar modelos provenientes de camas más pequeñas (por ejemplo, Bambu Lab A1 mini de `180 x 180 mm`) y exportar las placas seleccionadas en un único `.3mf` o divididas en archivos independientes.
- **Visor 3D interactivo con optimización consciente de normales**: renderiza cada placa sobre una cama PEI virtual con cotas en milímetros, cálculo de margen libre por lado, selector de miniaturas y controles de cámara. En modelos de alta densidad (`>600k` triángulos) aplica **clustering espacial consciente de normales** que preserva paredes delgadas de doble cara (como alas o aletas) sin artefactos, e incluye un botón interactivo para alternar entre **Vista previa optimizada** y **Calidad completa** (volviendo automáticamente a modo optimizado al cambiar de archivo o placa).
- **Flujo individual y por lotes**: arrastrar y soltar uno o varios `.3mf`, generación de salida `Nombre_CREATOR5.3mf` y acciones directas para mostrar en la carpeta del sistema o abrir en el slicer instalado (macOS, Windows y Linux).
- **Interfaz multi-idioma**: traducciones integradas en **inglés**, **español** y **japonés** con detección automática del idioma del sistema (con respaldo en inglés), selector de idioma en la barra superior e importación en tiempo real de archivos `.json`.
- **Actualizador integrado**: comprueba e instala nuevas versiones directamente desde la aplicación, incluyendo soporte nativo en **Linux (`.deb` / `.rpm`)** con un único aviso de `pkexec` y compatibilidad con paquetes sin firmar en Fedora RPM 6.

## Instalación

Descarga el instalador más reciente para tu sistema operativo desde [GitHub Releases](https://github.com/zamora322/flashforge-bridge/releases/latest).

### macOS (Aviso de Gatekeeper)

Al ser una aplicación gratuita y de código abierto (sin firma de pago de Apple Developer), macOS mostrará el aviso **"Apple could not verify Flashforge Bridge.app"** la primera vez que la abras. Solo necesitas autorizarla una vez con cualquiera de estas dos opciones:

1. **Ajustes del Sistema**: haz clic en **Done** (no en *Move to Trash*), abre **Ajustes del Sistema > Privacidad y seguridad**, baja hasta **Seguridad** y haz clic en **Abrir de todos modos** (*Open Anyway*).
2. **Terminal (después de mover la app a Aplicaciones)**:
   ```bash
   xattr -cr "/Applications/Flashforge Bridge.app"
   ```

### Windows (Aviso de SmartScreen)

Si Windows Defender SmartScreen muestra **"Windows protegió tu PC"**, haz clic en **Más información** y luego en **Ejecutar de todas formas**.

### Linux

Ejecuta el archivo AppImage directamente o instala el paquete `.deb` / `.rpm`:

```bash
chmod +x Flashforge*.AppImage
# Debian / Ubuntu
sudo dpkg -i Flashforge*.deb
# Fedora / openSUSE / RHEL
sudo dnf install ./Flashforge*.rpm
```

Una vez instalada, Flashforge Bridge puede buscar e instalar actualizaciones directamente desde la propia aplicación (incluyendo paquetes `.deb` y `.rpm` en Linux mediante un único aviso de autorización con `pkexec`).

## Cómo agregar un nuevo idioma (Traducciones)

Flashforge Bridge admite agregar idiomas de dos formas:

### Opción 1: Contribuir mediante Pull Request en GitHub

1. Copia [`src/i18n/locales/en.json`](src/i18n/locales/en.json) a `src/i18n/locales/<codigo>.json` (por ejemplo, `fr.json`, `de.json`, `pt.json`).
2. Actualiza el bloque `_meta` al inicio del archivo:
   ```json
   "_meta": {
     "code": "fr",
     "name": "French",
     "nativeName": "Français"
   }
   ```
3. Traduce todos los textos conservando las claves y los marcadores `{{placeholder}}`.
4. Abre un Pull Request. Vite descubre automáticamente cualquier archivo `*.json` dentro de `src/i18n/locales/` sin modificar código TypeScript.

### Opción 2: Cargar un archivo de idioma desde la aplicación (sin recompilar)

1. Descarga o crea un archivo `.json` basado en [`src/i18n/locales/en.json`](src/i18n/locales/en.json).
2. Abre el selector de idioma en la barra superior y elige **`+ Agregar idioma (.json)...`** (o **`+ Add language (.json)...`**).
3. Selecciona tu archivo `.json`. La aplicación lo valida, lo guarda localmente y lo activa al instante. Si falta alguna clave, usa inglés como respaldo automático.

## Arquitectura

### Backend Rust (`src-tauri/src/`) — Principios SOLID

- `domain/`: entidades (`models.rs`), errores tipados (`errors.rs`) e interfaces/puertos (`ports.rs`).
- `infrastructure/`: repositorio de perfiles embebidos (`embedded_profiles.rs`), lectura/escritura ZIP (`zip_archive.rs`), parser XML y extractor de mallas (`xml_parser.rs`), simplificador de mallas consciente de normales (`mesh_simplifier.rs`), decodificador de pintura multicolor (`paint_decoder.rs`), caché de metadatos (`metadata_cache.rs`), detector local de presets de slicers (`slicer_presets.rs`), actualizador `.deb`/`.rpm` de Linux (`linux_updater.rs`) e integración nativa multiplataforma (`system_opener.rs`).
- `application/`: transformador de configuración (`settings_converter.rs`), reescritor XML (`xml_rewriter.rs`), cuantizador perceptual de color OKLab (`color_quantizer.rs`), servicio de inspección (`inspect_service.rs`) y servicio de conversión (`convert_service.rs`).
- `presentation/`: comandos Tauri e inyección de dependencias (`commands.rs`).

### Frontend React (`src/`) — Atomic Design

- `src/components/atoms/`: `AppLogo`, `Button`, `Badge`, `ColorSwatch`, `SelectControl`, `ToggleSwitch`, `Spinner`.
- `src/components/molecules/`: `BusyOverlay`, `CameraControlBar`, `DesignerSummaryGrid`, `DropZone`, `FilamentChip`, `FilamentColorPicker`, `FileQueueItem`, `LanguageSelector`, `PlateThumbnailButton`, `PreviewQualityBadge`, `SettingRow`, `UpdateBanner`, `WarningBanner`.
- `src/components/organisms/`: `AboutModal`, `ConversionReportModal`, `FileQueuePanel`, `HeaderBar`, `InspectorPanel`, `PlateSelectorStrip`, `PlateViewport3D`.
- `src/components/templates/`: `ConverterWorkspaceTemplate`.
- `src/pages/`: `HomePage`.
- `src/i18n/`: `I18nContext.tsx`, `loader.ts`, `types.ts` y `locales/*.json`.

## Requisitos previos

- **Node.js 22+**
- **Rust y Cargo** (`1.77+`)
- **Requisitos por sistema operativo**:
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`).
  - **Windows**: Microsoft C++ Build Tools (Visual Studio Build Tools) y WebView2 Runtime (incluido en Windows 10/11).
  - **Linux (Ubuntu/Debian)**: `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libssl-dev`, `libxdo-dev`.

## Compilación multiplataforma en GitHub Releases

El repositorio incluye workflows de GitHub Actions en `.github/workflows/`:

- `ci.yml`: verifica la compilación del frontend, paridad de archivos de idioma y `cargo test` en Ubuntu, macOS y Windows.
- `release.yml`: compila los instaladores nativos (un único `.dmg` universal para macOS Apple Silicon e Intel, `.exe`/`.msi` para Windows x64 y `.AppImage`/`.deb`/`.rpm` para Linux x64) en un borrador de GitHub Release al publicar un tag de versión:

```bash
git tag v0.1.0
git push origin v0.1.0
```

## Comandos útiles

### Instalar dependencias frontend

```bash
npm install
```

### Ejecutar en modo desarrollo (Tauri)

```bash
npm run tauri dev
```

### Ejecutar pruebas automatizadas del motor Rust

```bash
cd src-tauri
cargo test
```

### Compilar frontend y aplicación de escritorio

```bash
npm run build
npm run tauri build
```

### Regenerar perfiles embebidos desde Orca-Flashforge (opcional)

```bash
python3 scripts/extract_profiles.py
```

## Licencia

Este proyecto está licenciado bajo la Licencia Apache 2.0. Consulta el archivo [LICENSE](LICENSE) para más detalles.
