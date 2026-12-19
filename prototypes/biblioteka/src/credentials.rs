use anyhow::Result;
use std::ptr;
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    },
};

pub(crate) fn transform(input: &[u8], protect: bool) -> Result<Vec<u8>> {
    let src = CRYPT_INTEGER_BLOB {
        cbData: input.len().try_into()?,
        pbData: input.as_ptr().cast_mut(),
    };
    let mut dst = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    // Both calls return a LocalAlloc buffer owned by this invocation.
    unsafe {
        let ok = if protect {
            CryptProtectData(
                &src,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dst,
            )
        } else {
            CryptUnprotectData(
                &src,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut dst,
            )
        };
        if ok == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let result = std::slice::from_raw_parts(dst.pbData, dst.cbData as usize).to_vec();
        LocalFree(dst.pbData.cast());
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dpapi_round_trip() -> Result<()> {
        let encrypted = transform(b"unit-test", true)?;
        assert_ne!(encrypted, b"unit-test");
        assert_eq!(transform(&encrypted, false)?, b"unit-test");
        Ok(())
    }
}
