use std::ptr::{null, null_mut};
use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*};

pub(super) fn random<const N: usize>() -> Result<[u8; N], &'static str> {
    crate::windows_desktop::random_bytes().map_err(|_| "CHATGPT_PLAN_LOCAL_SECURITY")
}

pub(super) fn protected(bytes: &[u8], encrypt: bool) -> Result<Vec<u8>, &'static str> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // The default DPAPI scope binds credentials to the current Windows user.
    let result = unsafe {
        if encrypt {
            CryptProtectData(
                &input,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        } else {
            CryptUnprotectData(
                &input,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        }
    };
    if result == 0 || output.pbData.is_null() {
        return Err("CHATGPT_PLAN_LOCAL_SECURITY");
    }
    let bytes = unsafe {
        let buffer = std::slice::from_raw_parts_mut(output.pbData, output.cbData as usize);
        let bytes = buffer.to_vec();
        buffer.fill(0);
        LocalFree(output.pbData.cast());
        bytes
    };
    Ok(bytes)
}

pub(super) fn verify_rs256(modulus: &[u8], exponent: &[u8], digest: &[u8], signature: &[u8]) -> bool {
    if !(256..=1024).contains(&modulus.len())
        || !(1..=8).contains(&exponent.len())
        || signature.len() != modulus.len()
    {
        return false;
    }
    // The CNG public-key blob is a six-u32 header followed by the big-endian exponent and modulus.
    let mut blob = Vec::new();
    for field in [
        BCRYPT_RSAPUBLIC_MAGIC,
        modulus.len() as u32 * 8,
        exponent.len() as u32,
        modulus.len() as u32,
        0,
        0,
    ] {
        blob.extend_from_slice(&field.to_le_bytes());
    }
    blob.extend_from_slice(exponent);
    blob.extend_from_slice(modulus);
    unsafe {
        let mut provider = null_mut();
        if BCryptOpenAlgorithmProvider(&mut provider, BCRYPT_RSA_ALGORITHM, null(), 0) != 0 {
            return false;
        }
        let mut key = null_mut();
        let imported = BCryptImportKeyPair(
            provider,
            null_mut(),
            BCRYPT_RSAPUBLIC_BLOB,
            &mut key,
            blob.as_ptr(),
            blob.len() as u32,
            0,
        );
        let valid = if imported == 0 {
            let padding = BCRYPT_PKCS1_PADDING_INFO {
                pszAlgId: BCRYPT_SHA256_ALGORITHM,
            };
            let status = BCryptVerifySignature(
                key,
                std::ptr::from_ref(&padding).cast(),
                digest.as_ptr(),
                digest.len() as u32,
                signature.as_ptr(),
                signature.len() as u32,
                BCRYPT_PAD_PKCS1,
            );
            BCryptDestroyKey(key);
            status == 0
        } else {
            false
        };
        BCryptCloseAlgorithmProvider(provider, 0);
        valid
    }
}
