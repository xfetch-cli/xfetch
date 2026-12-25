<h1>xfetch Layouts</h1>

<p>
  This document explains how to configure and customize layouts in <code>xfetch</code>.
</p>

<h2>Built-in Layouts</h2>

<p>Run <code>xfetch --list-layouts</code> to print every accepted layout name.</p>

<h3>1. Default Layout (Classic)</h3>

<p>
  The default layout displays the logo (ASCII or image) on the left and the system information modules on the right.
</p>

<p><strong>Configuration:</strong></p>
<p>
  To use this layout, simply omit the <code>layout</code> key in your config or set it to <code>null</code>.
</p>

<pre><code class="language-jsonc">{
    "layout": null,
    // ...
}</code></pre>

<h3>2. Side Block Layout</h3>

<p>
  A structured layout where keys and values are displayed in two separate side-by-side boxes.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "side-block"
}</code></pre>

<p><strong>Appearance:</strong></p>

<pre><code>╭──────────╮ ╭──────────────────────╮
│ User     │ │ jan.rex              │
│ Host     │ │ DIO-LAPTOP           │
╰──────────╯ ╰──────────────────────╯</code></pre>

<h3>3. Tree Layout</h3>

<p>
  Displays modules in a hierarchical tree structure. This layout supports grouping modules.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "tree",
    "modules": [
        {
            "type": "group",
            "title": "OS",
            "modules": ["os", "kernel", "packages"]
        },
        {
            "type": "group",
            "title": "PC",
            "modules": ["cpu", "gpu", "memory"]
        }
    ]
}</code></pre>

<p><strong>Appearance:</strong></p>

<pre><code> OS
├── os Arch Linux
├── kernel 6.6.1
└── packages 1200 (pacman)
 PC
├── cpu AMD Ryzen 9
└── memory 16 GiB</code></pre>

<h3>4. Section Layout</h3>

<p>
  Displays modules in groups with clear section headers.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "section",
    "modules": [
        {
            "type": "group",
            "title": "Hardware",
            "modules": ["cpu", "gpu", "memory"]
        },
        {
            "type": "group",
            "title": "Software",
            "modules": ["os", "shell"]
        }
    ]
}</code></pre>

<p><strong>Appearance:</strong></p>

<pre><code>────── Hardware ──────
│ cpu: AMD Ryzen 9
│ memory: 16 GiB

────── Software ──────
│ os: Arch Linux</code></pre>

<h3>5. Pac-Man Layout</h3>

<p>
  A boxed layout inspired by the Pac-Man game interface.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "pacman",
    "header_icons": ["ᗧ", "●", "●", "●", "●"], // Icons for top border
    "footer_text": "GAME OVER"                 // Text for bottom border
}</code></pre>

<h3>6. Box Layout</h3>

<p>
  Displays the system information enclosed in a simple box with rounded corners.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "box"
}</code></pre>

<h3>7. Line Layout</h3>

<p>
  Displays system information with a horizontal separator line after every 3 modules.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "line"
}</code></pre>

<h3>8. Dots Layout</h3>

<p>
  Similar to the Line layout, but uses dots as separators.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "dots"
}</code></pre>

<h3>9. Bottom Line Layout</h3>

<p>
  A minimal layout that adds a single horizontal line at the very bottom of the information list.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "bottom_line"
}</code></pre>

<h2>10. Section-Box Layout</h2>

<p>
  Like <code>section</code>, but every group is drawn as its own box with a
  title embedded in the top border. Nested groups render as boxes inside boxes.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "section-box",
    "modules": [
        { "type": "group", "title": "Hardware", "modules": ["cpu", "gpu"] },
        { "type": "group", "title": "Software", "modules": ["os", "shell"] }
    ]
}</code></pre>

<p><strong>Appearance:</strong></p>

<pre><code>╭─ Hardware ────────────╮
│  Apple M4           │
│ 󰍹 Apple M4           │
╰───────────────────────╯

╭─ Software ────────────╮
│  Darwin 26.5.2       │
╰───────────────────────╯</code></pre>

<h2>11. Custom-X Layout</h2>

<p>
  The most flexible layout: every border line is a literal template written in
  the <code>custom_x</code> config object, with <code>{fill}</code> and
  <code>{title}</code> placeholders, configurable width, internal dividers and
  per-module boxes. See <a href="CUSTOM_X.md">CUSTOM_X.md</a> for the full
  reference.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "custom-x",
    "custom_x": {
        "top": "╔═══════ XFETCH ═══════{fill}╗",
        "bottom": "╚══════════════════════{fill}╝",
        "left": "║",
        "right": "║",
        "fill": "═",
        "padding": 1,
        "width": "full",
        "group_title": "╭─── {title} ───{fill}╮"
    },
    "modules": [
        { "type": "group", "title": "Hardware", "modules": ["cpu", "gpu"] }
    ]
}</code></pre>

<h2>12. Compact Layout</h2>

<p>
  Icon-to-value layout without row keys: every module renders as
  <code>icon value</code> on a single line. Use <code>show_keys</code> or the
  <code>labels</code> map in other layouts when you need the keys back.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "compact"
}</code></pre>

<p><strong>Appearance:</strong></p>

<pre><code> Arch Linux x86_64
 6.6.87.2-arch1-1
 16 GiB / 32 GiB (50%)</code></pre>

<h2>13. Minimal Layout</h2>

<p>
  Plain text output with no logo, borders or icons: one <code>key: value</code>
  line per module (a module whose <code>labels</code> entry is empty prints
  only its value). <code>key_width</code> still pads the keys so the values
  align, and group titles render as <code>-- Title --</code> separators.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "minimal",
    "key_width": 10
}</code></pre>

<p><strong>Appearance:</strong></p>

<pre><code>os:        Arch Linux x86_64
kernel:    6.6.87.2-arch1-1
memory:    16 GiB / 32 GiB (50%)</code></pre>

<h2>14. Horizontal Layout</h2>

<p>
  Stacks the logo above the module list instead of side by side. The content
  is rendered exactly like the classic layout; only the placement changes.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "horizontal"
}</code></pre>

<h2>15. Bottom Layout</h2>

<p>
  Like <code>horizontal</code>, but the logo is printed below the module list
  (useful when the terminal scrolls the fetch out of view).
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "bottom"
}</code></pre>

<h2>16. Right Layout</h2>

<p>
  Mirrors the classic layout: the info column is on the left and the logo,
  ASCII or image, is on the right.
</p>

<p><strong>Configuration:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "right",
    "logo_path": "~/.config/xfetch/logo.png",
    "logo_width": 24
}</code></pre>

<h2>Module Grouping</h2>

<p>
  For <code>tree</code> and <code>section</code> layouts, you can define groups in the <code>modules</code> list:
</p>

<pre><code class="language-jsonc">"modules": [
    // Simple module
    "uptime",
    
    // Group
    {
        "type": "group",
        "title": "Group Title",
        "modules": [
            "os",
            "kernel"
            // You can nest groups too!
        ]
    }
]</code></pre>

<h2>Available Modules</h2>

<p>
  Run <code>xfetch --list-modules</code> for the authoritative registry. The
  extended keys are opt-in and may return <code>N/A</code> where the platform
  or hardware does not expose the data.
</p>

<ul>
  <li><code>os</code>, <code>kernel</code>, <code>hostname</code>/<code>host</code>,
    <code>user</code>, <code>datetime</code>, <code>uptime</code>,
    <code>shell</code>, <code>terminal</code>, <code>wm</code></li>
  <li><code>packages</code> and <code>packages:&lt;manager&gt;</code></li>
  <li><code>cpu</code>, <code>cpu:temp</code>, <code>cpu:power</code>,
    <code>cpu:vendor</code>, <code>cpu:microcode</code>,
    <code>cpu:topology</code>, <code>cpu:caches</code></li>
  <li><code>gpu</code>, <code>memory</code>, <code>swap</code></li>
  <li><code>disk</code>, <code>disk:health</code>, <code>disk:io</code>,
    <code>disk:inodes</code>, <code>disk:partitions</code>,
    <code>disk:devices</code></li>
  <li><code>power_supplies</code>, <code>sensors</code>, <code>firmware</code>,
    <code>memory:hardware</code>, <code>pci</code>, <code>displays</code>,
    <code>battery</code></li>
  <li><code>virtualization</code>, <code>cgroup</code></li>
  <li><code>local_ip</code>, <code>local_ip:v6</code>, <code>public_ip</code>,
    <code>interfaces</code>, <code>interfaces:link</code>,
    <code>neighbors</code>, <code>dns</code>, <code>wifi</code></li>
  <li><code>palette</code>, <code>header</code>, <code>sep</code>,
    <code>plugin:&lt;name&gt;</code> and group entries</li>
</ul>

<h2>Icons</h2>

<p>
  We recommend using <a href="https://www.nerdfonts.com/">Nerd Fonts</a> for icons to ensure they render correctly. You can customize icons in the <code>icons</code> section of your config file.
</p>

<pre><code class="language-jsonc">"icons": {
    "os": "",
    "cpu": "",
    // ...
}</code></pre>
