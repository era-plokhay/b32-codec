#[path = "../src/codec.rs"]
mod codec;

use codec::{decode, encode};

#[test]
fn round_trips_bytes_with_padding() {
    let input = b"nginx access log";
    let encoded = encode(input, true);
    assert_eq!(encoded.len() % 8, 0);
    assert_eq!(decode(&encoded).unwrap(), input);
}

#[test]
fn round_trips_without_padding() {
    let input = b"base32";
    let encoded = encode(input, false);
    assert!(!encoded.contains('='));
    assert_eq!(decode(&encoded).unwrap(), input);
}
