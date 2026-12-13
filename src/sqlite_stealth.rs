 use std::os::windows::ffi::OsStrExt;
use rusqlite::{Connection, OpenFlags};
use std::path::Path;

/// Открывает SQLite в режиме immutable + readonly без блокировки.
/// Работает, даже если браузер держит файл.
pub fn open_stealth(path: &Path) -> anyhow::Result<Connection> {
    let uri = format!(
        "file:{}?mode=ro&immutable=1",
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

/// если immutable не сработал — копируем через WinAPI с FILE_SHARE_*
pub fn copy_shared(src: &Path, dst: &Path) -> anyhow::Result<()> {
    use windows::Win32::Storage::FileSystem::*;
    use windows::Win32::Foundation::*;
    use windows::core::PCWSTR;

    unsafe {
        let src_w: Vec<u16> = src.as_os_str().encode_wide().chain(Some(0)).collect();
        let h = CreateFileW(
            PCWSTR(src_w.as_ptr()),
            FILE_GENERIC_READ.0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            None,
        )?;
        // читаем в память и пишем в dst
        let mut buf = Vec::new();
        let mut chunk = [0u8; 65536];
        loop {
            let mut read = 0u32;
            if ReadFile(h, Some(&mut chunk), Some(&mut read), None).is_err() { break; }
            if read == 0 { break; }
            buf.extend_from_slice(&chunk[..read as usize]);
        }
        let _ = CloseHandle(h);
        std::fs::write(dst, &buf)?;
    }
    Ok(())
}
