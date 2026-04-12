/// Platform-specific privilege elevation utilities.
///
/// On Windows: attempts UAC elevation by re-launching the process as admin.
/// On Linux/macOS: checks for write permissions and suggests running with sudo.

/// Check if the current process has write access to the given path.
pub fn can_write(path: &std::path::Path) -> bool {
    // Try to check if the parent directory of the path is writable
    if let Some(parent) = path.parent() {
        if parent.exists() {
            // Try to create and immediately remove a temp file
            let test_path = parent.join(".scratch_patch_write_test");
            match std::fs::write(&test_path, b"") {
                Ok(()) => {
                    let _ = std::fs::remove_file(&test_path);
                    return true;
                }
                Err(_) => return false,
            }
        }
    }
    false
}

/// On Windows, re-launch this process with elevated (admin) privileges via UAC.
/// Returns `true` if elevation was requested (and this process should exit),
/// `false` if already elevated or elevation is not needed.
#[cfg(target_os = "windows")]
pub fn request_elevation() -> bool {
    use std::os::windows::ffi::OsStrExt;

    // Check if already elevated
    if is_elevated_windows() {
        return false;
    }

    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(_) => return false,
    };

    let args: Vec<String> = std::env::args().skip(1).collect();
    let args_str = args.join(" ");

    unsafe {
        let operation: Vec<u16> = std::ffi::OsStr::new("runas")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let file: Vec<u16> = exe
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let params: Vec<u16> = std::ffi::OsStr::new(&args_str)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let result = ShellExecuteW(
            std::ptr::null_mut(),
            operation.as_ptr(),
            file.as_ptr(),
            params.as_ptr(),
            std::ptr::null(),
            1, // SW_SHOWNORMAL
        );

        // ShellExecuteW returns > 32 on success
        (result as usize) > 32
    }
}

#[cfg(target_os = "windows")]
fn is_elevated_windows() -> bool {
    unsafe {
        let mut token: *mut std::ffi::c_void = std::ptr::null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            0x0008, /* TOKEN_QUERY */
            &mut token,
        ) == 0
        {
            return false;
        }

        let mut elevation: u32 = 0;
        let mut size: u32 = 0;
        let success = GetTokenInformation(
            token,
            20, // TokenElevation
            &mut elevation as *mut u32 as *mut std::ffi::c_void,
            std::mem::size_of::<u32>() as u32,
            &mut size,
        );

        CloseHandle(token);
        success != 0 && elevation != 0
    }
}

#[cfg(target_os = "windows")]
#[link(name = "shell32")]
unsafe extern "system" {
    fn ShellExecuteW(
        hwnd: *mut std::ffi::c_void,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show_cmd: i32,
    ) -> *mut std::ffi::c_void;
}

#[cfg(target_os = "windows")]
#[link(name = "advapi32")]
unsafe extern "system" {
    fn OpenProcessToken(
        process: *mut std::ffi::c_void,
        desired_access: u32,
        token: *mut *mut std::ffi::c_void,
    ) -> i32;

    fn GetTokenInformation(
        token: *mut std::ffi::c_void,
        information_class: u32,
        information: *mut std::ffi::c_void,
        length: u32,
        return_length: *mut u32,
    ) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> *mut std::ffi::c_void;
    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
}

/// On non-Windows platforms, we don't do automatic elevation.
/// Returns false — the caller should display a message to the user.
#[cfg(not(target_os = "windows"))]
pub fn request_elevation() -> bool {
    false
}
