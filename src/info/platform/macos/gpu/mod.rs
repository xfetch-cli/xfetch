mod fields;
mod probe;

pub use fields::gpu_fields;
pub use probe::get_gpu_info;

#[cfg(test)]
mod tests;
