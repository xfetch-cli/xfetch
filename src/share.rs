use serde::Serialize;
use std::io::{self, Write};
use sysinfo::System;

#[derive(Serialize)]
struct ShareReport {
    os: String,
    os_version: Option<String>,
    architecture: &'static str,
    kernel: Option<String>,
}

pub(crate) fn print(json: bool) -> io::Result<()> {
    let report = ShareReport {
        os: System::name().unwrap_or_else(|_| std::env::consts::OS.to_owned()),
        os_version: System::os_version().ok(),
        architecture: std::env::consts::ARCH,
        kernel: System::kernel_version().ok(),
    };
    let mut output = io::stdout().lock();

    if json {
        serde_json::to_writer_pretty(&mut output, &report).map_err(io::Error::other)?;
        return writeln!(output);
    }

    writeln!(output, "OS: {}", report.os)?;
    if let Some(version) = report.os_version {
        writeln!(output, "OS version: {version}")?;
    }
    writeln!(output, "Architecture: {}", report.architecture)?;
    if let Some(kernel) = report.kernel {
        writeln!(output, "Kernel: {kernel}")?;
    }
    Ok(())
}
