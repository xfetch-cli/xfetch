#!/usr/bin/env bash
# Linux benchmark flow for xfetch (mirrors docs/en/guides/BENCHMARKS.md).
#
# Measures, on a Linux host:
#   1. xfetch vs fastfetch across the JSON and human workloads
#   2. Per-probe latency (one module per process)
#   3. Default human output of every fetch tool found on PATH
#   4. Binary footprint (release binary size and Cargo.lock crate counts)
#
# The output is Markdown on stdout; pass --out FILE to also save it. Timings
# and peak RSS come from a small C harness (fork + execvp + wait4 + clock_gettime)
# compiled into a temporary directory with ${CC:-cc}; a C compiler is required.
# fastfetch is required for the comparison tables, for example:
#   sudo pacman -S fastfetch   # Arch/X Linux
# Optional fetch tools are picked up from PATH when installed.

set -euo pipefail
export LC_ALL=C

XF=""
FF=""
RUNS=30
WARMUPS=3
TOOL_RUNS=10
TOOL_WARMUPS=2
NO_CACHE_RUNS=3
OUT_FILE=""
SKIP_TOOLS=0
KEEP_TEMP=0

usage() {
    cat <<'EOF'
Usage: scripts/bench-linux.sh [OPTIONS]

Options:
  --xfetch PATH        xfetch release binary (default: target/release/xfetch or PATH)
  --fastfetch PATH     fastfetch binary (default: PATH)
  --runs N             JSON/human workload runs (default: 30)
  --warmups N          workload warm-ups (default: 3)
  --tool-runs N        fetch tool table runs (default: 10)
  --tool-warmups N     fetch tool table warm-ups (default: 2)
  --no-cache-runs N    --no-cache default JSON runs (default: 3)
  --out FILE           also write the Markdown report to FILE
  --skip-tools         skip the all-fetch-tools table
  --keep-temp          keep the temporary work directory
  -h, --help           print this help
EOF
}

require_value() {
    if [ "$#" -lt 2 ] || [ -z "${2:-}" ]; then
        echo "missing value for $1" >&2
        usage >&2
        exit 2
    fi
}

require_positive() {
    case "${2:-}" in
        ''|*[!0-9]*|0)
            echo "invalid value for $1: '${2:-}' (expected a positive integer)" >&2
            exit 2
            ;;
    esac
}

while [ $# -gt 0 ]; do
    case "$1" in
        --xfetch) require_value "$@"; XF="$2"; shift 2 ;;
        --fastfetch) require_value "$@"; FF="$2"; shift 2 ;;
        --runs) require_value "$@"; require_positive "$1" "$2"; RUNS="$2"; shift 2 ;;
        --warmups) require_value "$@"; require_positive "$1" "$2"; WARMUPS="$2"; shift 2 ;;
        --tool-runs) require_value "$@"; require_positive "$1" "$2"; TOOL_RUNS="$2"; shift 2 ;;
        --tool-warmups) require_value "$@"; require_positive "$1" "$2"; TOOL_WARMUPS="$2"; shift 2 ;;
        --no-cache-runs) require_value "$@"; require_positive "$1" "$2"; NO_CACHE_RUNS="$2"; shift 2 ;;
        --out) require_value "$@"; OUT_FILE="$2"; shift 2 ;;
        --skip-tools) SKIP_TOOLS=1; shift ;;
        --keep-temp) KEEP_TEMP=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 2 ;;
    esac
done

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -z "$XF" ] && [ -x "$SCRIPT_DIR/../target/release/xfetch" ]; then
    XF="$SCRIPT_DIR/../target/release/xfetch"
fi
if [ -z "$XF" ]; then
    XF="$(command -v xfetch || true)"
fi
if [ -z "$XF" ] || [ ! -x "$XF" ]; then
    echo "xfetch binary not found; build it with 'cargo build --release' or pass --xfetch <path>." >&2
    exit 1
fi
if [ -z "$FF" ]; then
    FF="$(command -v fastfetch || true)"
fi
if [ -z "$FF" ] || [ ! -x "$FF" ]; then
    echo "fastfetch not found; install it (e.g. 'sudo pacman -S fastfetch') or pass --fastfetch <path>." >&2
    exit 1
fi

CC_BIN=""
for candidate in "${CC:-}" cc gcc clang; do
    if [ -n "$candidate" ] && command -v "$candidate" >/dev/null 2>&1; then
        CC_BIN="$(command -v "$candidate")"
        break
    fi
done
if [ -z "$CC_BIN" ]; then
    echo "a C compiler (cc/gcc/clang) is required for the timing/RSS harness." >&2
    exit 1
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/xfetch-bench-XXXXXX")"
OUT_BUF="$WORK/output.md"
: > "$OUT_BUF"
cleanup() {
    if [ "$KEEP_TEMP" -eq 0 ]; then
        rm -rf "$WORK"
    else
        echo "work directory kept: $WORK" >&2
    fi
}
trap cleanup EXIT

cat > "$WORK/bench.c" <<'EOF'
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc < 2) {
        return 2;
    }
    int devnull = open("/dev/null", O_RDWR);
    if (devnull < 0) {
        return 3;
    }
    struct timespec start, end;
    clock_gettime(CLOCK_MONOTONIC, &start);
    pid_t pid = fork();
    if (pid == 0) {
        dup2(devnull, STDIN_FILENO);
        dup2(devnull, STDOUT_FILENO);
        dup2(devnull, STDERR_FILENO);
        alarm(30);
        execvp(argv[1], &argv[1]);
        _exit(127);
    }
    if (pid < 0) {
        return 4;
    }
    int status = 0;
    struct rusage usage;
    memset(&usage, 0, sizeof(usage));
    while (wait4(pid, &status, 0, &usage) < 0) {
        if (errno != EINTR) {
            usage.ru_maxrss = 0;
            break;
        }
    }
    clock_gettime(CLOCK_MONOTONIC, &end);
    double ms = (end.tv_sec - start.tv_sec) * 1000.0
              + (end.tv_nsec - start.tv_nsec) / 1e6;
    int code = WIFEXITED(status) ? WEXITSTATUS(status) : -1;
    printf("%.3f\t%ld\t%d\n", ms, usage.ru_maxrss, code);
    return 0;
}
EOF
"$CC_BIN" -O2 -o "$WORK/bench_c" "$WORK/bench.c"
HARNESS="$WORK/bench_c"

ORIGINAL_HOME="${HOME:-}"
HOME_DIR="$WORK/home"
CONFIG_DIR="$WORK/config"
CACHE_DIR="$WORK/cache"
DATA_DIR="$WORK/data"
STATE_DIR="$WORK/state"
mkdir -p "$HOME_DIR" "$CONFIG_DIR" "$CACHE_DIR" "$DATA_DIR" "$STATE_DIR"
export HOME="$HOME_DIR"
export XDG_CONFIG_HOME="$CONFIG_DIR"
export XDG_CACHE_HOME="$CACHE_DIR"
export XDG_DATA_HOME="$DATA_DIR"
export XDG_STATE_HOME="$STATE_DIR"

add_line() {
    printf '%s\n' "$*"
    printf '%s\n' "$*" >> "$OUT_BUF"
}

write_config() {
    local name="$1"
    shift
    local modules=""
    local module
    for module in "$@"; do
        if [ -n "$modules" ]; then
            modules="$modules,"
        fi
        modules="$modules\"$module\""
    done
    printf '{"modules":[%s]}\n' "$modules" > "$WORK/$name.jsonc"
}

write_config minimal os kernel
write_config light12 os kernel hostname uptime packages shell terminal cpu gpu memory disk battery
write_config packages packages
write_config hardware10 cpu gpu memory swap disk battery cpu:caches memory:hardware disk:devices displays
write_config common16 os kernel hostname uptime packages shell terminal cpu gpu memory swap disk battery local_ip datetime user

cat > "$WORK/hyfetch.json" <<'EOF'
{
  "preset": "rainbow",
  "mode": "8bit",
  "auto_detect_light_dark": false,
  "light_dark": "dark",
  "lightness": 0.65,
  "lightness_per_theme": null,
  "color_align": {
    "mode": "horizontal"
  },
  "backend": "fastfetch",
  "args": null,
  "distro": null,
  "pride_month_disable": true,
  "custom_ascii_path": null,
  "custom_presets": null,
  "palette_glyph": null,
  "palette_type": null
}
EOF

PROBES=(os kernel hostname uptime packages shell memory swap disk gpu cpu battery local_ip datetime terminal wm)
for probe in "${PROBES[@]}"; do
    write_config "probe-$probe" "$probe"
done

stats3() {
    printf '%s\n' "$@" | sort -n | awk '
        { a[NR] = $1; sum += $1 }
        END {
            n = NR
            med = (n % 2 == 1) ? a[(n + 1) / 2] : (a[n / 2] + a[n / 2 + 1]) / 2
            idx = int((95 * n + 99) / 100)
            if (idx < 1) idx = 1
            if (idx > n) idx = n
            printf "%.3f %.3f %.3f", med, sum / n, a[idx]
        }'
}

rss_median() {
    printf '%s\n' "$@" | sort -n | awk '
        { a[NR] = $1 }
        END {
            n = NR
            med = (n % 2 == 1) ? a[(n + 1) / 2] : (a[n / 2] + a[n / 2 + 1]) / 2
            printf "%.1f", med / 1024.0
        }'
}

MED="0"
MEAN="0"
P95="0"
RSS="0"
measure() {
    local warm="$1"
    local runs="$2"
    shift 2
    local samples=()
    local rss_samples=()
    local i line ms kb code
    for ((i = 0; i < warm + runs; i++)); do
        if ! line="$("$HARNESS" "$@")"; then
            echo "benchmark harness failed for: $*" >&2
            return 1
        fi
        IFS=$'\t' read -r ms kb code <<< "$line"
        if [ "$code" != "0" ]; then
            echo "command failed with exit code $code: $*" >&2
            return 1
        fi
        if (( i >= warm )); then
            samples+=("$ms")
            rss_samples+=("$kb")
        fi
    done
    read -r MED MEAN P95 <<< "$(stats3 "${samples[@]}")"
    RSS="$(rss_median "${rss_samples[@]}")"
    return 0
}

f2() { awk -v value="$1" 'BEGIN { printf "%.2f", value }'; }
f1() { awk -v value="$1" 'BEGIN { printf "%.1f", value }'; }

# Fresh packages cache so warm runs use it.
"$XF" --clean-cache >/dev/null 2>&1 || true
"$XF" --json >/dev/null 2>&1 || true

workload_name() {
    case "$1" in
        1) NAME="\`--version\`" ;;
        2) NAME='Minimal JSON (OS + kernel)' ;;
        3) NAME='Light JSON (12 modules)' ;;
        4) NAME='Packages only JSON' ;;
        5) NAME='Hardware JSON (10 modules)' ;;
        6) NAME='Common JSON (16 modules)' ;;
        7) NAME='Default JSON' ;;
        8) NAME='Default human output' ;;
        9) NAME="\`--help\`" ;;
        10) NAME='Minimal human output' ;;
    esac
}

measure_workload() {
    local which="$1"
    local x_args=()
    local f_args=()
    case "$which" in
        1)
            x_args=(--version)
            f_args=(--version)
            ;;
        2)
            x_args=(-c "$WORK/minimal.jsonc" --json)
            f_args=(--format json --logo none -s 'OS:Kernel')
            ;;
        3)
            x_args=(-c "$WORK/light12.jsonc" --json)
            f_args=(--format json --logo none -s 'OS:Kernel:Host:Uptime:Packages:Shell:Terminal:CPU:GPU:Memory:Disk:Battery')
            ;;
        4)
            x_args=(-c "$WORK/packages.jsonc" --json)
            f_args=(--format json --logo none -s 'Packages')
            ;;
        5)
            x_args=(-c "$WORK/hardware10.jsonc" --json)
            f_args=(--format json --logo none -s 'CPU:GPU:Memory:Swap:Disk:Battery:CPUCache:PhysicalMemory:PhysicalDisk:Display')
            ;;
        6)
            x_args=(-c "$WORK/common16.jsonc" --json)
            f_args=(--format json --logo none -s 'OS:Kernel:Host:Uptime:Packages:Shell:Terminal:CPU:GPU:Memory:Swap:Disk:Battery:LocalIp:DateTime:Users')
            ;;
        7)
            x_args=(--json)
            f_args=(--format json --logo none)
            ;;
        8)
            x_args=()
            f_args=(--logo none)
            ;;
        9)
            x_args=(--help)
            f_args=(--help)
            ;;
        10)
            x_args=(-c "$WORK/minimal.jsonc")
            f_args=(--logo none -s 'OS:Kernel')
            ;;
    esac
    workload_name "$which"
    if ! measure "$WARMUPS" "$RUNS" "$XF" "${x_args[@]}"; then
        echo "xfetch failed in workload: $NAME" >&2
        exit 1
    fi
    local x_med="$MED" x_rss="$RSS"
    if ! measure "$WARMUPS" "$RUNS" "$FF" "${f_args[@]}"; then
        echo "fastfetch failed in workload: $NAME" >&2
        exit 1
    fi
    local f_med="$MED" f_rss="$RSS"
    local ratio ratio_text
    ratio="$(awk -v x="$x_med" -v f="$f_med" 'BEGIN { print (f > 0 ? x / f : 0) }')"
    ratio_text="$(awk -v r="$ratio" 'BEGIN { if (r <= 0.5) printf "**%.2fx (%.1fx faster)**", r, 1 / r; else printf "%.2fx", r }')"
    add_line "| $NAME | $(f2 "$x_med") | $(f2 "$f_med") | $ratio_text | $(f1 "$x_rss") | $(f1 "$f_rss") |"
}

add_line '## xfetch vs fastfetch'
add_line ''
add_line '| Workload | xfetch | fastfetch | Ratio (xfetch/fastfetch) | xfetch RSS | fastfetch RSS |'
add_line '| --- | ---: | ---: | ---: | ---: | ---: |'
for which in 1 2 3 4 5 6 7 8 9 10; do
    measure_workload "$which"
done
add_line ''

probe_ff_key() {
    case "$1" in
        os) printf 'OS' ;;
        kernel) printf 'Kernel' ;;
        hostname) printf 'Host' ;;
        uptime) printf 'Uptime' ;;
        packages) printf 'Packages' ;;
        shell) printf 'Shell' ;;
        memory) printf 'Memory' ;;
        swap) printf 'Swap' ;;
        disk) printf 'Disk' ;;
        gpu) printf 'GPU' ;;
        cpu) printf 'CPU' ;;
        battery) printf 'Battery' ;;
        local_ip) printf 'LocalIp' ;;
        datetime) printf 'DateTime' ;;
        terminal) printf 'Terminal' ;;
        wm) printf 'WM' ;;
    esac
}

declare -A PROBE_X
declare -A PROBE_F
for probe in "${PROBES[@]}"; do
    if ! measure "$WARMUPS" "$RUNS" "$XF" -c "$WORK/probe-$probe.jsonc" --json; then
        echo "xfetch failed in probe workload: $probe" >&2
        exit 1
    fi
    PROBE_X["$probe"]="$MED"
    if ! measure "$WARMUPS" "$RUNS" "$FF" --format json --logo none -s "$(probe_ff_key "$probe")"; then
        echo "fastfetch failed in probe workload: $probe" >&2
        exit 1
    fi
    PROBE_F["$probe"]="$MED"
done

add_line '## Per-probe latency (median, one module per process)'
add_line ''
add_line '| Probe | xfetch | fastfetch | Probe | xfetch | fastfetch |'
add_line '| --- | ---: | ---: | --- | ---: | ---: |'
PROBE_PAIRS=('os:packages' 'kernel:uptime' 'hostname:datetime' 'cpu:local_ip' 'gpu:shell' 'memory:terminal' 'swap:wm' 'disk:battery')
for pair in "${PROBE_PAIRS[@]}"; do
    left="${pair%%:*}"
    right="${pair##*:}"
    add_line "| \`$left\` | $(f2 "${PROBE_X[$left]}") | $(f2 "${PROBE_F[$left]}") | \`$right\` | $(f2 "${PROBE_X[$right]}") | $(f2 "${PROBE_F[$right]}") |"
done
add_line ''

xf_version="unknown"
vout="$("$XF" --version 2>/dev/null || true)"
if [[ "$vout" =~ ^xfetch[[:space:]]+([^[:space:]]+) ]]; then
    xf_version="${BASH_REMATCH[1]}"
fi
ff_version="unknown"
vout="$("$FF" --version 2>/dev/null || true)"
if [[ "$vout" =~ ^fastfetch[[:space:]]+([^[:space:]]+) ]]; then
    ff_version="${BASH_REMATCH[1]}"
fi

if [ "$SKIP_TOOLS" -eq 0 ]; then
    "$XF" --clean-cache >/dev/null 2>&1 || true
    "$XF" --json >/dev/null 2>&1 || true

    tool_version() {
        local exe="$1"
        local out ver
        out="$(timeout 2 "$exe" --version 2>/dev/null || true)"
        ver="$(printf '%s\n' "$out" | grep -oE '[0-9]+(\.[0-9]+)+' | head -n 1 || true)"
        if [ -n "$ver" ]; then
            printf '%s' "$ver"
        else
            printf 'unknown'
        fi
    }

    TOOL_ROWS="$WORK/tools.tsv"
    : > "$TOOL_ROWS"
    collect_tool() {
        local name="$1"
        local exe="$2"
        local version="$3"
        local flags="$4"
        shift 4
        if [ -z "$exe" ] || [ ! -x "$exe" ]; then
            return 0
        fi
        if ! measure "$TOOL_WARMUPS" "$TOOL_RUNS" "$exe" "$@"; then
            return 0
        fi
        local size_bytes size_mb
        size_bytes="$(stat -Lc %s "$exe" 2>/dev/null || echo 0)"
        size_mb="$(awk -v bytes="$size_bytes" 'BEGIN { printf "%.2f", bytes / 1048576.0 }')"
        printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
            "$MED" "$name" "$version" "$flags" "$(f2 "$MED")" "$(f2 "$MEAN")" "$(f2 "$P95")" "$(f1 "$RSS")" "$size_mb" \
            >> "$TOOL_ROWS"
    }

    collect_tool 'xfetch' "$XF" "$xf_version" 'xfetch'
    collect_tool 'fastfetch' "$FF" "$ff_version" 'fastfetch --logo none' --logo none

    for spec in \
        'pfetch-rs|pfetch|pfetch --no-color|--no-color' \
        'neofetch|neofetch|neofetch|' \
        'screenfetch|screenfetch|screenfetch -n -N|-n,-N' \
        'macchina|macchina|macchina|' \
        'nerdfetch|nerdfetch|nerdfetch|' \
        'uwufetch|uwufetch|uwufetch|' \
        'freshfetch|freshfetch|freshfetch|' \
        'sysfetchme|sysfetchme|sysfetchme|'
    do
        IFS='|' read -r name command flags args_field <<< "$spec"
        exe="$(command -v "$command" || true)"
        if [ -z "$exe" ]; then
            continue
        fi
        args=()
        if [ -n "$args_field" ]; then
            IFS=',' read -r -a args <<< "$args_field"
        fi
        collect_tool "$name" "$exe" "$(tool_version "$exe")" "$flags" "${args[@]}"
    done

    if hyfetch_exe="$(command -v hyfetch || true)" && [ -n "$hyfetch_exe" ]; then
        collect_tool 'hyfetch' "$hyfetch_exe" "$(tool_version "$hyfetch_exe")" \
            'hyfetch -C <config> -p rainbow -m 8bit -b fastfetch' \
            -C "$WORK/hyfetch.json" -p rainbow -m 8bit -b fastfetch
    fi

    add_line '## All fetch tools (default human output)'
    add_line ''
    add_line '| Tool | Version | Command / flags | Median | Mean | p95 | RSS | Installed |'
    add_line '| --- | --- | --- | ---: | ---: | ---: | ---: | ---: |'
    if [ -s "$TOOL_ROWS" ]; then
        while IFS=$'\t' read -r _median name version flags med mean p95 rss size; do
            add_line "| $name | $version | \`$flags\` | $med | $mean | $p95 | $rss | $size MB |"
        done < <(sort -t $'\t' -k1,1n "$TOOL_ROWS")
    fi
    add_line ''
fi

find_repo_root() {
    local dir
    dir="$(cd "$(dirname "$1")" && pwd)"
    local depth=0
    while [ "$depth" -lt 5 ] && [ "$dir" != "/" ]; do
        if [ -f "$dir/Cargo.lock" ]; then
            printf '%s' "$dir"
            return 0
        fi
        dir="$(dirname "$dir")"
        depth=$((depth + 1))
    done
    return 1
}

xf_size="$(stat -Lc %s "$XF" 2>/dev/null || echo 0)"
ff_size="$(stat -Lc %s "$FF" 2>/dev/null || echo 0)"
xf_size_mb="$(awk -v bytes="$xf_size" 'BEGIN { printf "%.2f", bytes / 1048576.0 }')"
ff_size_mb="$(awk -v bytes="$ff_size" 'BEGIN { printf "%.2f", bytes / 1048576.0 }')"
crates_text='(Cargo.lock not found next to the binary)'
repo_root="$(find_repo_root "$XF" || true)"
if [ -n "$repo_root" ]; then
    lock_count="$(awk '/^\[\[package\]\]/ { count++ } END { print count + 0 }' "$repo_root/Cargo.lock" 2>/dev/null || echo 0)"
    crate_count=""
    if command -v cargo >/dev/null 2>&1; then
        host_triple="$(rustc -vV 2>/dev/null | awk '/^host:/ { print $2 }')"
        tree_args=(tree --offline --locked --manifest-path "$repo_root/Cargo.toml" -e normal --prefix none)
        if [ -n "$host_triple" ]; then
            tree_args+=(--target "$host_triple")
        fi
        if [ -n "$ORIGINAL_HOME" ]; then
            tree_out="$(cd "$repo_root" && HOME="$ORIGINAL_HOME" cargo "${tree_args[@]}" 2>/dev/null || true)"
        else
            tree_out="$(cd "$repo_root" && cargo "${tree_args[@]}" 2>/dev/null || true)"
        fi
        if [ -n "$tree_out" ]; then
            crate_count="$(printf '%s\n' "$tree_out" | awk '{print $1}' | sort -u | wc -l | tr -d ' ')"
        fi
    fi
    if [ -n "$crate_count" ]; then
        crates_text="$crate_count unique crates (cargo tree); $lock_count Cargo.lock packages"
    else
        unique_count="$(awk '/^name = "/ { gsub(/"/, "", $3); print $3 }' "$repo_root/Cargo.lock" 2>/dev/null | sort -u | wc -l | tr -d ' ')"
        crates_text="$unique_count unique crates; $lock_count Cargo.lock packages"
    fi
fi

add_line '## Footprint'
add_line ''
add_line '| Artifact | Release size | Crates / packages |'
add_line '| --- | ---: | --- |'
add_line "| xfetch core $xf_version | $xf_size B ($(f2 "$xf_size_mb") MB / $(f2 "$xf_size_mb") MiB) | $crates_text |"
add_line "| fastfetch $ff_version | $ff_size B ($(f2 "$ff_size_mb") MB / $(f2 "$ff_size_mb") MiB) | system binary |"
add_line ''

no_cache_samples=()
no_cache_rss=()
for ((i = 0; i < NO_CACHE_RUNS; i++)); do
    line="$("$HARNESS" "$XF" --json --no-cache)" || line=""
    if [ -n "$line" ]; then
        IFS=$'\t' read -r ms kb code <<< "$line"
        if [ "$code" = "0" ]; then
            no_cache_samples+=("$ms")
            no_cache_rss+=("$kb")
        fi
    fi
done
no_cache_median='n/a'
if [ "${#no_cache_samples[@]}" -gt 0 ]; then
    read -r no_cache_value _ _ <<< "$(stats3 "${no_cache_samples[@]}")"
    no_cache_median="$(f2 "$no_cache_value")"
fi
add_line "*JSON workloads: $RUNS runs with $WARMUPS warm-ups (fastfetch \`--logo none\`). Tool table: $TOOL_RUNS runs with $TOOL_WARMUPS warm-ups; flags shown above; module sets and logos differ between tools. \`--no-cache\` default JSON: $no_cache_median ms (cold package probe).*"

if [ -n "$OUT_FILE" ]; then
    cp "$OUT_BUF" "$OUT_FILE"
fi
