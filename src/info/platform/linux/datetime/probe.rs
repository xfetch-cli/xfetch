use crate::info::platform::shared::datetime::local_datetime_string;

pub fn get_datetime_info() -> String {
    local_datetime_string().unwrap_or_else(crate::info::unknown)
}
