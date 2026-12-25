use crate::addons::model::AddonKind;

use super::super::native::install_native;

// Downloads, verifies and installs a native executable, including the
// executable permission bit on Unix.
#[test]
fn installs_a_verified_native_artifact() {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let bytes = b"\x7fELF\x02\x01\x01\x00".to_vec();
    let expected = bytes.clone();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = stream.read(&mut request);
        let header = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            expected.len()
        );
        stream.write_all(header.as_bytes()).unwrap();
        stream.write_all(&expected).unwrap();
    });

    let directory = std::env::temp_dir().join(format!(
        "xfetch-prebuilt-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let url = format!("http://{}/gauges", address);
    let sha = crate::hash::sha256_hex(&bytes);
    install_native(
        AddonKind::Plugin,
        "gauges",
        &url,
        &sha,
        "x86_64-test",
        &directory,
    )
    .unwrap();
    server.join().unwrap();

    let installed = directory.join(AddonKind::Plugin.binary_name("gauges"));
    assert_eq!(std::fs::read(&installed).unwrap(), bytes);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&installed).unwrap().permissions().mode();
        assert_ne!(mode & 0o111, 0);
    }
    let _ = std::fs::remove_dir_all(&directory);
}
