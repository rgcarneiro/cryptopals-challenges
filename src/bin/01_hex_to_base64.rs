use base64::{Engine as _, engine::general_purpose};

fn base64_converter(to_hex: &str) -> String {
    let hex_str = hex::decode(to_hex).expect("Invalid string.");
    let base64_string = general_purpose::STANDARD.encode(hex_str);
    base64_string
}

fn main() {
    let challenge_str = "49276d206b696c6c696e6720796f757220627261696e206c696b65206120706f69736f6e6f7573206d757368726f6f6d";
    let cvntd_str = base64_converter(&challenge_str);

    assert_eq!(
        cvntd_str,
        "SSdtIGtpbGxpbmcgeW91ciBicmFpbiBsaWtlIGEgcG9pc29ub3VzIG11c2hyb29t"
    );

    println!("Challenge 01 complete.")
}
