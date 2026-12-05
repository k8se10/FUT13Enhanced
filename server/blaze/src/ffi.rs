//! The way in for the loader's dinput8.dll, which links this library.

use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

/// Run the server on the calling thread, for the game installed at `game_dir`
/// (a NUL-terminated wide string: the folder holding fifa13.exe). Returns only
/// if the server can't start: 1 for an error (it is in the server's log if
/// there is one), 2 for a panic. Nothing unwinds into the game.
///
/// # Safety
/// `game_dir` is null or points to a NUL-terminated UTF-16 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fut13_server_run(game_dir: *const u16) -> i32 {
    let outcome = std::panic::catch_unwind(|| {
        std::panic::set_hook(Box::new(|info| crate::warn(&format!("PANIC: {info}"))));
        if !game_dir.is_null() {
            let mut length = 0;
            // SAFETY: the caller gives a NUL-terminated string.
            let wide = unsafe {
                while *game_dir.add(length) != 0 {
                    length += 1;
                }
                std::slice::from_raw_parts(game_dir, length)
            };
            crate::big::set_game_dir(PathBuf::from(std::ffi::OsString::from_wide(wide)));
        }
        crate::run()
    });
    match outcome {
        Ok(Ok(())) => 0,
        Ok(Err(_)) => 1,
        Err(_) => 2,
    }
}
