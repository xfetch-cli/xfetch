# Windows benchmark flow for xfetch (mirrors docs/en/guides/BENCHMARKS.md).
#
# Measures, on a Windows host:
#   1. xfetch vs fastfetch across the JSON and human workloads
#   2. Per-probe latency (one module per process)
#   3. Default human output of every fetch tool found on PATH
#   4. Binary footprint (release exe size and Cargo.lock crate counts)
#
# The output is Markdown on stdout; pass -OutFile to also save it. Timings come
# from a small inline C# harness (CreateProcessW + K32GetProcessMemoryInfo) so
# process startup, wall time and peak working set are measured accurately
# without shell overhead. fastfetch is required for the comparison tables:
#   winget install --id Fastfetch-cli.Fastfetch --exact
# Optional fetch tools are picked up from PATH when installed via winget.

[CmdletBinding()]
param(
    [string]$Xfetch = "",
    [string]$Fastfetch = "",
    [int]$Runs = 30,
    [int]$Warmups = 3,
    [int]$ToolRuns = 10,
    [int]$ToolWarmups = 2,
    [int]$NoCacheRuns = 3,
    [string]$OutFile = "",
    [switch]$SkipTools,
    [switch]$KeepTemp
)

$ErrorActionPreference = 'Stop'
$Inv = [Globalization.CultureInfo]::InvariantCulture
$Utf8NoBom = New-Object System.Text.UTF8Encoding($false)
$script:Output = New-Object System.Collections.Generic.List[string]

function Add-Line([string]$Text) {
    $script:Output.Add($Text)
    Write-Output $Text
}

function F2($Value) { $Value.ToString('0.00', $Inv) }
function F1($Value) { $Value.ToString('0.0', $Inv) }

# Refresh PATH with Machine + User entries so winget-installed tools resolve
# even in a shell that started before the installation.
$env:Path = @(
    [Environment]::GetEnvironmentVariable('Path', 'Machine'),
    [Environment]::GetEnvironmentVariable('Path', 'User'),
    $env:Path
) -join ';'

$benchCode = @'
using System;
using System.Diagnostics;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Text;

public static class BenchRunner
{
    [StructLayout(LayoutKind.Sequential)]
    struct SECURITY_ATTRIBUTES
    {
        public int nLength;
        public IntPtr lpSecurityDescriptor;
        public int bInheritHandle;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct STARTUPINFOW
    {
        public int cb;
        public IntPtr lpReserved;
        public IntPtr lpDesktop;
        public IntPtr lpTitle;
        public int dwX;
        public int dwY;
        public int dwXSize;
        public int dwYSize;
        public int dwXCountChars;
        public int dwYCountChars;
        public int dwFillAttribute;
        public int dwFlags;
        public short wShowWindow;
        public short cbReserved2;
        public IntPtr lpReserved2;
        public IntPtr hStdInput;
        public IntPtr hStdOutput;
        public IntPtr hStdError;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct PROCESS_INFORMATION
    {
        public IntPtr hProcess;
        public IntPtr hThread;
        public int dwProcessId;
        public int dwThreadId;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct PROCESS_MEMORY_COUNTERS_EX
    {
        public uint cb;
        public uint PageFaultCount;
        public UIntPtr PeakWorkingSetSize;
        public UIntPtr WorkingSetSize;
        public UIntPtr QuotaPeakPagedPoolUsage;
        public UIntPtr QuotaPagedPoolUsage;
        public UIntPtr QuotaPeakNonPagedPoolUsage;
        public UIntPtr QuotaNonPagedPoolUsage;
        public UIntPtr PagefileUsage;
        public UIntPtr PeakPagefileUsage;
        public UIntPtr PrivateUsage;
    }

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern IntPtr CreateFileW(string name, uint access, uint share, ref SECURITY_ATTRIBUTES sa, uint disposition, uint flags, IntPtr template);

    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern bool CreateProcessW(string app, StringBuilder cmd, IntPtr pa, IntPtr ta, bool inherit, uint flags, IntPtr env, string cwd, ref STARTUPINFOW si, out PROCESS_INFORMATION pi);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern uint WaitForSingleObject(IntPtr handle, uint ms);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetExitCodeProcess(IntPtr handle, out uint code);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool CloseHandle(IntPtr handle);

    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool K32GetProcessMemoryInfo(IntPtr process, out PROCESS_MEMORY_COUNTERS_EX counters, uint cb);

    const uint STARTF_USESTDHANDLES = 0x100;
    static readonly IntPtr INVALID_HANDLE_VALUE = new IntPtr(-1);

    static string Quote(string arg)
    {
        if (arg.Length > 0 && arg.IndexOfAny(new char[] { ' ', '\t', '"' }) < 0)
        {
            return arg;
        }
        StringBuilder sb = new StringBuilder();
        sb.Append('"');
        int backslashes = 0;
        foreach (char c in arg)
        {
            if (c == '\\')
            {
                backslashes++;
            }
            else if (c == '"')
            {
                sb.Append('\\', backslashes * 2 + 1);
                sb.Append('"');
                backslashes = 0;
            }
            else
            {
                if (backslashes > 0)
                {
                    sb.Append('\\', backslashes);
                    backslashes = 0;
                }
                sb.Append(c);
            }
        }
        if (backslashes > 0)
        {
            sb.Append('\\', backslashes * 2);
        }
        sb.Append('"');
        return sb.ToString();
    }

    public static string Run(string exe, string[] args)
    {
        SECURITY_ATTRIBUTES sa = new SECURITY_ATTRIBUTES();
        sa.nLength = Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES));
        sa.bInheritHandle = 1;
        IntPtr nul = CreateFileW("NUL", 0xC0000000u, 3u, ref sa, 3u, 0u, IntPtr.Zero);
        if (nul == INVALID_HANDLE_VALUE)
        {
            return "ERR\tnul";
        }
        STARTUPINFOW si = new STARTUPINFOW();
        si.cb = Marshal.SizeOf(typeof(STARTUPINFOW));
        si.dwFlags = (int)STARTF_USESTDHANDLES;
        si.hStdInput = nul;
        si.hStdOutput = nul;
        si.hStdError = nul;
        StringBuilder cmd = new StringBuilder();
        cmd.Append(Quote(exe));
        if (args != null)
        {
            foreach (string a in args)
            {
                cmd.Append(' ');
                cmd.Append(Quote(a));
            }
        }
        PROCESS_INFORMATION pi;
        Stopwatch sw = Stopwatch.StartNew();
        // No CREATE_NO_WINDOW: on Windows 11 it adds ~25 ms per spawn. The
        // standard handles point at NUL, so the child prints nothing.
        bool ok = CreateProcessW(exe, cmd, IntPtr.Zero, IntPtr.Zero, true, 0, IntPtr.Zero, null, ref si, out pi);
        if (!ok)
        {
            int err = Marshal.GetLastWin32Error();
            CloseHandle(nul);
            return "SPAWN_FAIL\t" + err.ToString(CultureInfo.InvariantCulture);
        }
        WaitForSingleObject(pi.hProcess, 0xFFFFFFFFu);
        sw.Stop();
        uint code;
        GetExitCodeProcess(pi.hProcess, out code);
        PROCESS_MEMORY_COUNTERS_EX counters = new PROCESS_MEMORY_COUNTERS_EX();
        counters.cb = (uint)Marshal.SizeOf(typeof(PROCESS_MEMORY_COUNTERS_EX));
        long peak = 0;
        if (K32GetProcessMemoryInfo(pi.hProcess, out counters, counters.cb))
        {
            peak = (long)counters.PeakWorkingSetSize.ToUInt64();
        }
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
        CloseHandle(nul);
        return sw.Elapsed.TotalMilliseconds.ToString("R", CultureInfo.InvariantCulture) + "\t" + peak.ToString(CultureInfo.InvariantCulture) + "\t" + code.ToString(CultureInfo.InvariantCulture);
    }
}
'@
Add-Type -TypeDefinition $benchCode -Language CSharp

function Get-Stats {
    param([double[]]$Samples, [double[]]$RssSamples)
    $sorted = @($Samples | Sort-Object)
    $n = $sorted.Count
    $median = if ($n % 2 -eq 1) { $sorted[[int](($n - 1) / 2)] } else { ($sorted[$n / 2 - 1] + $sorted[$n / 2]) / 2 }
    $mean = ($sorted | Measure-Object -Average).Average
    $p95Index = [Math]::Min($n - 1, [int][Math]::Ceiling(0.95 * $n) - 1)
    $sortedRss = @($RssSamples | Sort-Object)
    [pscustomobject]@{
        Median = $median
        Mean = $mean
        P95 = $sorted[$p95Index]
        Min = $sorted[0]
        Rss = $sortedRss[[int](($sortedRss.Count - 1) / 2)] / 1MB
        N = $n
    }
}

function Measure-Process {
    param([string]$Exe, [string[]]$Arguments, [int]$Warmups, [int]$Runs)
    $samples = New-Object System.Collections.Generic.List[double]
    $rss = New-Object System.Collections.Generic.List[double]
    $total = $Warmups + $Runs
    for ($i = 0; $i -lt $total; $i++) {
        $line = [BenchRunner]::Run($Exe, [string[]]$Arguments)
        $parts = $line -split "`t"
        if ($parts[0] -eq 'ERR') { throw "bench harness could not open the NUL device" }
        if ($parts[0] -eq 'SPAWN_FAIL') {
            Write-Warning ("could not start {0} (win32 error {1})" -f $Exe, $parts[1])
            return $null
        }
        if ($i -ge $Warmups) {
            $samples.Add([double]::Parse($parts[0], $Inv))
            $rss.Add([double]::Parse($parts[1], $Inv))
        }
    }
    return Get-Stats -Samples $samples.ToArray() -RssSamples $rss.ToArray()
}

function Resolve-Tool {
    param([string]$Explicit, [string]$Name, [string]$WingetPattern = "")
    if ($Explicit -and (Test-Path -LiteralPath $Explicit)) {
        return (Resolve-Path -LiteralPath $Explicit).Path
    }
    $cmd = Get-Command $Name -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    if ($WingetPattern) {
        $pkg = Join-Path $env:LOCALAPPDATA ("Microsoft\WinGet\Packages\" + $WingetPattern)
        $found = Get-ChildItem -Path $pkg -Recurse -Filter ($Name + '.exe') -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

function Get-RepoRoot {
    param([string]$XfetchExe)
    $dir = Split-Path -Parent $XfetchExe
    for ($i = 0; $i -lt 4 -and $dir; $i++) {
        if (Test-Path -LiteralPath (Join-Path $dir 'Cargo.lock')) { return $dir }
        $dir = Split-Path -Parent $dir
    }
    return $null
}

# Prefer the checkout's release binary over a PATH-installed xfetch; pass
# -Xfetch <path> to benchmark another binary.
$candidate = Join-Path $PSScriptRoot '..\target\release\xfetch.exe'
if (-not $Xfetch -and (Test-Path -LiteralPath $candidate)) {
    $Xfetch = (Resolve-Path -LiteralPath $candidate).Path
}
if (-not $Xfetch) { $Xfetch = Resolve-Tool -Name 'xfetch' }
if (-not $Xfetch -or -not (Test-Path -LiteralPath $Xfetch)) {
    $Xfetch = Resolve-Tool -Explicit $Xfetch -Name 'xfetch'
}
if (-not $Xfetch) {
    throw "xfetch binary not found; build it with 'cargo build --release' or pass -Xfetch <path>."
}
$Fastfetch = Resolve-Tool -Explicit $Fastfetch -Name 'fastfetch' -WingetPattern 'Fastfetch-cli.Fastfetch_*\fastfetch.exe'
if (-not $Fastfetch) {
    throw "fastfetch not found; install it with 'winget install --id Fastfetch-cli.Fastfetch --exact' or pass -Fastfetch <path>."
}
$ffVersion = 'unknown'
if ((& $Fastfetch --version 2>$null | Out-String) -match 'fastfetch\s+([0-9][^\s(]*)') { $ffVersion = $Matches[1] }

$work = Join-Path ([IO.Path]::GetTempPath()) ("xfetch-bench-" + [Guid]::NewGuid().ToString('N'))
$emptyConfig = Join-Path $work 'empty-config'
New-Item -ItemType Directory -Force -Path $emptyConfig | Out-Null

$oldXdg = $env:XDG_CONFIG_HOME
$env:XDG_CONFIG_HOME = $emptyConfig

try {
    # Module sets for the JSON workloads (see BENCHMARKS.md for the mapping to
    # fastfetch structure keys).
    $configs = [ordered]@{
        'minimal'    = @('os', 'kernel')
        'light12'    = @('os', 'kernel', 'hostname', 'uptime', 'packages', 'shell', 'terminal', 'cpu', 'gpu', 'memory', 'disk', 'battery')
        'packages'   = @('packages')
        'hardware10' = @('cpu', 'gpu', 'memory', 'swap', 'disk', 'battery', 'cpu:caches', 'memory:hardware', 'disk:devices', 'displays')
        'common16'   = @('os', 'kernel', 'hostname', 'uptime', 'packages', 'shell', 'terminal', 'cpu', 'gpu', 'memory', 'swap', 'disk', 'battery', 'local_ip', 'datetime', 'user')
    }
    foreach ($name in $configs.Keys) {
        $quoted = ($configs[$name] | ForEach-Object { '"' + $_ + '"' }) -join ','
        [IO.File]::WriteAllText((Join-Path $work ($name + '.jsonc')), '{"modules":[' + $quoted + ']}', $Utf8NoBom)
    }
    $probes = @('os', 'kernel', 'host', 'uptime', 'packages', 'shell', 'memory', 'swap', 'disk', 'gpu', 'cpu', 'battery', 'local_ip', 'datetime', 'terminal', 'wm')
    foreach ($probe in $probes) {
        $safe = $probe -replace ':', '_'
        [IO.File]::WriteAllText((Join-Path $work ('probe-' + $safe + '.jsonc')), '{"modules":["' + $probe + '"]}', $Utf8NoBom)
    }

    # Fresh packages cache so warm runs use it; the 300 s TTL must outlive the
    # timed sections (the tool table re-primes before measuring xfetch).
    & $Xfetch --clean-cache 2>&1 | Out-Null
    & $Xfetch --json | Out-Null

    # ---- 1. xfetch vs fastfetch -------------------------------------------
    $workloads = @(
        @{ Name = '`--version`'; XArgs = @('--version'); FArgs = @('--version') },
        @{ Name = 'Minimal JSON (OS + kernel)'; XArgs = @('-c', (Join-Path $work 'minimal.jsonc'), '--json'); FArgs = @('--format', 'json', '--logo', 'none', '-s', 'OS:Kernel') },
        @{ Name = 'Light JSON (12 modules)'; XArgs = @('-c', (Join-Path $work 'light12.jsonc'), '--json'); FArgs = @('--format', 'json', '--logo', 'none', '-s', 'OS:Kernel:Host:Uptime:Packages:Shell:Terminal:CPU:GPU:Memory:Disk:Battery') },
        @{ Name = 'Packages only JSON'; XArgs = @('-c', (Join-Path $work 'packages.jsonc'), '--json'); FArgs = @('--format', 'json', '--logo', 'none', '-s', 'Packages') },
        @{ Name = 'Hardware JSON (10 modules)'; XArgs = @('-c', (Join-Path $work 'hardware10.jsonc'), '--json'); FArgs = @('--format', 'json', '--logo', 'none', '-s', 'CPU:GPU:Memory:Swap:Disk:Battery:CPUCache:PhysicalMemory:PhysicalDisk:Display') },
        @{ Name = 'Common JSON (16 modules)'; XArgs = @('-c', (Join-Path $work 'common16.jsonc'), '--json'); FArgs = @('--format', 'json', '--logo', 'none', '-s', 'OS:Kernel:Host:Uptime:Packages:Shell:Terminal:CPU:GPU:Memory:Swap:Disk:Battery:LocalIp:DateTime:Users') },
        @{ Name = 'Default JSON'; XArgs = @('--json'); FArgs = @('--format', 'json', '--logo', 'none') },
        @{ Name = 'Default human output'; XArgs = @(); FArgs = @('--logo', 'none') },
        @{ Name = '`--help`'; XArgs = @('--help'); FArgs = @('--help') },
        @{ Name = 'Minimal human output'; XArgs = @('-c', (Join-Path $work 'minimal.jsonc')); FArgs = @('--logo', 'none', '-s', 'OS:Kernel') }
    )

    Add-Line '## xfetch vs fastfetch'
    Add-Line ''
    Add-Line '| Workload | xfetch | fastfetch | Ratio (xfetch/fastfetch) | xfetch RSS | fastfetch RSS |'
    Add-Line '| --- | ---: | ---: | ---: | ---: | ---: |'
    foreach ($w in $workloads) {
        $xs = Measure-Process -Exe $Xfetch -Arguments $w.XArgs -Warmups $Warmups -Runs $Runs
        $fs = Measure-Process -Exe $Fastfetch -Arguments $w.FArgs -Warmups $Warmups -Runs $Runs
        $ratio = $xs.Median / $fs.Median
        $ratioText = if ($ratio -le 0.5) {
            '**{0}x ({1}x faster)**' -f (F2 $ratio), (F1 (1.0 / $ratio))
        } else {
            '{0}x' -f (F2 $ratio)
        }
        Add-Line ('| {0} | {1} | {2} | {3} | {4} | {5} |' -f $w.Name, (F2 $xs.Median), (F2 $fs.Median), $ratioText, (F1 $xs.Rss), (F1 $fs.Rss))
    }
    Add-Line ''

    # ---- 2. Per-probe latency ---------------------------------------------
    $probeMap = @{
        'os' = 'OS'; 'kernel' = 'Kernel'; 'host' = 'Host'; 'uptime' = 'Uptime'; 'packages' = 'Packages'; 'shell' = 'Shell'
        'memory' = 'Memory'; 'swap' = 'Swap'; 'disk' = 'Disk'; 'gpu' = 'GPU'; 'cpu' = 'CPU'; 'battery' = 'Battery'
        'local_ip' = 'LocalIp'; 'datetime' = 'DateTime'; 'terminal' = 'Terminal'; 'wm' = 'WM'
    }
    $probeStats = @{}
    foreach ($probe in $probes) {
        $safe = $probe -replace ':', '_'
        $probeStats[$probe] = @{
            X = Measure-Process -Exe $Xfetch -Arguments @('-c', (Join-Path $work ('probe-' + $safe + '.jsonc')), '--json') -Warmups $Warmups -Runs $Runs
            F = Measure-Process -Exe $Fastfetch -Arguments @('--format', 'json', '--logo', 'none', '-s', $probeMap[$probe]) -Warmups $Warmups -Runs $Runs
        }
    }
    $pairs = @(
        @('os', 'packages'), @('kernel', 'uptime'), @('host', 'datetime'), @('cpu', 'local_ip'),
        @('gpu', 'shell'), @('memory', 'terminal'), @('swap', 'wm'), @('disk', 'battery')
    )
    Add-Line '## Per-probe latency (median, one module per process)'
    Add-Line ''
    Add-Line '| Probe | xfetch | fastfetch | Probe | xfetch | fastfetch |'
    Add-Line '| --- | ---: | ---: | --- | ---: | ---: |'
    foreach ($pair in $pairs) {
        $a = $pair[0]; $b = $pair[1]
        Add-Line ('| `{0}` | {1} | {2} | `{3}` | {4} | {5} |' -f $a, (F2 $probeStats[$a].X.Median), (F2 $probeStats[$a].F.Median), $b, (F2 $probeStats[$b].X.Median), (F2 $probeStats[$b].F.Median))
    }
    Add-Line ''

    # ---- 3. All fetch tools ------------------------------------------------
    if (-not $SkipTools) {
        # Refresh the package cache before the long tool table (fullfetch takes
        # several seconds per run on Windows).
        & $Xfetch --clean-cache 2>&1 | Out-Null
        & $Xfetch --json | Out-Null

        $xfetchVersion = 'unknown'
        $versionOut = & $Xfetch --version 2>$null | Out-String
        if ($versionOut -match 'xfetch\s+([0-9][^\s]*)') { $xfetchVersion = $Matches[1] }

        $toolDefs = @(
            @{ Name = 'xfetch'; Exe = $Xfetch; Args = @(); Version = $xfetchVersion; Flags = 'xfetch' },
            @{ Name = 'fastfetch'; Exe = $Fastfetch; Args = @('--logo', 'none'); Version = $ffVersion; Flags = 'fastfetch --logo none' },
            @{ Name = 'neofetch-win'; Command = 'neofetch'; Args = @(); Version = '1.3.1'; Flags = 'neofetch' },
            @{ Name = 'horizonfetch'; Command = 'horizonfetch'; Args = @(); Version = '0.35-2'; Flags = 'horizonfetch' },
            @{ Name = 'fullfetch'; Command = 'fullfetch'; Args = @(); Version = 'auto'; VersionPattern = 'version\s+([0-9][^\s]*)'; Flags = 'fullfetch' },
            @{ Name = 'starfetch'; Command = 'starfetch'; Args = @(); Version = 'auto'; VersionPattern = 'starfetch\s+([0-9][^\s]*)'; Flags = 'starfetch' },
            @{ Name = 'BinaryFetch'; Command = 'BinaryFetch'; Args = @(); Version = '1.8'; Flags = 'BinaryFetch' },
            @{ Name = 'wretch'; Command = 'wretch'; Args = @(); Version = 'auto'; VersionPattern = 'wretch\s+([0-9][^\s]*)'; Flags = 'wretch' },
            @{ Name = 'sysfetchme'; Command = 'sysfetchme'; Args = @(); Version = '1.0.0'; Flags = 'sysfetchme' }
        )
        $toolRows = New-Object System.Collections.Generic.List[object]
        foreach ($def in $toolDefs) {
            $exe = if ($def.ContainsKey('Exe')) { $def.Exe } else { Resolve-Tool -Name $def.Command }
            if (-not $exe) { continue }
            $version = $def.Version
            if ($version -eq 'auto') {
                $vout = & $exe --version 2>$null | Out-String
                if ($vout -match $def.VersionPattern) { $version = $Matches[1] } else { $version = 'unknown' }
            }
            $stats = Measure-Process -Exe $exe -Arguments $def.Args -Warmups $ToolWarmups -Runs $ToolRuns
            if (-not $stats) { continue }
            $sizeMb = (Get-Item -LiteralPath $exe).Length / 1MB
            $toolRows.Add([pscustomobject]@{
                Tool = $def.Name; Version = $version; Flags = $def.Flags
                Median = $stats.Median; Mean = $stats.Mean; P95 = $stats.P95; Rss = $stats.Rss; Size = $sizeMb
            })
        }
        Add-Line '## All fetch tools (default human output)'
        Add-Line ''
        Add-Line '| Tool | Version | Command / flags | Median | Mean | p95 | RSS | Installed |'
        Add-Line '| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |'
        foreach ($row in ($toolRows | Sort-Object Median)) {
            Add-Line ('| {0} | {1} | `{2}` | {3} | {4} | {5} | {6} | {7} MB |' -f $row.Tool, $row.Version, $row.Flags, (F2 $row.Median), (F2 $row.Mean), (F2 $row.P95), (F1 $row.Rss), (F2 $row.Size))
        }
        Add-Line ''
    }

    # ---- 4. Footprint ------------------------------------------------------
    $xfetchItem = Get-Item -LiteralPath $Xfetch
    $ffItem = Get-Item -LiteralPath $Fastfetch
    $cratesText = 'n/a'
    $repoRoot = Get-RepoRoot -XfetchExe $Xfetch
    if ($repoRoot) {
        $lock = Get-Content -LiteralPath (Join-Path $repoRoot 'Cargo.lock') -Raw
        $names = [regex]::Matches($lock, '(?m)^\[\[package\]\]\s*\r?\nname = "([^"]+)"') | ForEach-Object { $_.Groups[1].Value }
        $lockCount = $names.Count
        $crateCount = $null
        if (Get-Command cargo -ErrorAction SilentlyContinue) {
            $savedEap = $ErrorActionPreference
            $ErrorActionPreference = 'Continue'
            try {
                $tree = & cargo tree --offline --locked --manifest-path (Join-Path $repoRoot 'Cargo.toml') --target x86_64-pc-windows-msvc -e normal --prefix none 2>$null
                if ($LASTEXITCODE -eq 0 -and $tree) {
                    $treeNames = $tree | ForEach-Object { ($_ -split ' ')[0] } | Where-Object { $_ } | Sort-Object -Unique
                    $crateCount = @($treeNames).Count
                }
            } catch {
                $crateCount = $null
            } finally {
                $ErrorActionPreference = $savedEap
            }
        }
        if ($null -ne $crateCount) {
            $cratesText = '{0} unique crates (cargo tree); {1} Cargo.lock packages' -f $crateCount, $lockCount
        } else {
            $unique = @($names | Sort-Object -Unique).Count
            $cratesText = '{0} unique crates; {1} Cargo.lock packages' -f $unique, $lockCount
        }
    } else {
        $cratesText = '(Cargo.lock not found next to the binary)'
    }

    Add-Line '## Footprint'
    Add-Line ''
    Add-Line '| Artifact | Release size | Crates / packages |'
    Add-Line '| --- | ---: | --- |'
    Add-Line ('| xfetch core {0} | {1} B ({2} MB / {3} MiB) | {4} |' -f $xfetchVersion, $xfetchItem.Length, (F2 ($xfetchItem.Length / 1MB)), (F2 ($xfetchItem.Length / 1MB)), $cratesText)
    Add-Line ('| fastfetch {0} | {1} B ({2} MB / {3} MiB) | winget binary |' -f $ffVersion, $ffItem.Length, (F2 ($ffItem.Length / 1MB)), (F2 ($ffItem.Length / 1MB)))
    Add-Line ''

    # ---- 5. Footnote measurements -----------------------------------------
    $noCacheSamples = New-Object System.Collections.Generic.List[double]
    $noCacheRss = New-Object System.Collections.Generic.List[double]
    for ($i = 0; $i -lt $NoCacheRuns; $i++) {
        $line = [BenchRunner]::Run($Xfetch, [string[]]@('--json', '--no-cache'))
        $parts = $line -split "`t"
        if ($parts[0] -notin @('ERR', 'SPAWN_FAIL')) {
            $noCacheSamples.Add([double]::Parse($parts[0], $Inv))
            $noCacheRss.Add([double]::Parse($parts[1], $Inv))
        }
    }
    $noCacheMedian = 'n/a'
    if ($noCacheSamples.Count -gt 0) {
        $noCacheMedian = F2 (Get-Stats -Samples $noCacheSamples.ToArray() -RssSamples $noCacheRss.ToArray()).Median
    }
    Add-Line ('*JSON workloads: {0} runs with {1} warm-ups (fastfetch `--logo none`). Tool table: {2} runs with {3} warm-ups; flags shown above; module sets and logos differ between tools. `--no-cache` default JSON: {4} ms (cold package probe).*' -f $Runs, $Warmups, $ToolRuns, $ToolWarmups, $noCacheMedian)

    if ($OutFile) {
        [IO.File]::WriteAllText($OutFile, ($script:Output -join [Environment]::NewLine) + [Environment]::NewLine, $Utf8NoBom)
    }
} finally {
    if ($null -eq $oldXdg) { Remove-Item Env:XDG_CONFIG_HOME -ErrorAction SilentlyContinue } else { $env:XDG_CONFIG_HOME = $oldXdg }
    if (-not $KeepTemp) { Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue }
}
