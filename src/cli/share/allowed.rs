use std::ffi::OsStr;

pub(crate) fn args_allowed() -> bool {
    allowed_args(std::env::args_os().skip(1))
}

pub(super) fn allowed_args<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut expect_config = false;
    for arg in args {
        if expect_config {
            expect_config = false;
            continue;
        }
        match arg.as_ref().to_str() {
            Some("--share" | "--json") => {}
            Some("-c" | "--config") => expect_config = true,
            Some(value)
                if value.starts_with("--config=")
                    || (value.starts_with("-c") && value.len() > 2 && !value.starts_with("--")) => {
            }
            _ => return false,
        }
    }
    !expect_config
}
