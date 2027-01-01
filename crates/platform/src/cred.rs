//! Windows Credential Manager storage for assistant API keys.

use windows::core::*;
use windows::Win32::Security::Credentials::*;

pub fn target(provider: &str) -> String {
    format!("LumenShell/Assistant/{provider}")
}

pub fn read(provider: &str) -> Result<String> {
    let target = target(provider);
    let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    let mut credential: *mut CREDENTIALW = std::ptr::null_mut();
    unsafe {
        CredReadW(PCWSTR(wide.as_ptr()), CRED_TYPE_GENERIC, Some(0), &mut credential)?;
        if credential.is_null() {
            return Err(Error::from_thread());
        }
        let c = &*credential;
        if c.CredentialBlobSize == 0 || c.CredentialBlob.is_null() {
            CredFree(credential as *const core::ffi::c_void);
            return Ok(String::new());
        }
        let bytes = std::slice::from_raw_parts(c.CredentialBlob, c.CredentialBlobSize as usize);
        let text = String::from_utf8(bytes.to_vec()).unwrap_or_default();
        CredFree(credential as *const core::ffi::c_void);
        Ok(text)
    }
}

pub fn write(provider: &str, secret: &str) -> Result<()> {
    let target = target(provider);
    let mut target_wide: Vec<u16> = target.encode_utf16().collect();
    target_wide.push(0);
    let mut user_wide: Vec<u16> = "Lumidedive".encode_utf16().collect();
    user_wide.push(0);
    let bytes = secret.as_bytes();
    let credential = CREDENTIALW {
        Flags: CRED_FLAGS(0),
        Type: CRED_TYPE_GENERIC,
        TargetName: PWSTR(target_wide.as_mut_ptr()),
        Comment: PWSTR::null(),
        LastWritten: Default::default(),
        CredentialBlobSize: bytes.len() as u32,
        CredentialBlob: bytes.as_ptr().cast_mut(),
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        AttributeCount: 0,
        Attributes: std::ptr::null_mut(),
        TargetAlias: PWSTR::null(),
        UserName: PWSTR(user_wide.as_mut_ptr()),
    };
    unsafe { CredWriteW(&credential, 0) }
}

pub fn delete(provider: &str) -> Result<()> {
    let target = target(provider);
    let wide: Vec<u16> = target.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { CredDeleteW(PCWSTR(wide.as_ptr()), CRED_TYPE_GENERIC, None) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_targets_are_scoped_per_provider() {
        assert_eq!(target("gemini"), "LumenShell/Assistant/gemini");
        assert_ne!(target("gemini"), target("openai"));
    }
}
