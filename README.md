<h1 align="center">
<img src="https://raw.githubusercontent.com/xfetch-cli/assets/main/logo/banner/xfetch.svg" width="100%" alt="XFetch banner" /></h1>

<div align="center">

[![License](https://img.shields.io/badge/license-GPL--3.0--only-blue?style=flat-square)](https://github.com/xfetch-cli/xfetch/blob/main/LICENSE)
[![Platform](https://img.shields.io/badge/platform-linux%20%7C%20macOS%20%7C%20windows-lightgrey?style=flat-square)](https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/INSTALLATION.md)
[![Build](https://img.shields.io/github/actions/workflow/status/xfetch-cli/xfetch/rust-tests.yml?style=flat-square&logo=github&label=build)](https://github.com/xfetch-cli/xfetch/actions/workflows/rust-tests.yml)
[![Stars](https://img.shields.io/github/stars/xfetch-cli/xfetch?style=flat-square&logo=github)](https://github.com/xfetch-cli/xfetch/stargazers)

<p>A cross-platform system information fetching tool written in Rust.</p>

<a href="https://xfetch-cli.github.io/web/previews">
<img src="https://xfetch-cli.github.io/web/previews/xfetch-demo.gif" width="900" alt="Demo" >
</a>

</div>

<!--Menu-->
<div align="left">
  <h2>Menu</h2>
  <ul>
    <li><a href="#previews">Previews </a></li>
    <li><a href="#quick-install">Quick Install </a></li>
    <li><a href="#features">Features </a></li>
    <li><a href="#quick-install">Installation </a></li>
    <li><a href="#configuration">Configuration </a> </li>
    <li><a href="#usage">Usage </a> </li>
    <li><a href="#related-documents">Related Documents </a>
    </li>
    <li><a href="#related-repos">Related Repos </a> </li>
    <li><a href="#about-the-developer">About X </a> </li>
  </ul>
</div>


<!-- previews-->
</div>

<h2  id="previews" align="center"> Previews</h2>

<p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-linux-2.webp" alt="Preview Linux" width="850"/>
  </p>

<details>
  <summary>More... </summary>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-linux-1.gif" alt="Preview Linux" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-linux-3.webp" alt="Preview Linux" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-linux-4.webp" alt="Preview Linux" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-linux-5.webp" alt="Preview Linux" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-linux-6.webp" alt="Preview Linux" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-windows-1.webp" alt="Preview Windows" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-windows-2.webp" alt="Preview Windows" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/preview-windows-3.webp" alt="Preview Windows" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/macos-preview-1.gif" alt="Preview macOS" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/macos-preview-2.webp" alt="Preview macOS" width="850"/>
  </p>

  <p align="center">
    <img src="https://xfetch-cli.github.io/web/previews/macos-preview-3.webp" alt="Preview macOS" width="850"/>
  </p>
</details>


<h2 id="quick-install" align="center"> Quick Install</h2>

**Linux / macOS** (no sudo required):
```bash
curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash
```

The installer asks automatically for anything missing (Rust, C compiler, git, curl) — sudo is
only used to install those dependencies, after your confirmation. For non-interactive runs (CI):
```bash
curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.sh | bash -s -- --install-deps
```

**Windows (PowerShell):**
```powershell
# Prebuilt binary (no Rust needed)
irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install-prebuilt.ps1 | iex

# From source
irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/install.ps1 | iex
```

**Windows (winget):**
```powershell
winget install xfetch
```

**Cargo (crates.io):**
```bash
cargo install xfetch-cli
```

**macOS (Homebrew):**
```bash
brew tap xfetch-cli/tap && brew install xfetch
```

**Arch Linux (AUR, via yay):**
```bash
yay -S xfetch-core-bin   # precompiled binary
yay -S xfetch-git        # build from source
```

**X Linux (AUR, via xpm-aur):**
```bash
xpm-aur -S xfetch-core-bin   # precompiled binary
xpm-aur -S xfetch-git        # build from source
```

**X Linux:** the installer detects `ID=x` and uses `xpm` for missing build
dependencies and the Rust package, without falling back to pacman.

> For detailed installation steps — prerequisites, manual builds, package managers, and uninstallation — see the [Installation Guide](docs/en/guides/INSTALLATION.md).

<h2 id="features" align="center"> Features</h2>

- **Cross-platform**: Works on Linux, Windows, and macOS.
- **Customizable**: Configure modules, layouts, icons and colors via `config.jsonc`.
- **Fast**: Written in Rust for performance.
- **Animated logos**: Animate the ASCII logo with plugins (e.g. `animate-logo`).
- **Effects**: Installable intro animations that reveal the info with style (e.g. a "decrypt" effect) — opt-in via `"effects"` in the config.
- **Daemon mode**: Pin an animated fetch at the top of the terminal and keep using the shell below.
- **Live stats daemon**: Turn the pinned fetch into a live panel — re-probes cpu/memory/battery/... every few seconds (`daemon_live`), with hot reload of the config on the fly (`daemon_live_reload`).
- **Themes, plugins, extensions, commands & layers**: Switch visual themes, extend info with plugins, transform the config with extensions, add CLI commands, and install complete layer features that run as `xfetch <name>` and can hook the fetch pipeline.
- **WebAssembly guests (optional layer)**: Plugins, effects, extensions, commands and layers can be sandboxed `.wasm` artifacts written in Rust, Python, Go, C and more, with manifest-based capabilities. Install the runtime layer with `xfetch install wasm`. See [docs/en/guides/WASM.md](docs/en/guides/WASM.md).
- **Share mode**: `xfetch --share` prints a plain report without logo, icons or colors and hides sensitive modules by default; add more with `share_hide` in the config.
- **Interactive TUI**: `xfetch --tui` edits the config with a live preview, addon options, module groups and the JSONC file preserved on save.

<h3>What's new in 1.0.8</h3>

- **Extended probes**: opt-in CPU (vendor, microcode, topology, caches),
  virtualization/cgroup, disk partitions and devices, link details,
  ARP/NDP neighbors and hardware inventory modules backed by sinf 0.1.3.
- **Faster fetch**: concurrent Linux probes and package scans, selective sinf
  snapshots, optimized macOS probes and a native Windows fetch path.
- **Wasm runtime layer**: WebAssembly tooling moved to the optional
  `xfetch-layers/wasm` layer (`xfetch install wasm`), and layer installs now
  prefer verified prebuilt native artifacts.
- **Online dependencies**: sinf 0.1.3 and the four xfetch API 0.3.3 crates are
  consumed from crates.io, so standalone builds no longer need a sibling
  checkout.
- **TUI and docs**: layer/addon options in the TUI, benchmark guides for macOS,
  Windows and Linux, and updated English/Spanish reference docs.

<h2 id="configuration" align="center"> Configuration </h2>

xfetch looks for a configuration file at:

- **Linux**: `~/.config/xfetch/config.jsonc`
- **Windows**: `%APPDATA%\xfetch\config.jsonc`
- **macOS**: `~/Library/Application Support/xfetch/config.jsonc`

Additional curated presets and example configs are maintained in
[`xfetch-cli/configs`](https://github.com/xfetch-cli/configs).

### Example Config (`config.jsonc`)

```jsonc
// Configuration for xfetch
{
  // Path to custom ASCII art file (optional)
  "ascii": null, 
  // Modules to display
  "modules": [
    "os",
    "kernel",
    "wm",
    "packages",
    "shell",
    "cpu",
    "gpu",
    "memory",
    "disk",
    "battery",
    "uptime",
    "terminal"
  ],
  // Enable colors
  "show_colors": true
}
```

<h2 id="usage" align="center"> Usage</h2>

Simply run `xfetch` in your terminal.

```bash
xfetch                          # render the fetch
xfetch --json                   # machine-readable fetch
xfetch --share                  # plain report with sensitive modules hidden
xfetch --share --json           # filtered machine-readable report
xfetch --get os,cpu,memory      # print specific values
xfetch --modules os,kernel,cpu  # override the rendered modules
xfetch --layout right           # runtime layout override
xfetch --theme dracula          # runtime theme override
xfetch --format 'os={{os}}'     # inline output template
xfetch modules                  # list module keys
xfetch doctor                   # diagnose config, terminal and addons
xfetch doctor --fix             # apply safe fixes
xfetch doctor --bench --image   # probe timings and logo preview
xfetch paths                    # resolved config/addon/cache paths
xfetch env                      # platform, environment and settings
xfetch build-info               # build profile and enabled features
xfetch config validate          # validate the config file
xfetch config edit              # edit and validate the config
xfetch --backup                 # back up the current config
xfetch --restore                # restore the latest backup
xfetch command install github   # install a command addon
xfetch run github -- owner/repo # run it
xfetch layer install demo       # install a layer
xfetch demo -- hello            # run its top-level command
xfetch theme search dark        # search the remote theme registry
xfetch logo preview arch        # preview a catalog logo
xfetch schema fetch             # JSON Schema for machine output
xfetch --log-json --log-level debug  # structured logs on stderr
xfetch completions zsh          # shell completions
xfetch man                      # man page
xfetch --daemon                 # pin an animated fetch at the top (daemon mode)
xfetch --daemon-stop            # stop the daemon
xfetch --no-daemon-live         # disable the live stats daemon (config: "daemon_live": true)
xfetch --daemon-live-stop       # stop the live stats daemon
xfetch --daemon-live-reload     # hot reload the live stats daemon ("daemon_live_reload": true)
xfetch --config path/to/config.jsonc
xfetch --gen-config             # generate a starter config
xfetch --clean-cache            # clear the module cache
xfetch plugin install <name>    # install a plugin
xfetch plugin install --all      # install every catalog plugin
xfetch plugin update --all       # update every installed plugin
xfetch plugin search <query>    # search the plugin catalog
xfetch plugin available         # list the plugin catalog
xfetch extension install <name> # install an extension
xfetch extension search <query> # search the extension catalog
xfetch theme list               # list themes
xfetch effects install <name>   # install an intro effect (e.g. decrypt)
xfetch effects search <query>   # search the effect catalog
xfetch update --check           # check for a newer release
xfetch update                   # update to the latest release
```

> Full documentation: see the docs below.

<h2 id="related-documents" align="center">Related Documents</h2>

<div align="left">
  <ul>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/README.md">Documentation Index (English / Español)</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/INSTALLATION.md">Installation</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/CONFIGURATION.md">Config</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/CLI.md">CLI</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/structure/01-architecture.md">Architecture</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/submodules_configuration.md">Submodule Config (labels &amp; formats)</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/DAEMON.md">Daemon Mode</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/LAYOUTS.md">Layouts</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/PLUGINS.md">Plugins</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/EFFECTS.md">Effects</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/EXTENSIONS.md">Extensions</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/LAYERS.md">Layers</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/docs/en/guides/UNINSTALLATION.md">Uninstall</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/ROADMAP.md">Roadmap</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/LICENSE">License</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/CONTRIBUTING.md">Contributing</a></li>
    <li><a href="https://github.com/xfetch-cli/xfetch/blob/main/SECURITY.md">Security</a></li>
  </ul>
</div>

<p align="center"><em>Contribute to the project, report issues, or connect with the developer using the links around</em></p>

<h2 align="center" id="license">License</h2>
<p align="center">
  The xfetch core and first-party addons are licensed under GPL-3.0-only.
  Third-party addons may use their own licenses under the addon exception
  included in the <a href="./LICENSE">LICENSE</a>; a GPL-3.0-only compatible
  license is recommended. Dependency licenses are listed in
  <a href="./docs/en/guides/ATTRIBUTIONS.md">docs/en/guides/ATTRIBUTIONS.md</a>.
</p>

<h2 align="center" id="related-repos">Related Repos</h2>
<ul>
  <li><a href="https://github.com/xfetch-cli/api">XFetch API</a></li>
  <li><a href="https://github.com/xfetch-cli/configs">XFetch Configs </a></li>
  <li><a href="https://github.com/xfetch-cli/plugins">XFetch Plugins </a></li>
  <li><a href="https://github.com/xfetch-cli/effects">XFetch Effects </a></li>
  <li><a href="https://github.com/xfetch-cli/extensions">XFetch Extensions </a></li>
  <li><a href="https://github.com/xfetch-cli/commands">XFetch Commands </a></li>
</ul>


<div id="about-the-developer" align="center">
<h2>X</h2>

<a href="https://xscriptor.io">Dev</a>
 & 
<a href="https://github.com/xscriptor">Git</a>
 & 
<a href="https://www.xscriptor.com">X</a>

</div>
