<h1>Desinstalación de xfetch</h1>

<p>
  ¡Lamentamos que se vaya! Si encontró algún problema, no dude en abrir un issue en nuestro repositorio de GitHub.
</p>

<h2>Desinstalación rápida</h2>

<p>
  Puede desinstalar xfetch ejecutando el siguiente comando en su terminal:
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.sh | bash</code></pre>

<p>
  El desinstalador elimina el binario y las entradas de PATH añadidas por el instalador, y conserva
  su configuración. Para eliminar también todos los archivos de configuración y los datos, añada <code>--purge</code>:
</p>

<pre><code class="language-bash">curl -fsSL https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.sh | bash -s -- --purge</code></pre>

<p>
  Si instaló en una ubicación personalizada, pase las mismas opciones que usó durante la instalación:
</p>

<pre><code class="language-bash">bash uninstall.sh --prefix /usr/local --config-dir /etc/xfetch --purge</code></pre>

<h2>Desinstalación manual</h2>

<p>
  Si prefiere desinstalar manualmente, puede eliminar los siguientes archivos y directorios:
</p>

<ol>
  <li>
    <strong>Binario</strong>: elimine el ejecutable.
    <pre><code class="language-bash">rm ~/.local/bin/xfetch</code></pre>
  </li>
  <li>
    <strong>Configuración</strong>: elimine el directorio de configuración.
    <pre><code class="language-bash">rm -rf ~/.config/xfetch</code></pre>
  </li>
  <li>
    <strong>Configuración del shell</strong>: abra su archivo de configuración del shell (<code>~/.bashrc</code>, <code>~/.zshrc</code> o <code>~/.bash_profile</code>) y elimine las líneas añadidas por el instalador:
    <pre><code class="language-bash"># ruta de xfetch
export PATH="$HOME/.local/bin:$PATH"</code></pre>
  </li>
</ol>

<h2>Windows</h2>

<p>
  Si instaló con <code>install.ps1</code>, ejecute el desinstalador en PowerShell:
</p>

<pre><code class="language-powershell">irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.ps1 | iex</code></pre>

<p>
  Añada <code>-Purge</code> para eliminar también el directorio de configuración (<code>%APPDATA%\xfetch</code>):
</p>

<pre><code class="language-powershell">irm https://raw.githubusercontent.com/xfetch-cli/xfetch/main/uninstall.ps1 | iex -Args "-Purge"</code></pre>

<p>
  Si instaló con winget, desinstale mediante winget en su lugar:
</p>

<pre><code class="language-powershell">winget uninstall xfetch</code></pre>
