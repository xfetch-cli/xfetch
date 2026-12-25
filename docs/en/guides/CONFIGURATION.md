<h1>Configuration Guide</h1>

<p>
  <strong>xfetch</strong> is highly customizable using JSONC (JSON with Comments) files. This guide explains how to customize every aspect of the tool.
</p>

<h2>Config File Location</h2>

<p>
  By default, xfetch looks for a configuration file at:
</p>

<ul>
  <li><strong>Linux</strong>: <code>~/.config/xfetch/config.jsonc</code></li>
  <li><strong>Windows</strong>: <code>%APPDATA%\xfetch\config.jsonc</code></li>
  <li><strong>macOS</strong>: <code>~/Library/Application Support/xfetch/config.jsonc</code></li>
</ul>

<p>
  You can also pass a custom config file using the <code>--config</code> flag:
</p>

<pre><code class="language-bash">xfetch --config path/to/my_config.jsonc</code></pre>

<p>
  Curated presets and plugin-oriented examples are maintained separately in
  <a href="https://github.com/xfetch-cli/configs">xfetch-cli/configs</a>.
</p>

<h2>Command Line Options</h2>

<p>
  This table is a summary. The complete reference, including output modes, JSON
  schemas, runtime overrides and exit codes, is in
  <a href="CLI.md">CLI.md</a>.
</p>

<table>
  <thead>
    <tr><th>Flag / Command</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr><td><code>xfetch</code></td><td>Render the fetch with the default (or configured) layout.</td></tr>
    <tr><td><code>xfetch --config &lt;path&gt;</code></td><td>Use a custom config file.</td></tr>
    <tr><td><code>xfetch --daemon</code></td><td>Run in daemon mode: pin an animated fetch at the top of the terminal while keeping the prompt usable below. See <a href="DAEMON.md">DAEMON.md</a>.</td></tr>
    <tr><td><code>xfetch --daemon-stop</code></td><td>Stop the running daemon.</td></tr>
    <tr><td><code>xfetch --no-daemon-live</code></td><td>Disable the live stats daemon (<code>daemon_live</code>) even if it is enabled in the config.</td></tr>
    <tr><td><code>xfetch --daemon-live-stop</code></td><td>Stop the running live stats daemon.</td></tr>
    <tr><td><code>xfetch --daemon-live-reload</code></td><td>Force hot reload in the live stats daemon (same as <code>"daemon_live_reload": true</code>).</td></tr>
    <tr><td><code>xfetch --gen-config</code></td><td>Generate a starter config at the default location. See <a href="GEN_CONFIG.md">GEN_CONFIG.md</a>.</td></tr>
    <tr><td><code>xfetch --list-layouts</code></td><td>Print the layout names accepted by <code>--layout</code>.</td></tr>
    <tr><td><code>xfetch --layout &lt;name&gt;</code></td><td>Override the layout for this run. With <code>--gen-config</code>, select the generated layout.</td></tr>
    <tr><td><code>xfetch --theme &lt;name&gt;</code></td><td>Override the active theme for this run.</td></tr>
    <tr><td><code>xfetch --modules &lt;list&gt;</code>, <code>--only &lt;list&gt;</code></td><td>Override the rendered module list with a comma-separated key list.</td></tr>
    <tr><td><code>xfetch --json</code></td><td>Emit machine-readable JSON with <code>schema_version: 1</code>.</td></tr>
    <tr><td><code>xfetch --get &lt;key&gt;</code></td><td>Print only the requested module keys. Repeat the flag or use commas.</td></tr>
    <tr><td><code>xfetch --template &lt;file&gt;</code>, <code>--format &lt;string&gt;</code></td><td>Render the fetch with a template using <code>{{key}}</code> placeholders.</td></tr>
    <tr><td><code>xfetch --color auto|always|never</code>, <code>--no-color</code></td><td>Control ANSI output. Images are not affected.</td></tr>
    <tr><td><code>xfetch --offline</code></td><td>Disable public IP, catalogs, update checks and logo fetch.</td></tr>
    <tr><td><code>xfetch --no-cache</code></td><td>Bypass the package and public-IP cache for this run.</td></tr>
    <tr><td><code>xfetch --quiet</code>, <code>--verbose</code></td><td>Suppress informational output or print extra diagnostics.</td></tr>
    <tr><td><code>xfetch --log-level &lt;level&gt;</code></td><td>Log level: off, error, warn, info, debug or trace.</td></tr>
    <tr><td><code>xfetch --log-json</code></td><td>Emit logs as JSON lines on stderr.</td></tr>
    <tr><td><code>xfetch --list-modules</code></td><td>Print the module keys accepted in <code>modules</code>.</td></tr>
    <tr><td><code>xfetch doctor [--network] [--fix] [--bench] [--image]</code></td><td>Diagnose the binary, config, terminal, image protocol, addons and cache. <code>--fix</code> applies safe fixes; <code>--bench</code> adds probe timings; <code>--image</code> previews the logo in a TTY.</td></tr>
    <tr><td><code>xfetch modules</code></td><td>List the module registry (same as <code>--list-modules</code>).</td></tr>
    <tr><td><code>xfetch config validate|print|get|set|unset|reset|edit|backups|prune|backup|restore</code></td><td>Validate, print, read, edit, back up or restore the configuration. See <a href="CLI.md">CLI.md</a>.</td></tr>
    <tr><td><code>xfetch completions &lt;shell&gt;</code></td><td>Generate shell completions (bash, zsh, fish, elvish, powershell).</td></tr>
    <tr><td><code>xfetch man [--output &lt;path&gt;]</code></td><td>Render the man page.</td></tr>
    <tr><td><code>xfetch addon &lt;kind&gt; &lt;action&gt;</code></td><td>Unified addon command for plugins, effects, extensions, commands and layers.</td></tr>
    <tr><td><code>xfetch command install|list|info|search|update|rollback|remove</code></td><td>Manage CLI command addons. See <a href="CLI.md">CLI.md</a>.</td></tr>
    <tr><td><code>xfetch run &lt;name&gt; [--] &lt;args&gt;</code></td><td>Run an installed command addon; <code>--render</code> uses the core layout.</td></tr>
    <tr><td><code>xfetch theme search|info|install|update|list|set|remove|export</code></td><td>Manage local and remote themes. See <a href="THEMES.md">THEMES.md</a> and <a href="CLI.md">CLI.md</a>.</td></tr>
    <tr><td><code>xfetch logo list|preview</code></td><td>Browse and preview the ASCII logo catalog.</td></tr>
    <tr><td><code>xfetch schema [kind]</code></td><td>Print JSON Schema documents for machine-readable outputs.</td></tr>
    <tr><td><code>xfetch paths</code></td><td>Print resolved config, addon, cache, backup and data paths.</td></tr>
    <tr><td><code>xfetch env</code></td><td>Print build, platform, environment, settings and path context.</td></tr>
    <tr><td><code>xfetch build-info</code></td><td>Print version, target, profile and enabled features.</td></tr>
    <tr><td><code>xfetch self-uninstall [--purge]</code></td><td>Remove the binary and optionally config, cache and data.</td></tr>

    <tr><td><code>xfetch --clean-cache</code></td><td>Clear the module cache.</td></tr>
    <tr><td><code>xfetch --backup</code></td><td>Back up the config currently in use, including its theme and config-roulette routes.</td></tr>
    <tr><td><code>xfetch --restore</code></td><td>Restore the most recent config backup.</td></tr>
    <tr><td><code>xfetch --benchmark</code></td><td>Print benchmarking info for the info gathering step.</td></tr>
    <tr><td><code>xfetch plugin install|list|update|rollback|remove &lt;name&gt;</code></td><td>Manage plugins, including <code>install --all</code> and <code>update --all</code>. See <a href="PLUGINS.md">PLUGINS.md</a>.</td></tr>
    <tr><td><code>xfetch extension install|list|update|rollback|remove &lt;name&gt;</code></td><td>Manage extensions, including <code>install --all</code> and <code>update --all</code>. See <a href="EXTENSIONS.md">EXTENSIONS.md</a>.</td></tr>
    <tr><td><code>xfetch theme list|set|remove|export &lt;name&gt;</code></td><td>Manage themes. See <a href="THEMES.md">THEMES.md</a>.</td></tr>
    <tr><td><code>xfetch effects install|list|update|rollback|remove &lt;name&gt;</code></td><td>Manage intro effects, including <code>install --all</code> and <code>update --all</code>. See <a href="EFFECTS.md">EFFECTS.md</a>.</td></tr>
    <tr><td><code>xfetch wasm inspect|run|wit</code></td><td>WebAssembly guest tooling. See <a href="WASM.md">WASM.md</a>.</td></tr>
    <tr><td><code>xfetch update [--check] [--prebuilt] [--bin-dir &lt;dir&gt;] [--yes] [--rollback]</code></td><td>Check for a newer release and install it when the install method is recognized, or roll back to the previous binary. See <a href="INSTALLATION.md">INSTALLATION.md</a>.</td></tr>
  </tbody>
</table>

<h2>Themes</h2>

<p>
  xfetch has a theme system that lets you switch visual styles (colors, icons, layout) independently from your module configuration.
</p>

<p>
  Set the active theme in your config with the <code>theme</code> field:
</p>

<pre><code class="language-jsonc">{
    &quot;theme&quot;: &quot;berlin&quot;,
    &quot;modules&quot;: [&quot;os&quot;, &quot;kernel&quot;, &quot;memory&quot;]
}</code></pre>

<p>
  Theme files live in <code>~/.config/xfetch/themes/&lt;name&gt;.jsonc</code> and contain only visual fields (colors, icons, layout). The theme merges with your config with the theme having highest priority.
</p>

<p>See <a href="THEMES.md">THEMES.md</a> for the full theme system reference.</p>

<h2>Basic Structure</h2>

<p>
  A minimal configuration looks like this:
</p>

<pre><code class="language-jsonc">{
    &quot;modules&quot;: [&quot;os&quot;, &quot;kernel&quot;, &quot;memory&quot;],
    &quot;show_colors&quot;: true
}</code></pre>

<h2>Customizing Modules</h2>

<p>
  The <code>modules</code> array determines which information is displayed and in what order.
</p>

<p><strong>Available Modules:</strong></p>

<ul>
  <li><code>os</code>: Operating System name and architecture</li>
  <li><code>kernel</code>: Kernel version</li>
  <li><code>hostname</code>: Hostname of the machine</li>
  <li><code>user</code>: Current username</li>
  <li><code>uptime</code>: System uptime</li>
  <li><code>datetime</code>: Current date and time</li>
  <li><code>packages</code>: Package count (pacman, dpkg, brew, scoop, etc.). Also <code>packages:&lt;manager&gt;</code> to show a single manager — see <a href="#package-count-modules">Package Count Modules</a>.</li>
  <li><code>shell</code>: Current shell (bash, zsh, powershell, etc.)</li>
  <li><code>terminal</code>: Current terminal emulator</li>
  <li><code>wm</code>: Window Manager / Desktop Environment</li>
  <li><code>cpu</code>: CPU model and frequency</li>
  <li><code>cpu:temp</code>: CPU temperature (Linux, hwmon/thermal)</li>
  <li><code>cpu:power</code>: CPU package power (Linux, RAPL/hwmon)</li>
  <li><code>cpu:vendor</code>: CPU vendor and family/model/stepping (Linux/macOS/Windows)</li>
  <li><code>cpu:microcode</code>: CPU microcode revision (Linux/macOS/Windows)</li>
  <li><code>cpu:topology</code>: CPU sockets, physical cores and threads (Linux/Windows)</li>
  <li><code>cpu:caches</code>: CPU cache levels and sizes (Linux/Windows)</li>
  <li><code>virtualization</code>: Hypervisor and container detection (Linux/macOS/Windows)</li>
  <li><code>cgroup</code>: Current cgroup version, memory/CPU/PID/IO limits and PSI (Linux)</li>
  <li><code>gpu</code>: GPU model</li>
  <li><code>memory</code>: RAM usage</li>
  <li><code>swap</code>: Swap memory usage</li>
  <li><code>disk</code>: Disk usage (first disk)</li>
  <li><code>disk:health</code>: SMART health of the first disk (Linux/Windows)</li>
  <li><code>disk:io</code>: I/O counters of the first disk (Linux/Windows)</li>
  <li><code>disk:inodes</code>: Inode usage of the first disk (Linux)</li>
  <li><code>disk:partitions</code>: Mounted partitions with size, filesystem and mount options (Linux/Windows)</li>
  <li><code>disk:devices</code>: Physical storage devices, model, size and HDD/SSD (Linux/Windows)</li>
  <li><code>power_supplies</code>: Batteries, UPS, mains, USB and wireless supplies (Linux/macOS/Windows)</li>
  <li><code>sensors</code>: Hardware sensors (temperature, fan, voltage, power, humidity, energy, PWM) with units and alarms (Linux/macOS)</li>
  <li><code>firmware</code>: BIOS, board and chassis inventory (Linux/Windows)</li>
  <li><code>memory:hardware</code>: SMBIOS memory modules and populated/empty slots (Linux/Windows)</li>
  <li><code>pci</code>: PCI devices with driver, PCIe link, NUMA and IOMMU details (Linux/Windows)</li>
  <li><code>displays</code>: Connected display inventory and physical size (Linux/Windows)</li>
  <li><code>battery</code>: Battery percentage and status</li>
  <li><code>local_ip</code>: Local IPv4 address</li>
  <li><code>local_ip:v6</code>: Local IPv6 address</li>
  <li><code>public_ip</code>: Public IP address (requires network access)</li>
  <li><code>interfaces</code>: Network interfaces</li>
  <li><code>interfaces:link</code>: Link state, speed, duplex, carrier and drop/error counters (Linux/macOS/Windows)</li>
  <li><code>neighbors</code>: ARP/NDP neighbour table (Linux/macOS/Windows)</li>
  <li><code>dns</code>: Configured DNS servers (Linux/Windows)</li>
  <li><code>wifi</code>: Wireless SSID, signal and frequency (Linux/Windows)</li>
  <li><code>palette</code>: Color palette</li>
</ul>

<p>
  Modules with a colon (<code>cpu:*</code>, <code>disk:*</code>,
  <code>packages:*</code>, <code>interfaces:link</code>, <code>local_ip:v6</code>,
  <code>memory:hardware</code>) are opt-in submodules. Extended probes run
  only when the key is present in <code>modules</code>, return
  <code>N/A</code> when the platform or hardware cannot provide data, and
  bound/sanitize list output. Use <code>xfetch --list-modules</code> for the
  canonical list and platforms.
</p>

<h2 id="package-count-modules">Package Count Modules</h2>

<p>
  The <code>packages</code> module shows the total package count, joining every detected manager on one line:
</p>

<pre><code class="language-plain">1090 (pacman) + 21 (aur) + 0 (flatpak)</code></pre>

<p>
  To show <strong>one manager only</strong> — as its own module line — use the <code>packages:&lt;manager&gt;</code> key. The manager name must match the label shown between parentheses in the <code>packages</code> output.
</p>

<pre><code class="language-jsonc">{
    // Arch: official packages in one line, AUR packages in another
    "modules": ["os", "kernel", "packages:pacman", "packages:aur"]
}</code></pre>

<p><strong>Per-platform manager labels:</strong></p>

<table>
  <thead>
    <tr><th>Key</th><th>Platform</th><th>Counts</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>packages</code></td><td>all</td>
      <td>Every detected manager, joined horizontally with <code> + </code>.</td>
    </tr>
    <tr>
      <td><code>packages:pacman</code></td><td>Arch (pacman)</td>
      <td>Official repository packages only (<code>pacman -Qn</code>); falls back to the local database when the binary is unavailable.</td>
    </tr>
    <tr>
      <td><code>packages:aur</code></td><td>Arch (pacman)</td>
      <td>AUR and manually installed packages (<code>pacman -Qm</code>).</td>
    </tr>
    <tr>
      <td><code>packages:xpm</code></td><td>X Linux (xpm)</td>
      <td>Installed packages visible to xpm (its database plus the pacman local database it shares).</td>
    </tr>
    <tr>
      <td><code>packages:xp</code></td><td>X Linux (xpm)</td>
      <td>Native X packages installed from the <code>x</code> repository (subset of <code>xpm</code>).</td>
    </tr>
    <tr>
      <td><code>packages:xpm-aur</code></td><td>X Linux (xpm-aur)</td>
      <td>Installed AUR packages tracked by xpm-aur.</td>
    </tr>
    <tr>
      <td><code>packages:dpkg</code></td><td>Debian, Ubuntu</td>
      <td>apt packages.</td>
    </tr>
    <tr>
      <td><code>packages:rpm</code></td><td>Fedora, RHEL, openSUSE</td>
      <td>RPM packages.</td>
    </tr>
    <tr>
      <td><code>packages:apk</code></td><td>Alpine</td>
      <td>Alpine packages.</td>
    </tr>
    <tr>
      <td><code>packages:xbps-query</code></td><td>Void</td>
      <td>Void packages.</td>
    </tr>
    <tr>
      <td><code>packages:portage</code></td><td>Gentoo</td>
      <td>Portage packages.</td>
    </tr>
    <tr>
      <td><code>packages:nix-env</code></td><td>NixOS</td>
      <td>Packages in the user profile (<code>nix-env -q</code>).</td>
    </tr>
    <tr>
      <td><code>packages:flatpak</code></td><td>Linux</td>
      <td>Flatpak applications (when installed).</td>
    </tr>
    <tr>
      <td><code>packages:snap</code></td><td>Linux</td>
      <td>Snap packages (only when snapd is running).</td>
    </tr>
    <tr>
      <td><code>packages:brew</code></td><td>macOS</td>
      <td>Homebrew formulae.</td>
    </tr>
    <tr>
      <td><code>packages:scoop</code></td><td>Windows</td>
      <td>Scoop apps.</td>
    </tr>
    <tr>
      <td><code>packages:winget</code></td><td>Windows</td>
      <td>Apps installed through the winget source.</td>
    </tr>
  </tbody>
</table>

<blockquote>
  <strong>Notes:</strong>
  <ul>
    <li>A manager only appears when it is installed and detected; the same manager can produce several labels (e.g. <code>pacman</code> and <code>aur</code> on Arch).</li>
    <li>A <code>packages:&lt;manager&gt;</code> key whose label was not detected renders nothing — the module line is skipped, with no error.</li>
    <li>There is no built-in vertical/list rendering of the full breakdown; add one <code>packages:&lt;manager&gt;</code> key per manager to get one line each.</li>
  </ul>
</blockquote>

<h2>Logos and ASCII Art</h2>

<p>
  You can display custom logos using text files or images.
</p>

<h3>Color System for ASCII Logos</h3>

<p>
  xfetch supports two methods for coloring ASCII logos:
</p>

<h4>1. ANSI Escape Codes in Custom ASCII Files</h4>

<p>
  When using a custom ASCII logo file (via <code>logo_path</code> or <code>ascii</code>), you can embed <strong>ANSI escape codes</strong> directly in the text file to add colors. The escape codes are interpreted by the terminal to render colored text.
</p>

<p><strong>Format:</strong> <code>\x1b[&lt;code&gt;m</code> or <code>\033[&lt;code&gt;m</code></p>

<p><strong>Available Foreground Color Codes:</strong></p>

<table>
  <thead>
    <tr><th>Color</th><th>Code</th><th>Example</th></tr>
  </thead>
  <tbody>
    <tr><td>Black</td><td>30</td><td><code>\x1b[30mText\x1b[0m</code></td></tr>
    <tr><td>Red</td><td>31</td><td><code>\x1b[31mText\x1b[0m</code></td></tr>
    <tr><td>Green</td><td>32</td><td><code>\x1b[32mText\x1b[0m</code></td></tr>
    <tr><td>Yellow</td><td>33</td><td><code>\x1b[33mText\x1b[0m</code></td></tr>
    <tr><td>Blue</td><td>34</td><td><code>\x1b[34mText\x1b[0m</code></td></tr>
    <tr><td>Magenta</td><td>35</td><td><code>\x1b[35mText\x1b[0m</code></td></tr>
    <tr><td>Cyan</td><td>36</td><td><code>\x1b[36mText\x1b[0m</code></td></tr>
    <tr><td>White</td><td>37</td><td><code>\x1b[37mText\x1b[0m</code></td></tr>
    <tr><td>Gray</td><td>90</td><td><code>\x1b[90mText\x1b[0m</code></td></tr>
  </tbody>
</table>

<p><strong>256-Color Mode:</strong> <code>\x1b[38;5;&lt;n&gt;m</code> where &lt;n&gt; is 0-255</p>

<p><strong>RGB True Color:</strong> <code>\x1b[38;2;&lt;r&gt;;&lt;g&gt;;&lt;b&gt;m</code></p>

<p><strong>Reset Code:</strong> <code>\x1b[0m</code> (resets all formatting)</p>

<p><strong>Example ASCII Logo with Colors (<code>x_logo.txt</code>):</strong></p>

<pre><code class="language-plain">\x1b[36m      \\\\\\      ///
\x1b[36m       \\\\\\    ///
\x1b[35m        \\\\\\  ///
\x1b[35m         \\\\///
\x1b[33m         ///\\\\
\x1b[33m        ///  \\\\\\
\x1b[32m       ///    \\\\\\
\x1b[32m      ///      \\\\\</code></pre>

<p>This creates a gradient effect from cyan to green.</p>

<h4>2. Default ASCII Logo Color</h4>

<p>
  When <strong>no custom logo is specified</strong>, xfetch uses a built-in default ASCII logo. This logo is rendered with a <strong>gray color</strong> (<code>RGB: 128, 128, 128</code>) applied programmatically.
</p>

<p>
  The color is set in <code>src/ui/print.rs</code> (<code>DEFAULT_LOGO_COLOR</code>) using crossterm:
</p>

<pre><code class="language-rust">SetForegroundColor(Color::Rgb { r: 128, g: 128, b: 128 })</code></pre>

<blockquote><strong>Note:</strong> Custom ASCII logos bypass this automatic coloring and use their embedded ANSI codes instead.</blockquote>

<h3>Text/ASCII Logos</h3>

<p>
  Create a text file (e.g., <code>logo.txt</code>). You can use ANSI escape codes for colors in this file.
</p>

<pre><code class="language-jsonc">{
    // You can use tilde (~) for home directory
    &quot;logo_path&quot;: &quot;~/.config/xfetch/logos/arch.txt&quot;,
    // ...
}</code></pre>

<h3>ASCII Logo Options</h3>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>logo_color</code></td><td>string</td><td>none</td>
      <td>Color applied to the ASCII logo. Accepts names (<code>&quot;Cyan&quot;</code>), 256-color indexes (<code>&quot;196&quot;</code>) and hex RGB (<code>&quot;#FF0000&quot;</code>). Also applies to animated logos; lines that already contain ANSI codes are left untouched.</td>
    </tr>
    <tr>
      <td><code>logo_padding</code></td><td>number</td><td>0</td>
      <td>Leading spaces added before the logo (and its frames when animated).</td>
    </tr>
    <tr>
      <td><code>logo_type</code></td><td>string</td><td><code>&quot;auto&quot;</code></td>
      <td><code>&quot;auto&quot;</code> detects by file extension, <code>&quot;ascii&quot;</code> forces text rendering, <code>&quot;image&quot;</code> forces image rendering.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;ascii&quot;: &quot;~/.config/xfetch/logos/arch.txt&quot;,
    &quot;logo_color&quot;: &quot;#00FF87&quot;,
    &quot;logo_padding&quot;: 2
}</code></pre>

<h3>Images</h3>

<p>
  xfetch displays PNG and JPEG logos through the native Kitty graphics protocol, and falls back to half-block rendering in terminals without graphics support (including tmux, zellij and screen). SVG and Sixel are not supported.
</p>

<pre><code class="language-jsonc">{
    &quot;logo_path&quot;: &quot;/path/to/logo.png&quot;,
    // ...
}</code></pre>

<h4>Image Logo Options</h4>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>logo_width</code></td><td>number</td><td>auto (28% of terminal width, clamped 12-42)</td>
      <td>Explicit image width in terminal columns.</td>
    </tr>
    <tr>
      <td><code>logo_height</code></td><td>number</td><td>auto</td>
      <td>Explicit image height in terminal rows.</td>
    </tr>
    <tr>
      <td><code>logo_gap</code></td><td>number</td><td>12</td>
      <td>Gap (in columns) between the logo and the module text.</td>
    </tr>
    <tr>
      <td><code>logo_kitty</code></td><td>boolean</td><td><code>true</code></td>
      <td>Use the native Kitty graphics protocol when running inside Kitty; set to <code>false</code> to fall back to half-block rendering.</td>
    </tr>
    <tr>
      <td><code>logo_kitty_transfer</code></td><td>string</td><td><code>&quot;inline&quot;</code></td>
      <td>How Kitty receives the pixels: <code>&quot;inline&quot;</code> embeds them in the graphics escape; <code>&quot;file&quot;</code> writes them to a temporary file that Kitty reads and deletes. <code>&quot;file&quot;</code> falls back to inline on failure and is ignored outside Kitty.</td>
    </tr>
  </tbody>
</table>

<p>
  <code>logo_kitty_transfer</code> only applies to the native Kitty path. With
  <code>&quot;inline&quot;</code> (the default) the pixels travel base64-encoded
  inside the escape sequence, with no filesystem access. With
  <code>&quot;file&quot;</code> the same raw RGBA pixels are written to a unique
  temporary file and only its path is sent; Kitty reads the file and deletes it
  after rendering. This reduces the data written to the terminal for large
  logos. Files are created in the system temporary directory with owner-only
  permissions; Kitty deletes them after reading, and stale leftovers are pruned
  on later runs. If the file cannot be created or written, xfetch falls back to
  <code>&quot;inline&quot;</code> automatically, so the image is still rendered.
</p>

<pre><code class="language-jsonc">{
    &quot;logo_path&quot;: &quot;~/.config/xfetch/logos/logo.png&quot;,
    &quot;logo_kitty_transfer&quot;: &quot;file&quot;
}</code></pre>

<h2>Logo Animation (Plugin)</h2>

<p>
  xfetch can animate the ASCII logo via an external plugin. The animation runs only on TTY terminals and only for ASCII logos (not images).
</p>

<pre><code class="language-jsonc">{
    &quot;logo_animation&quot;: {
        &quot;plugin&quot;: &quot;animate-logo&quot;,
        &quot;style&quot;: &quot;frame&quot;,
        &quot;fps&quot;: 6,
        &quot;duration_ms&quot;: 8000,
        &quot;loop&quot;: true,
        &quot;frames_path&quot;: &quot;~/.config/xfetch/logos/fox.txt&quot;
    }
}</code></pre>

<table>
  <thead>
    <tr><th>Field</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr><td><code>plugin</code></td><td>Plugin short name or full path to the executable.</td></tr>
    <tr><td><code>style</code></td><td>Animation style: <code>sweep</code> (default), <code>wave</code>, <code>rainbow</code>, <code>sparkle</code>, <code>breathing</code>, <code>frame</code>, or <code>none</code>.</td></tr>
    <tr><td><code>fps</code></td><td>Frames per second (speed of the animation).</td></tr>
    <tr><td><code>duration_ms</code></td><td>Total animation duration in milliseconds. Only honored outside daemon mode.</td></tr>
    <tr><td><code>loop</code></td><td>Loop the animation (<code>true</code>/<code>false</code>). Only honored outside daemon mode.</td></tr>
    <tr><td><code>frames_path</code></td><td>Frame source for the <code>frame</code> style: a single file with frames separated by a line containing <code>===</code>, or an array of files (one per frame).</td></tr>
  </tbody>
</table>

<blockquote>
  <strong>Note:</strong> With <code>"daemon": true</code> the animation runs as an infinite loop pinned at the top of the terminal, and <code>duration_ms</code>/<code>loop</code> are ignored. To play a finite animation that stops on its own, leave daemon mode off. See <a href="DAEMON.md">DAEMON.md</a>.
</blockquote>

<p>
  For plugin installation and the protocol details, see <a href="PLUGINS.md">PLUGINS.md</a>.
</p>

<h2>Daemon Mode</h2>

<p>
  Daemon mode pins an animated fetch at the top of the terminal and keeps looping it in the background without blocking the shell prompt.
</p>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>daemon</code></td><td>boolean</td><td><code>false</code></td>
      <td>Enable daemon mode. Equivalent to the <code>--daemon</code> CLI flag (the CLI flag overrides the config value).</td>
    </tr>
    <tr>
      <td><code>daemon_min_rows</code></td><td>number</td><td>6</td>
      <td>Minimum number of terminal rows left free below the pinned block for command output.</td>
    </tr>
  </tbody>
</table>

<p>
  Full reference, usage and troubleshooting: see <a href="DAEMON.md">DAEMON.md</a>.
</p>

<h3>Live Stats Daemon</h3>

<p>
  <code>daemon_live</code> pins the fetch block at the top of the terminal and
  re-probes a lightweight module subset every <code>daemon_live_refresh</code> seconds
  (cpu, memory, battery, datetime, ...), so the pinned fetch stays live. Activation is
  config-only; disable it from the terminal with <code>--no-daemon-live</code> and stop
  it with <code>--daemon-live-stop</code>. The animated-logo daemon is unaffected.
</p>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>daemon_live</code></td><td>boolean</td><td><code>false</code></td>
      <td>Enable the live stats daemon.</td>
    </tr>
    <tr>
      <td><code>daemon_live_refresh</code></td><td>number</td><td>per-platform</td>
      <td>Seconds between refreshes (Linux 2, macOS 3, Windows 5).</td>
    </tr>
    <tr>
      <td><code>daemon_live_modules</code></td><td>array</td><td>per-platform</td>
      <td>Modules shown/refreshed; defaults to the platform's live set from <code>platform/&lt;os&gt;/live.rs</code>.</td>
    </tr>
    <tr>
      <td><code>daemon_live_reload</code></td><td>boolean</td><td><code>false</code></td>
      <td>Hot reload: watches the config (and active theme) and re-applies changes without restarting. Equivalent CLI flag: <code>--daemon-live-reload</code>.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    "daemon_live": true,
    "daemon_live_refresh": 2,
    "daemon_live_reload": true,
    "daemon_live_modules": ["cpu", "memory", "battery", "datetime"]
}</code></pre>

<p>
  Full reference: see the Live Stats Daemon section in <a href="DAEMON.md">DAEMON.md</a>.
</p>

<h2>Config Providers (Extensions)</h2>

<p>
  Extensions run at config load time and can modify or replace the effective config. They are declared with <code>config_providers</code>:
</p>

<pre><code class="language-jsonc">{
    &quot;config_providers&quot;: [
        {
            &quot;extension&quot;: &quot;config-roulette&quot;,
            &quot;args&quot;: {
                &quot;routes&quot;: &quot;~/.config/xfetch/routes.json&quot;,
                &quot;strategy&quot;: &quot;random&quot;
            }
        }
    ]
}</code></pre>

<p>
  Full reference: see <a href="EXTENSIONS.md">EXTENSIONS.md</a>.
</p>

<h2>Info Plugins</h2>

<p>
  Plugins can contribute extra module lines. They are declared with <code>info_plugins</code>, each with a <code>plugin</code> name/path and optional <code>args</code>:
</p>

<pre><code class="language-jsonc">{
    &quot;info_plugins&quot;: [
        {
            &quot;plugin&quot;: &quot;weather&quot;,
            &quot;args&quot;: { &quot;city&quot;: &quot;Madrid&quot; }
        }
    ]
}</code></pre>

<h2>Layers</h2>

<p>
  <strong>Layers</strong> are complete features installed as
  <code>xfetch-layer-&lt;name&gt;</code> and invoked directly as
  <code>xfetch &lt;name&gt; [args...]</code>. The <code>layers</code> list
  enables their fetch hooks; installing a layer is enough to use its commands.
</p>

<pre><code class="language-jsonc">{
    "layers": [
        {
            "layer": "demo",
            "hooks": ["pre_fetch", "post_render"],
            "args": { "mode": "compact" },
            "timeout_secs": 10
        }
    ]
}</code></pre>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>layer</code></td><td>string</td><td>—</td>
      <td>Installed layer name (binary <code>xfetch-layer-&lt;name&gt;</code>).</td>
    </tr>
    <tr>
      <td><code>hooks</code></td><td>array</td><td><code>[]</code></td>
      <td>Enabled hooks: <code>pre_fetch</code> (replace the resolved config) and <code>post_render</code> (replace the content lines).</td>
    </tr>
    <tr>
      <td><code>args</code></td><td>object</td><td>none</td>
      <td>Free-form arguments passed to each hook.</td>
    </tr>
    <tr>
      <td><code>timeout_secs</code></td><td>number</td><td>30</td>
      <td>Native layer safety cap; <code>0</code> disables it. Wasm layers use the manifest limit.</td>
    </tr>
  </tbody>
</table>

<p>
  Full reference: see <a href="LAYERS.md">LAYERS.md</a>.
</p>

<h2>Effects (Intro Animations)</h2>

<p>
  <strong>Effects</strong> animate the way the info appears when xfetch starts. The core renders the module lines, hands them to an effect binary, and plays the returned frames before settling on the final content — e.g. a &quot;decrypt&quot; intro that unscrambles each line.
</p>

<p>
  Effects are <strong>opt-in</strong>: nothing happens when the effect binary is not installed, and the fetch renders normally. Multiple effects can be chained — they play in sequence.
</p>

<pre><code class="language-jsonc">{
    &quot;effects&quot;: [
        { &quot;plugin&quot;: &quot;glitch&quot;, &quot;duration_ms&quot;: 700, &quot;fps&quot;: 30 },
        { &quot;plugin&quot;: &quot;decrypt&quot;, &quot;duration_ms&quot;: 1500, &quot;fps&quot;: 30 }
    ]
}</code></pre>

<p><strong>Installation:</strong> drop the effect binary (<code>xfetch-effect-&lt;name&gt;</code>) in <code>~/.config/xfetch/effects/</code> (or anywhere in PATH). Effect implementations are collected in the <code>xfetch-cli/effects</code> repository.</p>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>plugin</code></td><td>string</td><td>—</td>
      <td>Effect name (binary <code>xfetch-effect-&lt;name&gt;</code>).</td>
    </tr>
    <tr>
      <td><code>style</code></td><td>string</td><td>none</td>
      <td>Effect-specific style selector, passed to the effect.</td>
    </tr>
    <tr>
      <td><code>duration_ms</code></td><td>number</td><td>effect default</td>
      <td>Total animation length in milliseconds.</td>
    </tr>
    <tr>
      <td><code>fps</code></td><td>number</td><td>effect default</td>
      <td>Frames per second.</td>
    </tr>
    <tr>
      <td><code>args</code></td><td>object</td><td>none</td>
      <td>Free-form parameters passed to the effect.</td>
    </tr>
    <tr>
      <td><code>timeout_secs</code></td><td>number</td><td>30</td>
      <td>Safety net: kills the effect process if it runs longer. Unset uses the 30 s default; <code>0</code> disables the cap.</td>
    </tr>
  </tbody>
</table>

<p>
  The effect protocol lives in <code>xfetch-effect-api</code> (<code>xfetch-cli/api</code>). Effect implementations are collected in <a href="https://github.com/xfetch-cli/effects">xfetch-cli/effects</a>; install them with <code>xfetch effects install &lt;name&gt;</code>. See <a href="EFFECTS.md">EFFECTS.md</a>.
</p>

<h2>Palette Style</h2>

<p>
  The <code>palette</code> module can render in different styles via <code>palette_style</code>:
</p>

<ul>
  <li><code>squares</code> (default)</li>
  <li><code>circles</code></li>
  <li><code>triangles</code></li>
  <li><code>lines</code></li>
</ul>

<pre><code class="language-jsonc">{
    &quot;palette_style&quot;: &quot;circles&quot;
}</code></pre>

<h2>Privacy &amp; Cache</h2>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>disable_ip_fetching</code></td><td>boolean</td>
      <td>Skip the network request for the <code>public_ip</code> module.</td>
    </tr>
    <tr>
      <td><code>share_hide</code></td><td>array of strings</td>
      <td>Extra module keys hidden by <code>xfetch --share</code>. The identifying modules are always hidden. Hiding <code>packages</code> also hides <code>packages:&lt;manager&gt;</code>, and hiding <code>plugin</code> hides every plugin key.</td>
    </tr>
    <tr>
      <td><code>disable_cache</code></td><td>boolean</td>
      <td>Disable the on-disk cache used for slow probes (e.g. package counts).</td>
    </tr>
    <tr>
      <td><code>os_wsl_style</code></td><td>string</td>
      <td>WSL OS presentation (Linux only): <code>off</code> (plain name), <code>minimal</code> (appends <code>(WSL)</code>), <code>full</code> (appends WSL version and WSLg). Default: <code>minimal</code>.</td>
    </tr>
  </tbody>
</table>

<p>
  <code>share_hide</code> adds modules to the share-mode privacy filter. It
  does not replace the built-in hidden list. Use
  <code>xfetch --list-modules</code> to list valid module keys.
</p>

<pre><code class="language-jsonc">{
    &quot;share_hide&quot;: [&quot;disk&quot;, &quot;battery&quot;]
}</code></pre>

<h2>Layouts</h2>

<h3>Default Layout</h3>

<p>
  The standard &quot;side-by-side&quot; fetch layout.
</p>

<pre><code class="language-jsonc">{
    &quot;layout&quot;: null // or omit this field
}</code></pre>

<h3>Pac-Man Layout</h3>

<p>
  A boxed layout with a custom header and footer, inspired by Pac-Man.
</p>

<pre><code class="language-jsonc">{
    &quot;layout&quot;: &quot;pacman&quot;,
    // Icons displayed in the top border
    &quot;header_icons&quot;: [&quot;ᗧ&quot;, &quot;●&quot;, &quot;●&quot;, &quot;●&quot;],
    // Text displayed in the bottom border
    &quot;footer_text&quot;: &quot;GAME OVER&quot;
}</code></pre>

<h2>Icons and Emojis</h2>

<p>
  You can customize the icon displayed next to each module. You can use standard Emojis or Nerd Fonts.
</p>

<pre><code class="language-jsonc">{
    &quot;icons&quot;: {
        &quot;os&quot;: &quot;&quot;,      // Arch Linux icon (Nerd Font)
        &quot;cpu&quot;: &quot;󰧑&quot;,    // Brain icon (Nerd Font)
        &quot;memory&quot;: &quot;RAM:&quot; // Plain text
    }
}</code></pre>

<h2>Colors</h2>

<p>
  You can set the color for the icon/label of each module.
</p>

<p><strong>Available Colors:</strong></p>

<ul>
  <li><code>Black</code></li>
  <li><code>Red</code></li>
  <li><code>Green</code></li>
  <li><code>Yellow</code></li>
  <li><code>Blue</code></li>
  <li><code>Magenta</code></li>
  <li><code>Cyan</code></li>
  <li><code>White</code></li>
  <li><code>Grey</code> (or <code>Gray</code>)</li>
  <li><code>DarkGrey</code> (or <code>DarkGray</code>)</li>
  <li><code>DarkRed</code></li>
  <li><code>DarkGreen</code></li>
  <li><code>DarkYellow</code></li>
  <li><code>DarkBlue</code></li>
  <li><code>DarkMagenta</code></li>
  <li><code>DarkCyan</code></li>
</ul>

<p>
  Color names are case-insensitive. The <code>colors</code> map also accepts
  256-color indexes (for example <code>&quot;196&quot;</code>) and hex RGB
  (for example <code>&quot;#FF8800&quot;</code>), the same formats as
  <code>logo_color</code>. Unrecognized values fall back to white and print a
  one-time warning.
</p>

<pre><code class="language-jsonc">{
    &quot;colors&quot;: {
        &quot;os&quot;: &quot;Cyan&quot;,
        &quot;cpu&quot;: &quot;#FF8800&quot;,
        &quot;memory&quot;: &quot;196&quot;
    }
}</code></pre>

<h2>Keys (Labels)</h2>

<p>
  By default xfetch renders each module as <code>icon value</code>. To display the module label as well, enable <code>show_keys</code>; use <code>key_width</code> to pad the labels to a fixed column count so values align vertically. To rename or hide keys per module and to rewrite values with templates, see <a href="submodules_configuration.md">SUBMODULES_CONFIGURATION.md</a>.
</p>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>show_keys</code></td><td>boolean</td><td><code>false</code></td>
      <td>Render <code>key: value</code> in the icon-style layouts (classic, section, compact, custom-x, box variants).</td>
    </tr>
    <tr>
      <td><code>key_width</code></td><td>number</td><td>auto</td>
      <td>Pad the key to this many columns before the <code>:</code> separator. Applies wherever keys are shown, including <code>section</code> and <code>minimal</code>.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;show_keys&quot;: true,
    &quot;key_width&quot;: 12
}</code></pre>

<h2>Renaming Keys: <code>labels</code></h2>

<p>
  The <code>labels</code> map renames the key shown for any module, in every layout (classic and variants, compact, minimal, section, section-box, tree, custom-x). An empty string hides the key — the row shows <code>icon value</code> only. Modules without an entry keep their name.
</p>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>labels</code></td><td>object</td><td><code>{}</code></td>
      <td>Per-module key labels: <code>&quot;cpu&quot;: &quot;procesador&quot;</code> renames the row key; <code>&quot;cpu&quot;: &quot;&quot;</code> hides it. Colors keep using the raw module key.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;labels&quot;: {
        &quot;cpu&quot;: &quot;procesador&quot;,
        &quot;gpu&quot;: &quot;&quot;
    }
}</code></pre>

<h2>Value Templates: <code>formats</code></h2>

<p>
  The <code>formats</code> map replaces a module's value with a template. Placeholders <code>{field}</code> are substituted with the module's fields; unknown placeholders render empty, and <code>{{</code> / <code>}}</code> escape literal braces. Modules without an entry keep their default output.
</p>

<table>
  <thead>
    <tr><th>Module</th><th>Fields</th><th>Example</th></tr>
  </thead>
  <tbody>
    <tr>
      <td>every module</td>
      <td><code>{value}</code> (current output), <code>{key}</code> (module name)</td>
      <td><code>&quot;os&quot;: &quot;Sistema: {value}&quot;</code></td>
    </tr>
    <tr>
      <td><code>cpu</code></td>
      <td><code>{brand}</code> (raw), <code>{model}</code> (cleaned), <code>{cores}</code>, <code>{freq}</code></td>
      <td><code>&quot;cpu&quot;: &quot;{model} · {cores} núcleos · {freq}&quot;</code></td>
    </tr>
    <tr>
      <td><code>gpu</code></td>
      <td><code>{name}</code>, <code>{vendor}</code>, <code>{model}</code>, <code>{vram}</code></td>
      <td><code>&quot;gpu&quot;: &quot;{vendor} {model}&quot;</code></td>
    </tr>
  </tbody>
</table>

<p>
  For example, <code>Intel(R) Core(TM) i5-7400 CPU @ 3.00GHz (4) @ 3.00 GHz</code> becomes <code>Intel Core i5-7400</code> with <code>{model}</code>, and <code>NVIDIA GeForce GTX 1060 6GB</code> becomes <code>NVIDIA GTX 1060</code> with <code>{vendor} {model}</code>.
</p>

<pre><code class="language-jsonc">{
    &quot;formats&quot;: {
        &quot;cpu&quot;: &quot;{model} ({cores}) @ {freq}&quot;,
        &quot;gpu&quot;: &quot;{vendor} {model}&quot;
    }
}</code></pre>

<h2>Full Example</h2>

<pre><code class="language-jsonc">{
    &quot;ascii&quot;: &quot;~/.config/xfetch/logos/ghost.txt&quot;,
    &quot;logo_gap&quot;: 8,
    &quot;logo_color&quot;: &quot;Cyan&quot;,
    &quot;show_keys&quot;: true,
    &quot;key_width&quot;: 12,
    &quot;theme&quot;: &quot;berlin&quot;,
    &quot;layout&quot;: &quot;pacman&quot;,
    &quot;header_icons&quot;: [&quot;ᗧ&quot;, &quot;ᗣ&quot;, &quot;ᗣ&quot;],
    &quot;footer_text&quot;: &quot;xfetch&quot;,
    &quot;palette_style&quot;: &quot;circles&quot;,
    &quot;logo_animation&quot;: {
        &quot;plugin&quot;: &quot;animate-logo&quot;,
        &quot;style&quot;: &quot;sweep&quot;,
        &quot;fps&quot;: 12,
        &quot;duration_ms&quot;: 1200,
        &quot;loop&quot;: false
    },
    &quot;modules&quot;: [
        &quot;os&quot;,
        &quot;kernel&quot;,
        &quot;cpu&quot;,
        &quot;memory&quot;,
        &quot;palette&quot;
    ],
    &quot;show_colors&quot;: true,
    &quot;icons&quot;: {
        &quot;os&quot;: &quot;&quot;,
        &quot;cpu&quot;: &quot;&quot;,
        &quot;memory&quot;: &quot;&quot;
    },
    &quot;colors&quot;: {
        &quot;os&quot;: &quot;Blue&quot;,
        &quot;cpu&quot;: &quot;Red&quot;,
        &quot;memory&quot;: &quot;Yellow&quot;
    }
}</code></pre>
