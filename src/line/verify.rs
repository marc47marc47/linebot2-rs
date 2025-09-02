use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use hmac::{Hmac, Mac};
use sha2::Sha256;

pub fn verify_signature(secret: &str, body: &[u8], signature_b64: &str) -> bool {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = match HmacSha256::new_from_slice(secret.as_bytes()) {
        Ok(m) => m,
        Err(_) => return false,
    };
    mac.update(body);
    let expected = mac.finalize().into_bytes();
    match BASE64.decode(signature_b64.trim()) {
        Ok(provided) => provided.as_slice() == expected.as_slice(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::verify_signature;
    use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    #[test]
    fn verify_valid_signature() {
        let secret = "test_secret";
        let body = br#"{"events":[]}"#;
        type HmacSha256 = Hmac<Sha256>;
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(body);
        let sig = BASE64.encode(mac.finalize().into_bytes());
        assert!(verify_signature(secret, body, &sig));
    }

    #[test]
    fn verify_invalid_signature() {
        let secret = "test_secret";
        let body = br#"{"events":[]}"#;
        assert!(!verify_signature(secret, body, "invalid"));
    }
}
