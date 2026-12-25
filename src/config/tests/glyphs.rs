use crate::config::{Config, GEN_CONFIG_TEMPLATE};

/// Guards the embedded config template and the default icon set against
/// broken Unicode: a replacement character (U+FFFD), a stray control
/// character or an emoji. Configs use Nerd Font glyphs (private use area)
/// and plain text; emoji must never be baked into generated configs.
// Generated config glyphs are valid.
#[test]
fn test_generated_config_glyphs_are_valid() {
    fn is_emoji(ch: char) -> bool {
        matches!(
            ch as u32,
            0x1F000..=0x1FAFF
                | 0xFE0F
                | 0x20E3
                | 0x231A..=0x231B
                | 0x23E9..=0x23EC
                | 0x23F0
                | 0x23F3
                | 0x25FD..=0x25FE
                | 0x2614..=0x2615
                | 0x2648..=0x2653
                | 0x267F
                | 0x2693
                | 0x26A1
                | 0x26AA..=0x26AB
                | 0x26BD..=0x26BE
                | 0x26C4..=0x26C5
                | 0x26CE
                | 0x26D4
                | 0x26EA
                | 0x26F2..=0x26F3
                | 0x26F5
                | 0x26FA
                | 0x26FD
                | 0x2705
                | 0x270A..=0x270B
                | 0x2728
                | 0x274C
                | 0x274E
                | 0x2753..=0x2755
                | 0x2757
                | 0x2795..=0x2797
                | 0x27B0
                | 0x27BF
                | 0x2B1B..=0x2B1C
                | 0x2B50
                | 0x2B55
        )
    }

    fn assert_clean(label: &str, text: &str) {
        for (index, ch) in text.chars().enumerate() {
            assert_ne!(
                ch, '\u{FFFD}',
                "{} contains the replacement character at offset {}",
                label, index
            );
            assert!(
                !ch.is_control() || matches!(ch, '\n' | '\r' | '\t'),
                "{} contains control character U+{:04X} at offset {}",
                label,
                ch as u32,
                index
            );
            assert!(
                !is_emoji(ch),
                "{} contains emoji U+{:04X} at offset {}",
                label,
                ch as u32,
                index
            );
        }
    }

    assert_clean("GEN_CONFIG_TEMPLATE", GEN_CONFIG_TEMPLATE);
    for (module, icon) in Config::default().icons {
        assert_clean(&format!("default icon '{}'", module), &icon);
    }
}
