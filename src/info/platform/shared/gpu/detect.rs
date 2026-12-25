/// Vendor detected from a GPU name: `"NVIDIA"`, `"AMD"`, `"Intel"`,
/// `"Apple"`, `"Qualcomm"`, `"Microsoft"`, `"VMware"` or `"Mesa"`.
/// Matches either the vendor word itself or its well-known product lines
/// (e.g. `GeForce` → NVIDIA, `Radeon` → AMD).
pub fn detect_vendor(name: &str) -> Option<&'static str> {
    let lower = name.to_lowercase();
    for (needles, vendor) in [
        (&["nvidia", "geforce", "gtx", "rtx"][..], "NVIDIA"),
        (&["radeon", "amd", "ati", "rx "][..], "AMD"),
        (
            &["intel", "iris", "uhd graphics", "hd graphics"][..],
            "Intel",
        ),
        (&["apple", "m1 ", "m2 ", "m3 ", "m4 "][..], "Apple"),
        (&["qualcomm", "adreno"][..], "Qualcomm"),
        (&["microsoft", "hyper-v", "basic display"][..], "Microsoft"),
        (&["vmware"][..], "VMware"),
        (&["llvmpipe", "mesa"][..], "Mesa"),
    ] {
        if needles.iter().any(|n| lower.contains(n)) {
            return Some(vendor);
        }
    }
    None
}
