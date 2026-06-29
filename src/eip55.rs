use crate::keccak::keccak256;

pub fn checksum(input: &str) -> Result<String, String> {
    let hex = input
        .strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
        .unwrap_or(input);

    if hex.len() != 40 {
        return Err(format!("expected 40 hex characters, got {}", hex.len()));
    }

    if let Some(character) = hex.chars().find(|character| !character.is_ascii_hexdigit()) {
        return Err(format!("invalid hex character: {character}"));
    }

    let lower = hex.to_ascii_lowercase();
    let digest = keccak256(lower.as_bytes());
    let mut output = String::with_capacity(42);
    output.push_str("0x");

    for (index, character) in lower.chars().enumerate() {
        let byte = digest[index / 2];
        let nibble = if index % 2 == 0 { byte >> 4 } else { byte & 0x0f };
        if nibble >= 8 {
            output.push(character.to_ascii_uppercase());
        } else {
            output.push(character);
        }
    }

    Ok(output)
}
