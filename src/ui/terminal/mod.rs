#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(target_os = "linux"))]
mod other;

#[cfg(target_os = "linux")]
pub use linux::size;
#[cfg(not(target_os = "linux"))]
pub use other::size;

#[cfg(test)]
mod tests;
