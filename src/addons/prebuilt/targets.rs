/// Target keys accepted in `xfetch-artifacts.json`, most specific first.
pub fn host_target_keys() -> Vec<String> {
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    let mut keys = vec![host_triple(arch, os)];
    keys.push(format!("{}-{}", os, arch));
    keys.push(format!("{}-{}", arch, os));
    if os == "macos" {
        keys.push("universal-apple-darwin".to_string());
    }
    keys.dedup();
    keys
}

pub(super) fn host_triple(arch: &str, os: &str) -> String {
    match os {
        "linux" => {
            if cfg!(target_env = "musl") {
                format!("{}-unknown-linux-musl", arch)
            } else if cfg!(target_env = "gnu") {
                format!("{}-unknown-linux-gnu", arch)
            } else {
                format!("{}-unknown-linux", arch)
            }
        }
        "macos" => format!("{}-apple-darwin", arch),
        "windows" => format!("{}-pc-windows-msvc", arch),
        "freebsd" => format!("{}-unknown-freebsd", arch),
        "netbsd" => format!("{}-unknown-netbsd", arch),
        "openbsd" => format!("{}-unknown-openbsd", arch),
        _ => format!("{}-unknown-{}", arch, os),
    }
}
