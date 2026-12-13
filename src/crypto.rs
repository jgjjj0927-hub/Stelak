use aes_gcm::{Aes256Gcm, KeyInit, aead::Aead, Nonce};
use windows::Win32::Security::Cryptography::{CryptUnprotectData, CRYPT_INTEGER_BLOB};
use windows::Win32::Foundation::{LocalFree, HLOCAL};

pub fn dpapi_decrypt(data: &[u8]) -> Option<Vec<u8>> {
    if data.is_empty() { return None; }
    unsafe {
        let in_blob = CRYPT_INTEGER_BLOB {
            cbData: data.len() as u32,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
        if CryptUnprotectData(&in_blob, None, None, None, None, 0, &mut out_blob).is_err() {
            return None;
        }
        let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
        let result = slice.to_vec();
        let _ = LocalFree(HLOCAL(out_blob.pbData as _));
        Some(result)
    }
}

pub fn aes_gcm_decrypt(key: &[u8], nonce: &[u8], ciphertext: &[u8]) -> Option<Vec<u8>> {
    let key = key.get(..32)?;
    let nonce = nonce.get(..12)?;
    let cipher = Aes256Gcm::new_from_slice(key).ok()?;
    cipher.decrypt(Nonce::from_slice(nonce), ciphertext).ok()
}

pub fn abe_decrypt(enc: &[u8]) -> Option<Vec<u8>> {
    if enc.len() < 5 { return None; }
    if enc.starts_with(b"v20") {
        let inner = &enc[3..];
        return dpapi_decrypt(inner);
    }
    None
}
