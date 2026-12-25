use super::super::protocol::{decode_base64, encode_base64};
use super::super::provider::decode_hex;

#[test]
fn hex_decoding_is_case_insensitive_and_strict() {
    assert_eq!(
        decode_hex("00AbCd").expect("valid hex"),
        vec![0x00, 0xab, 0xcd]
    );
    assert_eq!(decode_hex("").expect("empty hex"), Vec::<u8>::new());
    assert_eq!(decode_hex("0"), None);
    assert_eq!(decode_hex("zz"), None);
    assert_eq!(decode_hex("00 61"), None);
}

#[test]
fn base64_roundtrips_binary_payloads() {
    let payload = b"\0binary\xffpayload";
    let encoded = encode_base64(payload);
    let decoded = decode_base64(&encoded).expect("decode");
    assert_eq!(decoded, payload.to_vec());
    assert!(decode_base64("not base64!").is_err());
}
