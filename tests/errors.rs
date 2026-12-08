#[path = "../src/keccak.rs"]
mod keccak;

#[path = "../src/eip55.rs"]
mod eip55;

#[test]
fn rejects_short_and_long_addresses() {
    assert!(eip55::checksum("0x1234").is_err());
    let long = format!("0x{}", "a".repeat(41));
    assert!(eip55::checksum(&long).is_err());
}

#[test]
fn rejects_non_hex_input() {
    assert!(eip55::checksum("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d35z").is_err());
}

#[test]
fn reports_character_class_errors() {
    let error = eip55::checksum("0xfb6916095ca1df60bb79ce92ce3ea74c37c5d35z").unwrap_err();
    assert!(error.contains("invalid hex character"));
}
