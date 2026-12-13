use rusqlite::{Connection, OpenFlags};
use std::path::Path;
use std::os::windows::ffi::OsStrExt;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL,
    FILE_GENERIC_READ, FILE_SHARE_READ, FILE_SHARE_WRITE, FILE_SHARE_DELETE,
};
use windows::Win32::System::IO::ReadFile;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::core::PCWSTR;

pub fn open_stealth(path: &Path) -> anyhow::Result<Connection> {
    // без immutable — чтобы видеть свежие коммиты, если БД живая
    let uri = format!(
        "file:{}?mode=ro",
        path.to_string_lossy().replace('\\', "/")
    );
    let conn = Connection::open_with_flags(
        uri,
        OpenFlags::SQLITE_OPEN_READ_ONLY
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    Ok(conn)
}

pub fn copy_shared(src: &Path, dst: &Path) -> anyhow::Result<()> {
    unsafe {
        let src_w: Vec<u16> = src.as_os_str().encode_wide().chain(Some(0)).collect();

        // windows 0.52+: возвращает Result<HANDLE>, поэтому `?` ок.
        // На старых версиях: let h = CreateFileW(...); if h == INVALID_HANDLE_VALUE { ... }
        let h: HANDLE = CreateFileW(
            PCWSTR(src_w.as_ptr()),
            FILE_GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )?;

        // гарантированно закроем хендл даже при ошибке чтения
        struct HandleGuard(HANDLE);
        impl Drop for HandleGuard {
            fn drop(&mut self) {
                unsafe { let _ = CloseHandle(self.0); }
            }
        }
        let _guard = HandleGuard(h);

        let mut out = std::fs::File::create(dst)?;
        let mut buf = vec![0u8; 64 * 1024];

        loop {
            let mut read: u32 = 0;
            // windows 0.52+: ReadFile(h, &mut buf, Some(&mut read), None)?
            ReadFile(h, Some(&mut buf), Some(&mut read), None)?;
            if read == 0 { break; }
            std::io::Write::write_all(&mut out, &buf[..read as usize])?;
        }
        Ok(())
    }
}
