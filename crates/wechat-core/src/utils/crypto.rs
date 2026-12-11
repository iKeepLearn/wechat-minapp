use crate::{Error, Result};
use aes::Aes128;
use aes::cipher::{BlockModeDecrypt, KeyIvInit, block_padding::Pkcs7};
use base64::{Engine, engine::general_purpose::STANDARD};
use cbc::Decryptor;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

type Aes128CbcDec = Decryptor<Aes128>;
const AES_128_BLOCK_LEN: usize = 16;

pub fn aes_decrypt(encrypted_data: &str, session_key: &str, iv: &str) -> Result<Vec<u8>> {
    let key_bytes = STANDARD
        .decode(session_key)
        .map_err(|_| Error::InvalidParameter("invalid base64 session_key".to_string()))?;
    let iv_bytes = STANDARD
        .decode(iv)
        .map_err(|_| Error::InvalidParameter("invalid base64 iv".to_string()))?;

    let key: &[u8; AES_128_BLOCK_LEN] = key_bytes.as_slice().try_into().map_err(|_| {
        Error::InvalidParameter(format!(
            "invalid session_key length: expected {AES_128_BLOCK_LEN} bytes, got {}",
            key_bytes.len()
        ))
    })?;
    let iv_arr: &[u8; AES_128_BLOCK_LEN] = iv_bytes.as_slice().try_into().map_err(|_| {
        Error::InvalidParameter(format!(
            "invalid iv length: expected {AES_128_BLOCK_LEN} bytes, got {}",
            iv_bytes.len()
        ))
    })?;

    let cipher_bytes = STANDARD
        .decode(encrypted_data)
        .map_err(|_| Error::InvalidParameter("invalid base64 encrypted_data".to_string()))?;

    if cipher_bytes.is_empty() || cipher_bytes.len() % AES_128_BLOCK_LEN != 0 {
        return Err(Error::InvalidParameter(format!(
            "invalid encrypted_data length: must be a non-empty multiple of {AES_128_BLOCK_LEN} bytes, got {}",
            cipher_bytes.len()
        )));
    }

    let decryptor = Aes128CbcDec::new(key.into(), iv_arr.into());
    let plaintext = decryptor.decrypt_padded_vec::<Pkcs7>(&cipher_bytes)?;
    Ok(plaintext)
}

pub fn hmac_sha256(data: &[u8], key: &str) -> Result<String> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key.as_bytes())?;
    mac.update(data);

    Ok(hex::encode(mac.finalize().into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use aes::cipher::{BlockModeEncrypt, block_padding::Pkcs7};
    use cbc::Encryptor;

    type Aes128CbcEnc = Encryptor<Aes128>;

    #[test]
    fn test_aes_decrypt_roundtrip() {
        let raw_key: &[u8; 16] = b"0123456789abcdef";
        let raw_iv: &[u8; 16] = b"fedcba9876543210";
        let plaintext = br#"{"phoneNumber":"13800138000"}"#;

        let ciphertext =
            Aes128CbcEnc::new(raw_key.into(), raw_iv.into()).encrypt_padded_vec::<Pkcs7>(plaintext);

        let session_key_b64 = STANDARD.encode(raw_key);
        let iv_b64 = STANDARD.encode(raw_iv);
        let encrypted_b64 = STANDARD.encode(&ciphertext);

        let decrypted = aes_decrypt(&encrypted_b64, &session_key_b64, &iv_b64)
            .expect("aes_decrypt should succeed");
        assert_eq!(decrypted, plaintext);
    }

    #[test]
    fn test_aes_decrypt_rejects_bad_lengths_and_encoding() {
        let short_key = STANDARD.encode(b"short_key");
        let valid_iv = STANDARD.encode(b"fedcba9876543210");
        let valid_cipher = STANDARD.encode(b"0123456789abcdef");

        let err = aes_decrypt(&valid_cipher, &short_key, &valid_iv).unwrap_err();
        assert!(matches!(err, Error::InvalidParameter(_)));

        let err = aes_decrypt("not-valid-base64!!!", &valid_iv, &valid_iv).unwrap_err();
        assert!(matches!(err, Error::InvalidParameter(_)));
    }

    #[test]
    fn test_hmac_sha256_known_vector() {
        let digest = hmac_sha256(b"The quick brown fox jumps over the lazy dog", "key")
            .expect("hmac_sha256 should succeed");

        assert_eq!(
            digest,
            "f7bc83f430538424b13298e6aa6fb143ef4d59a14946175997479dbc2d1a3cd8"
        );
    }
}
