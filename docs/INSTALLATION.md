<h1>Installation Guide</h1>

<p>
  This guide covers the complete installation process for <strong>xfetch</strong> on Linux, macOS, and Windows.
</p>

<hr>

<h2>Prerequisites</h2>

<p>
  The installer follows a <strong>no-sudo-by-default</strong> design: everything is installed in
  your user space (<code>~/.local/bin</code>, <code>~/.config/xfetch</code>), and <code>sudo</code>
  is only ever used to install missing system dependencies, always after asking for your
  confirmation first. Nothing else requires privileges.
</p>

<ul>
  <li><strong>bash</strong> — present on virtually every Linux/macOS system (required to run the script itself)</li>
  <li><strong>curl</strong> — used by the remote one-liner and by rustup</li>
  <li><strong>git</strong> — for cloning the repository (not needed for the remote one-liner)</li>
  <li><strong>Rust/Cargo 1.97+</strong> — the build toolchain. If missing, incomplete or older than 1.97, the installer can set it up via <a href="https://rustup.rs/">rustup</a>, fully in user space (no sudo)</li>
  <li><strong>C compiler</strong> — a C toolchain is required to link Rust binaries: <code>build-essential</code> (Debian/Ubuntu), <code>base-devel</code> (Arch/X Linux), <code>devel_basis</code> pattern (openSUSE), Xcode Command Line Tools (macOS), etc.</li>
</ul>

<p>
  If any of these are missing, the installer asks you in the terminal and installs them for you
  automatically (using your distro's package manager, with sudo only for that step). In
  non-interactive environments (CI, containers) it never uses sudo without authorization:
  pass <code>--install-deps</code>, pass <code>--yes</code> (which authorizes every prompt) or run
  the printed command yourself.
</p>

<hr>

<h2>Quick Install (Recommended)</h2>

<p>
  The fastest way to install xfetch. <strong>No sudo is required</strong> — if your system already
  has a C toolchain, this installs xfetch entirely in your user space. If something is missing
  (Rust, C compiler, git, curl), the installer asks and handles it automatically.
</p>

<h3>Linux / macOS</h3>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash</code></pre>

<p>
  Prefer no toolchain? The prebuilt installer downloads the verified binary from
  the latest release (no Rust, no compilation):
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install-prebuilt.sh | bash</code></pre>

<p>
  If <code>cargo</code> is missing, incomplete or older than 1.97, the script will offer to install Rust via rustup automatically.
</p>

<p>
  If system dependencies are missing, it will ask for your confirmation and then prompt for your
  sudo password to install them (only that step uses sudo):
</p>

<p>
  In non-interactive environments (CI, containers), pass <code>--install-deps</code> to pre-authorize
  the dependency installation:
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --install-deps</code></pre>

<h3>WSL</h3>

<p>
  WSL is treated as a normal Linux system by the installer — no special steps are needed.
  If your WSL distribution runs as root by default, pass <code>--yes</code> to skip the
  root confirmation prompt.
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --yes</code></pre>

<h3>Windows (PowerShell)</h3>

<p>
  Prebuilt (no Rust needed):
</p>

<pre><code class="language-powershell">irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install-prebuilt.ps1 | iex</code></pre>

<p>
  From source (installs Rust via rustup when missing, then builds):
</p>

<pre><code class="language-powershell">irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.ps1 | iex</code></pre>

<h3>Android (Termux / proot-distro)</h3>

<p>
  The standard installer detects Android automatically. On Termux it installs
  <code>rust</code>, <code>git</code>, <code>curl</code>,
  <code>build-essential</code> and <code>ca-certificates</code> with
  <code>pkg</code>. Inside proot-distro it detects the guest distribution,
  installs its build dependencies and <code>cargo</code>/<code>rustc</code>,
  and falls back to rustup when the distribution package is older than Rust
  1.97. proot-distro is detected before Termux because it exposes Termux's
  <code>pkg</code>; the guest's package manager is used instead. Android builds
  disable wasm by default because wasmtime can be unstable on some arm64
  devices.
</p>

<p>
  Inside proot-distro the guest's <code>/etc/os-release</code> selects the
  package manager: <code>apt</code> (Debian/Ubuntu family),
  <code>pacman</code> (Arch family), <code>dnf</code> (Fedora/RHEL family),
  <code>zypper</code> (openSUSE/SLES), <code>apk</code> (Alpine),
  <code>xbps-install</code> (Void), <code>emerge</code> (Gentoo),
  <code>eopkg</code> (Solus), <code>urpmi</code> (Mageia),
  <code>slapt-get</code> (Slackware), or <code>xpm</code> (X Linux). Termux's
  <code>pkg</code> is only used outside proot-distro.
</p>

<pre><code class="language-bash"># Termux
pkg install -y curl git
curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --yes

# proot-distro: run inside the guest with its own package manager
# (Debian/Ubuntu example)
apt-get update
apt-get install -y curl git
curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --yes</code></pre>

<p>
  On a non-Debian proot guest, install <code>curl</code> and <code>git</code>
  with that guest's manager first: <code>pacman</code>, <code>dnf</code>,
  <code>zypper</code>, <code>apk</code>, <code>xbps-install</code>,
  <code>emerge</code>, <code>eopkg</code>, <code>urpmi</code> or
  <code>xpm</code>. Do not use another distro's manager inside the guest.
</p>

<p>
  The binary installs to <code>$PREFIX/bin</code> on Termux and to
  <code>~/.local/bin</code> inside proot-distro. Pass
  <code>--prefix /usr/local</code> for a system-wide proot-distro install.
  To enable wasm support, set <code>XFETCH_ANDROID_WASM=1</code> before running
  the installer. Uninstall with <code>rm -f "$PREFIX/bin/xfetch"</code> on
  Termux, or remove the binary from your chosen prefix elsewhere, then remove
  <code>~/.config/xfetch</code>.
</p>

<h3>Windows (winget)</h3>

<p>
  xfetch is available from the Windows Package Manager:
</p>

<pre><code class="language-powershell">winget install xfetch</code></pre>

<p>
  See <a href="#windows-winget">Windows (winget)</a> below for update and
  uninstall commands.
</p>

<h3>What the Script Does</h3>

<ol>
  <li>Preflight checks: writable home, disk space, network reachability</li>
  <li>Checks for a usable Rust/Cargo 1.97+ (offers to install it via rustup, no sudo)</li>
  <li>Clones the repository</li>
  <li>Builds the binary with <code>cargo build --release --locked</code> (Android builds disable wasm by default)</li>
  <li>Installs it to <code>~/.local/bin/</code></li>
  <li>Sets up default config files in <code>~/.config/xfetch/</code></li>
  <li>Adds <code>~/.local/bin</code> to your PATH (via <code>~/.bashrc</code>, <code>~/.zshrc</code>, <code>~/.zprofile</code>, or <code>config.fish</code>)</li>
</ol>

<h3>Install Script Options</h3>

<p>
  The install script supports several flags for customization:
</p>

<pre><code class="language-bash"># Install missing system dependencies automatically (prompts for sudo)
bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --install-deps

# Install to a custom prefix
bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --prefix /usr/local

# Skip PATH modification
bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --no-modify-path

# Install from a local clone of the repository
git clone https://github.com/xfetch-cli/xfetch.git
cd xfetch
bash install.sh --local

# Non-interactive install (auto-yes to prompts)
bash install.sh --local --yes</code></pre>

<p>
  For all available flags:
</p>

<pre><code class="language-bash">bash &lt;(curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh) --help</code></pre>

<hr>

<h2>Local Install</h2>

<p>
  If you have already cloned the repository, run the installer directly from the project root:
</p>

<pre><code class="language-bash">cd xfetch
bash install.sh --local</code></pre>

<p>
  This skips the git clone step and builds from your local copy.
</p>

<hr>

<h2>Build from Source (Manual)</h2>

<p>
  For full control over the build:
</p>

<pre><code class="language-bash"># Clone
git clone https://github.com/xfetch-cli/xfetch.git
cd xfetch

# Build release binary
cargo build --release

# The binary is at: target/release/xfetch
# Install it manually:
cp target/release/xfetch ~/.local/bin/

# Generate a starter config (adds the distro ASCII logo when online)
xfetch --gen-config</code></pre>

<p>
  Additional presets are available in
  <a href="https://github.com/xfetch-cli/configs">xfetch-cli/configs</a>.
</p>

<hr>

<h2>Install via Cargo</h2>

<p>
  Install the latest release straight from <a href="https://crates.io/crates/xfetch-cli">crates.io</a>
  (the installed command is <code>xfetch</code>):
</p>

<pre><code class="language-bash">cargo install xfetch-cli</code></pre>

<p>
  This installs to <code>~/.cargo/bin/</code> (ensure it is in your PATH).
</p>

<p>
  Alternatively, install from a local clone of the repository:
</p>

<pre><code class="language-bash">cargo install --path .</code></pre>

<hr>

<h2>macOS (Homebrew)</h2>

<p>
  The easiest way to install xfetch on macOS is via
  <a href="https://brew.sh/">Homebrew</a>. No Rust toolchain or compilation is
  needed — a prebuilt binary is downloaded and verified against its SHA256
  checksum. It works on both Apple Silicon (arm64) and Intel (x86_64) Macs.
</p>

<pre><code class="language-bash">brew tap xfetch-cli/tap
brew install xfetch</code></pre>

<p>
  To update to a newer release:
</p>

<pre><code class="language-bash">brew upgrade xfetch</code></pre>

<p>
  To uninstall:
</p>

<pre><code class="language-bash">brew uninstall xfetch</code></pre>

<p>
  <strong>Note:</strong> because Homebrew installs the binary directly (without
  macOS quarantine), no code signing or Gatekeeper bypass is required.
</p>

<hr>

<h2>X Linux (xpm)</h2>

<p>
  X Linux (<code>ID=x</code>, <code>ID_LIKE=arch</code>) is detected as its own
  distribution. The installer uses <code>xpm</code>, not pacman, to install
  missing build dependencies and, when needed, the <code>rust</code> package.
  Package names are the same as Arch because X consumes the Arch repositories.
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --install-deps</code></pre>

<p>
  To install the dependencies manually:
</p>

<pre><code class="language-bash">sudo xpm sync
sudo xpm install --no-confirm --needed base-devel pkgconf ca-certificates git curl</code></pre>

<p>
  If Rust/Cargo is missing, incomplete or older than 1.97, the installer tries
  <code>sudo xpm install --no-confirm --needed rust</code> before falling back
  to rustup. The installer never falls back to pacman.
</p>

<hr>

<h2>Arch Linux (AUR)</h2>

<p>
  xfetch is packaged in the <a href="https://aur.archlinux.org/packages?O=0&amp;K=xfetch">Arch User Repository</a>
  as <code>xfetch-core-bin</code> (precompiled binary) and <code>xfetch-git</code>
  (builds from source). With an AUR helper such as <code>yay</code>:
</p>

<pre><code class="language-bash">yay -S xfetch-core-bin   # precompiled binary
yay -S xfetch-git        # build from source</code></pre>

<p>
  Without an AUR helper, clone the package repository and build it manually:
</p>

<pre><code class="language-bash">git clone https://aur.archlinux.org/xfetch-core-bin.git
cd xfetch-core-bin
makepkg -si</code></pre>

<p>
  Installs system-wide to <code>/usr/bin/xfetch</code>.
</p>

<p>
  To uninstall the package:
</p>

<pre><code class="language-bash">sudo pacman -R xfetch-core-bin</code></pre>

<p>
  Packages are maintained in the AUR, not in the xfetch repository, so update
  them with <code>pacman -Syu</code> (or your AUR helper); <code>xfetch update</code>
  never replaces a package-manager install.
</p>

<hr>

<h2 id="windows-winget">Windows (winget)</h2>

<p>
  xfetch is available from the <a href="https://learn.microsoft.com/windows/package-manager/winget/">Windows Package Manager</a>.
  No Rust toolchain or compilation is needed:
</p>

<pre><code class="language-powershell">winget install xfetch</code></pre>

<p>
  To update to a newer release:
</p>

<pre><code class="language-powershell">winget upgrade xfetch</code></pre>

<p>
  To uninstall:
</p>

<pre><code class="language-powershell">winget uninstall xfetch</code></pre>

<p>
  <strong>Note:</strong> xfetch detects winget-managed installs and delegates
  <code>xfetch update</code> to
  <code>winget upgrade --id Xfetch-cli.Xfetch --exact</code>. winget may lag
  behind the GitHub release while its manifest is reviewed.
</p>

<hr>

<h2>Verifying Installation</h2>

<p>
  After installing, verify xfetch works:
</p>

<pre><code class="language-bash">xfetch --version</code></pre>

<p>
  You should see version output. Then run it to test the display:
</p>

<pre><code class="language-bash">xfetch</code></pre>

<h3>Troubleshooting &quot;command not found&quot;</h3>

<p>
  If you get a &quot;command not found&quot; error:
</p>

<ul>
  <li><strong>Restart your terminal</strong>, or</li>
  <li>Run <code>source ~/.bashrc</code> (or <code>source ~/.zshrc</code>), or</li>
  <li>Manually add <code>~/.local/bin</code> to your PATH:</li>
</ul>

<pre><code class="language-bash">export PATH="$HOME/.local/bin:$PATH"</code></pre>

<hr>

<h2>Verifying Release Signatures</h2>

<p>
  Every release publishes <code>SHA256SUMS</code>. From <strong>v1.0.1</strong>
  onward each release also ships
  <a href="https://docs.sigstore.dev/cosign/overview/">sigstore</a> (cosign)
  signature material, <code>SHA256SUMS.bundle</code>, produced by the release
  workflow through GitHub Actions OIDC — there is no long-lived signing key to
  trust — plus a GitHub build provenance attestation per archive.
</p>

<p>
  Download the checksums, the bundle and (optionally) the archive you want, then
  verify manually (requires
  <a href="https://docs.sigstore.dev/cosign/system_config/installation/">cosign</a>
  and <code>gh</code>):
</p>

<pre><code class="language-bash">VERSION=1.0.7
ASSET="xfetch-${VERSION}-x86_64-unknown-linux-gnu.tar.gz"
BASE="https://github.com/xfetch-cli/xfetch/releases/download/v${VERSION}"

curl -fsSLO "${BASE}/SHA256SUMS"
curl -fsSLO "${BASE}/SHA256SUMS.bundle"
curl -fsSLO "${BASE}/${ASSET}"

# 1. Verify the signature over SHA256SUMS
cosign verify-blob \
  --bundle SHA256SUMS.bundle \
  --certificate-identity "https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml@refs/tags/v${VERSION}" \
  --certificate-oidc-issuer "https://token.actions.githubusercontent.com" \
  SHA256SUMS

# 2. Verify the archive against the signed checksums
sha256sum -c SHA256SUMS --ignore-missing
# macOS without coreutils:
#   shasum -a 256 -c SHA256SUMS --ignore-missing
# neither available:
#   openssl dgst -sha256 "${ASSET}"   (compare by hand)

# 3. Check the build provenance attestation
gh attestation verify "${ASSET}" --repo xfetch-cli/xfetch</code></pre>

<p>
  The expected signing identity is
  <code>https://github.com/xfetch-cli/xfetch/.github/workflows/release.yml@refs/tags/v*</code>
  and the OIDC issuer is <code>https://token.actions.githubusercontent.com</code>.
</p>

<h3>What the prebuilt installer enforces</h3>

<p>
  <code>install-prebuilt.sh</code> is fail-closed by default:
</p>

<ul>
  <li><strong>The release tag is authoritative.</strong> The version comes from the release JSON <code>tag_name</code> (validated as a strict dotted numeric version), never from the asset filename. The asset must be named exactly <code>xfetch-&lt;tag-version&gt;-&lt;target&gt;.tar.gz</code> (or <code>.zip</code>), and <code>--version</code> must match the tag; otherwise the installer aborts.</li>
  <li><strong>SHA256SUMS is mandatory.</strong> If it cannot be fetched, is empty, does not list the archive, or the digest does not match, the installer aborts.</li>
  <li><strong>Signatures are mandatory from v1.0.1.</strong> If <code>SHA256SUMS.bundle</code> is missing for such a release, the installer aborts; a signature that fails to verify always aborts, even with <code>--allow-unsigned</code>.</li>
  <li><strong>Older releases</strong> (before v1.0.1) were never signed: their missing bundle produces a warning and SHA-256-only install.</li>
  <li><strong>No cosign installed</strong> produces a warning and continues after the SHA-256 check. Pass <code>--require-signature</code> to make a missing cosign (or missing bundle) fatal.</li>
  <li><strong>Hashing tools:</strong> <code>sha256sum</code>, then <code>shasum -a 256</code> (macOS), then <code>openssl dgst -sha256</code>. If none exists the installer aborts rather than skipping verification.</li>
</ul>

<p>
  Escape hatches, both of which are explicit and noisy:
</p>

<ul>
  <li><code>--allow-unsigned</code> accepts a v1.0.1+ release whose signature bundle is missing (SHA-256 only). It does <em>not</em> accept an invalid signature.</li>
  <li><code>--no-checksum</code> disables <strong>both</strong> the SHA-256 and the signature checks. It is dangerous and only appropriate for an archive you obtained through an already-authenticated channel. It cannot be combined with <code>--require-signature</code>.</li>
</ul>

<p>
  <code>install.sh</code> builds from source and never downloads release
  binaries, so the signature check does not apply to it; the same is true for
  <code>cargo install</code>, Homebrew and AUR installs, whose integrity is
  guaranteed by the registry or package manager you use. The Windows prebuilt
  installer (<code>install-prebuilt.ps1</code>) enforces the same SHA-256 and
  cosign policy from v1.0.1 onward: it verifies <code>SHA256SUMS</code> and,
  when the bundle is present and <code>cosign</code> is on <code>PATH</code>,
  verifies <code>SHA256SUMS.bundle</code> with the keyless OIDC identity and
  issuer shown above.
</p>

<p>
  Windows installer options:
</p>

<ul>
  <li><code>-RequireSignature</code> makes a missing <code>SHA256SUMS.bundle</code> or a missing <code>cosign</code> fatal. It cannot be combined with <code>-NoChecksum</code>.</li>
  <li><code>-AllowUnsigned</code> accepts a v1.0.1+ release whose bundle is missing (SHA-256 only). It does <em>not</em> accept an invalid signature.</li>
  <li><code>-NoChecksum</code> disables <strong>both</strong> the SHA-256 and signature checks and prints a loud warning.</li>
</ul>

<hr>

<h2>Updating</h2>

<p>
  xfetch can check for and install new releases itself:
</p>

<pre><code class="language-bash">xfetch update --check   # only report; exits 1 when a newer release exists
xfetch update           # install the newest release
xfetch update --yes     # skip the confirmation prompt</code></pre>

<p>
  The command detects how the binary was installed before touching anything:
</p>

<ul>
  <li>
    <strong>Prebuilt installs</strong> (<code>install-prebuilt.sh</code> on
    Unix, <code>install-prebuilt.ps1</code> on Windows): the matching release
    asset is downloaded, verified against the published
    <code>SHA256SUMS</code>, and the checksum file itself is verified with
    cosign when it is installed (set <code>XFETCH_REQUIRE_SIGNATURE=1</code>
    to fail when cosign or the bundle is missing). The archive is then
    extracted and moved over the current executable.
    Unix uses an atomic rename; Windows uses a self-replace helper because a
    running <code>.exe</code> cannot be deleted. A single <code>xfetch.bak</code>
    (or <code>xfetch.exe.bak</code>) keeps the previous binary and is
    overwritten on the next update.
  </li>
  <li>
    <strong>cargo installs</strong> (<code>~/.cargo/bin</code>): updated with
    <code>cargo install xfetch-cli --force --locked</code>.
  </li>
  <li>
    <strong>Source builds</strong> (<code>install.ps1</code> or
    <code>cargo install --path</code>): rebuilt from the source checkout when
    it still exists; otherwise the command prints the rebuild command. They
    are never replaced with the crates.io release.
  </li>
  <li>
    <strong>winget installs</strong> (Windows): delegated to
    <code>winget upgrade --id Xfetch-cli.Xfetch --exact</code>. xfetch never
    overwrites a winget-managed file itself. winget may lag behind the GitHub
    release while its manifest is reviewed; in that case the command reports
    the pending manifest instead of pretending the update succeeded.
  </li>
  <li>
    <strong>Manual copies and local builds</strong>: never replaced
    automatically; the command prints the right command or the release URL.
  </li>
</ul>

<p>
  The PowerShell installers write
  <code>%LOCALAPPDATA%\xfetch\install.json</code> to record whether the binary
  is a prebuilt install or a source build. This is what distinguishes a
  script-installed binary from a manual copy in the same directory. Existing
  installs without a receipt are treated conservatively as unknown.
</p>

<p>
  <code>xfetch update --prebuilt --bin-dir &lt;dir&gt;</code> forces the
  in-place update of <code>&lt;dir&gt;/xfetch</code> (or
  <code>&lt;dir&gt;\xfetch.exe</code> on Windows). It refuses to touch
  binaries owned by cargo or winget. This is also the escape hatch for a
  manually downloaded binary.
</p>

<p>
  <code>GH_TOKEN</code> or <code>GITHUB_TOKEN</code> raise the GitHub API rate
  limit, and <code>XFETCH_UPDATE_API</code> overrides the release endpoint
  (useful for mirrors and tests).
</p>

<h2>Uninstallation</h2>

<p>
  See the <a href="UNINSTALLATION.md">Uninstallation Guide</a> for detailed instructions.
</p>

<p><strong>Quick uninstall from the CLI:</strong></p>

<pre><code class="language-bash">xfetch self-uninstall
xfetch self-uninstall --purge --yes</code></pre>

<p><strong>Quick uninstall script:</strong></p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.sh | bash</code></pre>

<p><strong>Uninstall including config files and PATH entries:</strong></p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.sh | bash -s -- --purge</code></pre>

<p><strong>Manual removal:</strong></p>

<pre><code class="language-bash">rm -f ~/.local/bin/xfetch
rm -rf ~/.config/xfetch</code></pre>

<hr>

<h2>Shell Integration</h2>

<p>
  Generate completions for your shell and install the man page:
</p>

<pre><code class="language-bash"># Bash
xfetch completions bash > ~/.local/share/bash-completion/completions/xfetch

# Zsh
xfetch completions zsh > ~/.zfunc/_xfetch

# Fish
xfetch completions fish > ~/.config/fish/completions/xfetch.fish

# Man page
xfetch man --output ~/.local/share/man/man1/xfetch.1</code></pre>

<p>
  See <a href="CLI.md">CLI.md</a> for the complete command reference, JSON
  output and exit codes.
</p>

<h2>Next Steps</h2>

<ul>
  <li><a href="CONFIGURATION.md">Configuration Guide</a> — customize modules, logos, colors, and layouts</li>
  <li><a href="GEN_CONFIG.md">Config Generation Guide</a> — generate a starter config with the distro logo and your layout</li>
  <li><a href="LAYOUTS.md">Layouts Guide</a> — explore built-in display layouts</li>
  <li><a href="PLUGINS.md">Plugins Guide</a> — extend xfetch with external plugins</li>
</ul>
