pub(super) struct RawOutput {
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
    pub(super) success: bool,
    pub(super) code: Option<i32>,
}

impl RawOutput {
    pub(super) fn status_code(&self) -> i32 {
        self.code.unwrap_or(if self.success { 0 } else { 1 })
    }

    pub(super) fn error(&self) -> String {
        let stderr = String::from_utf8_lossy(&self.stderr).trim().to_string();
        if stderr.is_empty() {
            format!("layer exited with status {}", self.status_code())
        } else {
            stderr
        }
    }
}
