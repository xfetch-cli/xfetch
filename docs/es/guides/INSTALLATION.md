<h1>Guía de instalación</h1>

<p>
  Esta guía cubre el proceso completo de instalación de <strong>xfetch</strong> en Linux, macOS y Windows.
</p>

<hr>

<h2>Requisitos previos</h2>

<p>
  El instalador sigue un diseño <strong>sin sudo de forma predeterminada</strong>: todo se instala en
  su espacio de usuario (<code>~/.local/bin</code>, <code>~/.config/xfetch</code>), y <code>sudo</code>
  solo se usa para instalar dependencias del sistema que falten, siempre después de pedirle
  confirmación primero. Nada más requiere privilegios.
</p>

<ul>
  <li><strong>bash</strong> — presente en prácticamente todos los sistemas Linux/macOS (necesario para ejecutar el propio script)</li>
  <li><strong>curl</strong> — lo usan el comando remoto de una línea y rustup</li>
  <li><strong>git</strong> — para clonar el repositorio (no se necesita para el comando remoto de una línea)</li>
  <li><strong>Rust/Cargo 1.98+</strong> — la cadena de herramientas de compilación (toolchain). Si falta, está incompleta o es anterior a 1.98, el instalador puede configurarla mediante <a href="https://rustup.rs/">rustup</a>, completamente en el espacio de usuario (sin sudo)</li>
  <li><strong>Compilador de C</strong> — se necesita una cadena de herramientas de C para enlazar los binarios de Rust: <code>build-essential</code> (Debian/Ubuntu), <code>base-devel</code> (Arch/X Linux), el patrón <code>devel_basis</code> (openSUSE), Xcode Command Line Tools (macOS), etc.</li>
</ul>

<p>
  Si falta alguno de estos elementos, el instalador le pregunta en la terminal y los instala
  automáticamente (usando el gestor de paquetes de su distribución, con sudo solo para ese paso). En
  entornos no interactivos (CI, contenedores) nunca usa sudo sin autorización:
  pase <code>--install-deps</code>, pase <code>--yes</code> (que autoriza todas las preguntas) o ejecute
  usted mismo el comando que se imprime.
</p>

<hr>

<h2>Instalación rápida (recomendada)</h2>

<p>
  La forma más rápida de instalar xfetch. <strong>No se requiere sudo</strong> — si su sistema ya
  tiene una cadena de herramientas de C, esto instala xfetch por completo en su espacio de usuario.
  Si falta algo (Rust, compilador de C, git, curl), el instalador le pregunta y lo gestiona
  automáticamente.
</p>

<h3>Linux / macOS</h3>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash</code></pre>

<p>
  ¿Prefiere prescindir de la cadena de herramientas? El instalador precompilado descarga el binario verificado de
  la última versión (sin Rust, sin compilación):
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install-prebuilt.sh | bash</code></pre>

<p>
  Si <code>cargo</code> falta, está incompleto o es anterior a 1.98, el script le ofrecerá instalar Rust mediante rustup automáticamente.
</p>

<p>
  Si faltan dependencias del sistema, le pedirá confirmación y luego le solicitará su
  contraseña de sudo para instalarlas (solo ese paso usa sudo):
</p>

<p>
  En entornos no interactivos (CI, contenedores), pase <code>--install-deps</code> para autorizar de antemano
  la instalación de dependencias:
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --install-deps</code></pre>

<h3>WSL</h3>

<p>
  El instalador trata WSL como un sistema Linux normal — no se necesitan pasos especiales.
  Si su distribución de WSL se ejecuta como root de forma predeterminada, pase <code>--yes</code> para omitir la
  solicitud de confirmación de root.
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --yes</code></pre>

<h3>Windows (PowerShell)</h3>

<p>
  Precompilado (no se necesita Rust):
</p>

<pre><code class="language-powershell">irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install-prebuilt.ps1 | iex</code></pre>

<p>
  Desde el código fuente (instala Rust mediante rustup si falta y luego compila):
</p>

<pre><code class="language-powershell">irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.ps1 | iex</code></pre>

<h3>Android (Termux / proot-distro)</h3>

<p>
  El instalador estándar detecta Android automáticamente. En Termux instala
  <code>rust</code>, <code>git</code>, <code>curl</code>,
  <code>build-essential</code> y <code>ca-certificates</code> con
  <code>pkg</code>. Dentro de proot-distro detecta la distribución invitada (guest),
  instala sus dependencias de compilación y <code>cargo</code>/<code>rustc</code>,
  y recurre a rustup cuando el paquete de la distribución es anterior a Rust
  1.98. proot-distro se detecta antes que Termux porque expone el <code>pkg</code>
  de Termux; en su lugar se usa el gestor de paquetes de la invitada. Las compilaciones
  para Android deshabilitan wasm de forma predeterminada porque wasmtime puede ser inestable en algunos
  dispositivos arm64.
</p>

<p>
  Dentro de proot-distro, el <code>/etc/os-release</code> de la invitada selecciona el
  gestor de paquetes: <code>apt</code> (familia Debian/Ubuntu),
  <code>pacman</code> (familia Arch), <code>dnf</code> (familia Fedora/RHEL),
  <code>zypper</code> (openSUSE/SLES), <code>apk</code> (Alpine),
  <code>xbps-install</code> (Void), <code>emerge</code> (Gentoo),
  <code>eopkg</code> (Solus), <code>urpmi</code> (Mageia),
  <code>slapt-get</code> (Slackware) o <code>xpm</code> (X Linux). El
  <code>pkg</code> de Termux solo se usa fuera de proot-distro.
</p>

<pre><code class="language-bash"># Termux
pkg install -y curl git
curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --yes

# proot-distro: ejecutar dentro de la invitada con su propio gestor de paquetes
# (ejemplo de Debian/Ubuntu)
apt-get update
apt-get install -y curl git
curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --yes</code></pre>

<p>
  En una invitada proot que no sea Debian, instale <code>curl</code> y <code>git</code>
  primero con el gestor de esa invitada: <code>pacman</code>, <code>dnf</code>,
  <code>zypper</code>, <code>apk</code>, <code>xbps-install</code>,
  <code>emerge</code>, <code>eopkg</code>, <code>urpmi</code> o
  <code>xpm</code>. No use el gestor de otra distribución dentro de la invitada.
</p>

<p>
  El binario se instala en <code>$PREFIX/bin</code> en Termux y en
  <code>~/.local/bin</code> dentro de proot-distro. Pase
  <code>--prefix /usr/local</code> para una instalación de proot-distro para todo el sistema.
  Para habilitar el soporte de wasm, establezca <code>XFETCH_ANDROID_WASM=1</code> antes de ejecutar
  el instalador. Desinstale con <code>rm -f "$PREFIX/bin/xfetch"</code> en
  Termux, o elimine el binario del prefijo que haya elegido en otros casos y después elimine
  <code>~/.config/xfetch</code>.
</p>

<h3>Windows (winget)</h3>

<p>
  xfetch está disponible en el Administrador de paquetes de Windows:
</p>

<pre><code class="language-powershell">winget install xfetch</code></pre>

<p>
  Consulte <a href="#windows-winget">Windows (winget)</a> más abajo para ver los comandos de
  actualización y desinstalación.
</p>

<h3>Qué hace el script</h3>

<ol>
  <li>Comprobaciones previas: directorio personal con permisos de escritura, espacio en disco y conectividad de red</li>
  <li>Comprueba si hay un Rust/Cargo 1.98+ utilizable (ofrece instalarlo mediante rustup, sin sudo)</li>
  <li>Clona el repositorio</li>
  <li>Compila el binario con <code>cargo build --release --locked</code> (las compilaciones para Android deshabilitan wasm de forma predeterminada)</li>
  <li>Lo instala en <code>~/.local/bin/</code></li>
  <li>Configura los archivos de configuración predeterminados en <code>~/.config/xfetch/</code></li>
  <li>Añade <code>~/.local/bin</code> a su PATH (mediante <code>~/.bashrc</code>, <code>~/.zshrc</code>, <code>~/.zprofile</code> o <code>config.fish</code>)</li>
</ol>

<h3>Opciones del script de instalación</h3>

<p>
  El script de instalación admite varias opciones para personalizarlo:
</p>

<pre><code class="language-bash"># Instalar automáticamente las dependencias del sistema que falten (pide sudo)
bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --install-deps

# Instalar en un prefijo personalizado
bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --prefix /usr/local

# Omitir la modificación del PATH
bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --no-modify-path

# Instalar desde un clon local del repositorio
git clone https://github.com/xfetch-cli/xfetch.git
cd xfetch
bash install.sh --local

# Instalación no interactiva (responde sí automáticamente a las preguntas)
bash install.sh --local --yes</code></pre>

<p>
  Para ver todas las opciones disponibles:
</p>

<pre><code class="language-bash">bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --help</code></pre>

<hr>

<h2>Instalación local</h2>

<p>
  Si ya clonó el repositorio, ejecute el instalador directamente desde la raíz del proyecto:
</p>

<pre><code class="language-bash">cd xfetch
bash install.sh --local</code></pre>

<p>
  Esto omite el paso de clonación con git y compila desde su copia local.
</p>

<hr>

<h2>Compilación desde el código fuente (manual)</h2>

<p>
  Para tener control total sobre la compilación:
</p>

<pre><code class="language-bash"># Clonar
git clone https://github.com/xfetch-cli/xfetch.git
cd xfetch

# Compilar el binario de lanzamiento
cargo build --release

# El binario está en: target/release/xfetch
# Instálelo manualmente:
cp target/release/xfetch ~/.local/bin/

# Genere una configuración inicial (añade el logo ASCII de la distribución cuando hay conexión)
xfetch --gen-config</code></pre>

<p>
  Hay ajustes predefinidos adicionales disponibles en
  <a href="https://github.com/xfetch-cli/configs">xfetch-cli/configs</a>.
</p>

<hr>

<h2>Instalación mediante Cargo</h2>

<p>
  Instale la última versión directamente desde <a href="https://crates.io/crates/xfetch-cli">crates.io</a>
  (el comando instalado es <code>xfetch</code>):
</p>

<pre><code class="language-bash">cargo install xfetch-cli</code></pre>

<p>
  Esto instala en <code>~/.cargo/bin/</code> (asegúrese de que esté en su PATH).
</p>

<p>
  Como alternativa, instale desde un clon local del repositorio:
</p>

<pre><code class="language-bash">cargo install --path .</code></pre>

<hr>

<h2>macOS (Homebrew)</h2>

<p>
  La forma más sencilla de instalar xfetch en macOS es mediante
  <a href="https://brew.sh/">Homebrew</a>. No se necesita la cadena de herramientas de Rust ni
  compilación — se descarga un binario precompilado y se verifica con su suma de verificación
  SHA256. Funciona tanto en Macs con Apple Silicon (arm64) como con Intel (x86_64).
</p>

<pre><code class="language-bash">brew tap xfetch-cli/tap
brew install xfetch</code></pre>

<p>
  Para actualizar a una versión más reciente:
</p>

<pre><code class="language-bash">brew upgrade xfetch</code></pre>

<p>
  Para desinstalar:
</p>

<pre><code class="language-bash">brew uninstall xfetch</code></pre>

<p>
  <strong>Nota:</strong> como Homebrew instala el binario directamente (sin la
  cuarentena de macOS), no se requiere firma de código ni omitir Gatekeeper.
</p>

<hr>

<h2>X Linux (xpm)</h2>

<p>
  X Linux (<code>ID=x</code>, <code>ID_LIKE=arch</code>) se detecta como su propia
  distribución. El instalador usa <code>xpm</code>, no pacman, para instalar
  las dependencias de compilación que falten y, cuando es necesario, el paquete <code>rust</code>.
  Los nombres de los paquetes son los mismos que en Arch porque X consume los
  repositorios de Arch.
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --install-deps</code></pre>

<p>
  Para instalar las dependencias manualmente:
</p>

<pre><code class="language-bash">sudo xpm sync
sudo xpm install --no-confirm --needed base-devel pkgconf ca-certificates git curl</code></pre>

<p>
  Si Rust/Cargo falta, está incompleto o es anterior a 1.98, el instalador intenta
  <code>sudo xpm install --no-confirm --needed rust</code> antes de recurrir
  a rustup. El instalador nunca recurre a pacman.
</p>

<hr>

<h2>Arch Linux (AUR)</h2>

<p>
  xfetch está empaquetado en el <a href="https://aur.archlinux.org/packages?O=0&amp;K=xfetch">Arch User Repository</a>
  como <code>xfetch-core-bin</code> (binario precompilado) y <code>xfetch-git</code>
  (compila desde el código fuente). Con un asistente de AUR como <code>yay</code>:
</p>

<pre><code class="language-bash">yay -S xfetch-core-bin   # binario precompilado
yay -S xfetch-git        # compilar desde el código fuente</code></pre>

<p>
  Sin un asistente de AUR, clone el repositorio del paquete y compílelo manualmente:
</p>

<pre><code class="language-bash">git clone https://aur.archlinux.org/xfetch-core-bin.git
cd xfetch-core-bin
makepkg -si</code></pre>

<p>
  Se instala para todo el sistema en <code>/usr/bin/xfetch</code>.
</p>

<p>
  Para desinstalar el paquete:
</p>

<pre><code class="language-bash">sudo pacman -R xfetch-core-bin</code></pre>

<p>
  Los paquetes se mantienen en el AUR, no en el repositorio de xfetch, así que actualícelos
  con <code>pacman -Syu</code> (o su asistente de AUR); <code>xfetch update</code>
  nunca reemplaza una instalación gestionada por el gestor de paquetes.
</p>

<hr>

<h2 id="windows-winget">Windows (winget)</h2>

<p>
  xfetch está disponible en el <a href="https://learn.microsoft.com/windows/package-manager/winget/">Administrador de paquetes de Windows</a>.
  No se necesita la cadena de herramientas de Rust ni compilación:
</p>

<pre><code class="language-powershell">winget install xfetch</code></pre>

<p>
  Para actualizar a una versión más reciente:
</p>

<pre><code class="language-powershell">winget upgrade xfetch</code></pre>

<p>
  Para desinstalar:
</p>

<pre><code class="language-powershell">winget uninstall xfetch</code></pre>

<p>
  <strong>Nota:</strong> xfetch detecta las instalaciones gestionadas por winget y delega
  <code>xfetch update</code> en
  <code>winget upgrade --id Xfetch-cli.Xfetch --exact</code>. winget puede ir
  por detrás de la versión de GitHub mientras se revisa su manifiesto.
</p>

<hr>

<h2>Verificación de la instalación</h2>

<p>
  Después de instalar, verifique que xfetch funcione:
</p>

<pre><code class="language-bash">xfetch --version</code></pre>

<p>
  Debería ver la salida de la versión. Luego ejecútelo para probar la visualización:
</p>

<pre><code class="language-bash">xfetch</code></pre>

<h3>Solución de problemas con &quot;command not found&quot;</h3>

<p>
  Si obtiene un error &quot;command not found&quot; (comando no encontrado):
</p>

<ul>
  <li><strong>Reinicie su terminal</strong>, o</li>
  <li>Ejecute <code>source ~/.bashrc</code> (o <code>source ~/.zshrc</code>), o</li>
  <li>Añada manualmente <code>~/.local/bin</code> a su PATH:</li>
</ul>

<pre><code class="language-bash">export PATH="$HOME/.local/bin:$PATH"</code></pre>

<hr>

<h2>Verificación de firmas de las versiones</h2>

<p>
  Cada versión publica <code>SHA256SUMS</code>. A partir de <strong>v1.0.1</strong>
  en adelante, cada versión también publica
  <a href="https://docs.sigstore.dev/cosign/overview/">sigstore</a> (cosign) como material de firma,
  <code>SHA256SUMS.bundle</code>, producido por el flujo de trabajo de publicación
  mediante GitHub Actions OIDC — no hay ninguna clave de firma de larga duración en la que
  confiar —, además de una atestación de procedencia de la compilación de GitHub por archivo.
</p>

<p>
  Descargue las sumas de verificación, el paquete (bundle) y (opcionalmente) el archivo que desee, y luego
  verifique manualmente (requiere
  <a href="https://docs.sigstore.dev/cosign/system_config/installation/">cosign</a>
  y <code>gh</code>):
</p>

<pre><code class="language-bash">VERSION=1.0.7
ASSET="xfetch-${VERSION}-x86_64-unknown-linux-gnu.tar.gz"
BASE="https://github.com/xfetch-cli/xfetch/releases/download/v${VERSION}"

curl -fsSLO "${BASE}/SHA256SUMS"
curl -fsSLO "${BASE}/SHA256SUMS.bundle"
curl -fsSLO "${BASE}/${ASSET}"

# 1. Verifique la firma sobre SHA256SUMS
cosign verify-blob \
  --bundle SHA256SUMS.bundle \
  --certificate-identity "https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml@refs/tags/v${VERSION}" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  SHA256SUMS

# 2. Verifique el archivo con las sumas de verificación firmadas
sha256sum -c SHA256SUMS --ignore-missing
# macOS sin coreutils:
#   shasum -a 256 -c SHA256SUMS --ignore-missing
# si no hay ninguna disponible:
#   openssl dgst -sha256 "${ASSET}"   (comparar a mano)

# 3. Compruebe la atestación de procedencia de la compilación
gh attestation verify "${ASSET}" --repo xfetch-cli/xfetch</code></pre>

<p>
  La identidad de firma esperada es
  <code>https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml@refs/tags/v*</code>
  y el emisor OIDC es <code>https://token.actions.githubusercontent.com</code>.
</p>

<h3>Qué exige el instalador precompilado</h3>

<p>
  <code>install-prebuilt.sh</code> es fail-closed (cerrado ante fallos) de forma predeterminada:
</p>

<ul>
  <li><strong>La etiqueta de versión (tag) es la fuente autoritativa.</strong> La versión proviene del JSON de la versión <code>tag_name</code> (validada como una versión numérica estricta separada por puntos), nunca del nombre del artefacto. El artefacto debe llamarse exactamente <code>xfetch-&lt;tag-version&gt;-&lt;target&gt;.tar.gz</code> (o <code>.zip</code>), y <code>--version</code> debe coincidir con la etiqueta; de lo contrario, el instalador se detiene.</li>
  <li><strong>SHA256SUMS es obligatorio.</strong> Si no se puede descargar, está vacío, no incluye el archivo o el resumen (digest) no coincide, el instalador se detiene.</li>
  <li><strong>Las firmas son obligatorias desde la v1.0.1.</strong> Si falta <code>SHA256SUMS.bundle</code> para una versión de ese tipo, el instalador se detiene; una firma que no se puede verificar siempre detiene la instalación, incluso con <code>--allow-unsigned</code>.</li>
  <li><strong>Las versiones anteriores</strong> (anteriores a la v1.0.1) nunca se firmaron: la ausencia de su paquete genera una advertencia y una instalación solo con SHA-256.</li>
  <li><strong>Si cosign no está instalado</strong>, se muestra una advertencia y se continúa tras la comprobación SHA-256. Pase <code>--require-signature</code> para que la ausencia de cosign (o del paquete) sea un error fatal.</li>
  <li><strong>Herramientas de hash:</strong> <code>sha256sum</code>, luego <code>shasum -a 256</code> (macOS), luego <code>openssl dgst -sha256</code>. Si no existe ninguna, el instalador se detiene en lugar de omitir la verificación.</li>
</ul>

<p>
  Mecanismos de escape, ambos explícitos y visibles:
</p>

<ul>
  <li><code>--allow-unsigned</code> acepta una versión v1.0.1+ cuyo paquete de firmas falte (solo SHA-256). <em>No</em> acepta una firma inválida.</li>
  <li><code>--no-checksum</code> deshabilita <strong>tanto</strong> la comprobación SHA-256 como la de firmas. Es peligroso y solo es adecuado para un archivo que haya obtenido por un canal ya autenticado. No se puede combinar con <code>--require-signature</code>.</li>
</ul>

<p>
  <code>install.sh</code> compila desde el código fuente y nunca descarga binarios de versiones,
  por lo que la comprobación de firmas no se le aplica; lo mismo ocurre con <code>cargo install</code>,
  Homebrew y las instalaciones desde AUR, cuya integridad garantiza el registro o el gestor de
  paquetes que use. El instalador precompilado para Windows
  (<code>install-prebuilt.ps1</code>) aplica la misma política de SHA-256 y
  cosign desde la v1.0.1 en adelante: verifica <code>SHA256SUMS</code> y, cuando el paquete está
  presente y <code>cosign</code> está en <code>PATH</code>, verifica <code>SHA256SUMS.bundle</code>
  con la identidad OIDC sin clave y el emisor mostrados arriba.
</p>

<p>
  Opciones del instalador de Windows:
</p>

<ul>
  <li><code>-RequireSignature</code> hace que la ausencia de <code>SHA256SUMS.bundle</code> o de <code>cosign</code> sea un error fatal. No se puede combinar con <code>-NoChecksum</code>.</li>
  <li><code>-AllowUnsigned</code> acepta una versión v1.0.1+ cuyo paquete falte (solo SHA-256). <em>No</em> acepta una firma inválida.</li>
  <li><code>-NoChecksum</code> deshabilita <strong>tanto</strong> la comprobación SHA-256 como la de firmas e imprime una advertencia destacada.</li>
</ul>

<hr>

<h2>Actualización</h2>

<p>
  xfetch puede buscar nuevas versiones e instalarlas por sí mismo:
</p>

<pre><code class="language-bash">xfetch update --check   # solo informa; sale con código 1 cuando existe una versión más reciente
xfetch update           # instala la versión más reciente
xfetch update --yes     # omite la solicitud de confirmación</code></pre>

<p>
  El comando detecta cómo se instaló el binario antes de tocar nada:
</p>

<ul>
  <li>
    <strong>Instalaciones precompiladas</strong> (<code>install-prebuilt.sh</code> en
    Unix, <code>install-prebuilt.ps1</code> en Windows): se descarga el
    artefacto de la versión correspondiente y se verifica con el
    <code>SHA256SUMS</code> publicado; el propio archivo de sumas de verificación se verifica con
    cosign cuando está instalado (establezca <code>XFETCH_REQUIRE_SIGNATURE=1</code>
    para fallar cuando falten cosign o el paquete). Después se
    extrae el archivo y se mueve sobre el ejecutable actual.
    Unix usa un renombrado atómico; Windows usa un ayudante de autorreemplazo porque un
    <code>.exe</code> en ejecución no se puede eliminar. Un único <code>xfetch.bak</code>
    (o <code>xfetch.exe.bak</code>) conserva el binario anterior y se
    sobrescribe en la siguiente actualización.
  </li>
  <li>
    <strong>Instalaciones con cargo</strong> (<code>~/.cargo/bin</code>): se actualizan con
    <code>cargo install xfetch-cli --force --locked</code>.
  </li>
  <li>
    <strong>Compilaciones desde el código fuente</strong> (<code>install.ps1</code> o
    <code>cargo install --path</code>): se vuelven a compilar desde la copia del código fuente cuando
    todavía existe; de lo contrario, el comando imprime el comando para recompilar. Nunca
    se reemplazan por la versión de crates.io.
  </li>
  <li>
    <strong>Instalaciones con winget</strong> (Windows): se delegan en
    <code>winget upgrade --id Xfetch-cli.Xfetch --exact</code>. xfetch nunca
    sobrescribe por sí mismo un archivo gestionado por winget. winget puede ir por detrás de la
    versión de GitHub mientras se revisa su manifiesto; en ese caso, el comando informa
    del manifiesto pendiente en lugar de simular que la actualización tuvo éxito.
  </li>
  <li>
    <strong>Copias manuales y compilaciones locales</strong>: nunca se reemplazan
    automáticamente; el comando imprime el comando correcto o la URL de la versión.
  </li>
</ul>

<p>
  Los instaladores de PowerShell escriben
  <code>%LOCALAPPDATA%\xfetch\install.json</code> para registrar si el binario
  es una instalación precompilada o una compilación desde el código fuente. Esto es lo que distingue
  un binario instalado por el script de una copia manual en el mismo directorio. Las instalaciones
  existentes sin registro (receipt) se tratan de forma conservadora como desconocidas.
</p>

<p>
  <code>xfetch update --prebuilt --bin-dir &lt;dir&gt;</code> fuerza la
  actualización en el mismo lugar de <code>&lt;dir&gt;/xfetch</code> (o
  <code>&lt;dir&gt;\xfetch.exe</code> en Windows). Se niega a tocar
  binarios propiedad de cargo o winget. Este es también el mecanismo de escape para un
  binario descargado manualmente.
</p>

<p>
  <code>GH_TOKEN</code> o <code>GITHUB_TOKEN</code> aumentan el límite de peticiones de la API de GitHub,
  y <code>XFETCH_UPDATE_API</code> sobrescribe el endpoint de versiones
  (útil para espejos y pruebas).
</p>

<h2>Desinstalación</h2>

<p>
  Consulte la <a href="UNINSTALLATION.md">Guía de desinstalación</a> para ver instrucciones detalladas.
</p>

<p><strong>Desinstalación rápida desde la CLI:</strong></p>

<pre><code class="language-bash">xfetch self-uninstall
xfetch self-uninstall --purge --yes</code></pre>

<p><strong>Script de desinstalación rápida:</strong></p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.sh | bash</code></pre>

<p><strong>Desinstalación incluyendo los archivos de configuración y las entradas de PATH:</strong></p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.sh | bash -s -- --purge</code></pre>

<p><strong>Eliminación manual:</strong></p>

<pre><code class="language-bash">rm -f ~/.local/bin/xfetch
rm -rf ~/.config/xfetch</code></pre>

<hr>

<h2>Integración con el shell</h2>

<p>
  Genere el autocompletado para su shell e instale la página de manual:
</p>

<pre><code class="language-bash"># Bash
xfetch completions bash > ~/.local/share/bash-completion/completions/xfetch

# Zsh
xfetch completions zsh > ~/.zfunc/_xfetch

# Fish
xfetch completions fish > ~/.config/fish/completions/xfetch.fish

# Página de manual
xfetch man --output ~/.local/share/man/man1/xfetch.1</code></pre>

<p>
  Consulte <a href="CLI.md">CLI.md</a> para ver la referencia completa de comandos, la salida JSON
  y los códigos de salida.
</p>

<h2>Próximos pasos</h2>

<ul>
  <li><a href="CONFIGURATION.md">Guía de configuración</a> — personalice módulos, logos, colores y diseños</li>
  <li><a href="GEN_CONFIG.md">Guía de generación de configuración</a> — genere una configuración inicial con el logo de la distribución y su diseño</li>
  <li><a href="LAYOUTS.md">Guía de diseños</a> — explore los diseños de visualización integrados</li>
  <li><a href="PLUGINS.md">Guía de plugins</a> — amplíe xfetch con plugins externos</li>
</ul>
