use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use chrono::Local;

pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        report_fatal_error(&format!("Unexpected panic: {info}"));
    }));
}

pub fn report_fatal_error(error: &str) {
    eprintln!("GabeSharpie: {error}");
    let record = format!("[{}]\n{error}\n\n", Local::now().to_rfc3339());
    let log_status = match write_error_log(&record) {
        Ok(path) => format!("错误日志 / Error log:\n{}", path.display()),
        Err(err) => format!("无法写入错误日志 / Could not write error log:\n{err}"),
    };
    eprintln!("{log_status}");
    show_error_dialog(&format!(
        "GabeSharpie 无法继续运行 / GabeSharpie could not continue.\n\n{error}\n\n{log_status}"
    ));
}

fn write_error_log(record: &str) -> io::Result<PathBuf> {
    let fallback = std::env::temp_dir().join("GabeSharpie").join("startup.log");
    if let Some(base) = dirs::data_local_dir() {
        let primary = base
            .join("RoeyQian")
            .join("GabeSharpie")
            .join("logs")
            .join("startup.log");
        match append_log(&primary, record) {
            Ok(()) => return Ok(primary),
            Err(primary_error) => {
                return append_log(&fallback, record)
                    .map(|()| fallback.clone())
                    .map_err(|fallback_error| {
                        io::Error::new(
                            fallback_error.kind(),
                            format!(
                                "{}: {primary_error}; {}: {fallback_error}",
                                primary.display(),
                                fallback.display()
                            ),
                        )
                    });
            }
        }
    }
    append_log(&fallback, record)?;
    Ok(fallback)
}

fn append_log(path: &Path, record: &str) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(record.as_bytes())?;
    file.flush()
}

#[cfg(windows)]
fn show_error_dialog(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
    };

    // Windows expects null-terminated UTF-16 strings. Replace embedded nulls so
    // a malformed error message cannot hide the rest of the diagnostic.
    let message: Vec<u16> = message
        .replace('\0', "\\0")
        .encode_utf16()
        .chain([0])
        .collect();
    let title: Vec<u16> = "GabeSharpie - 错误 / Error"
        .encode_utf16()
        .chain([0])
        .collect();
    // SAFETY: Both buffers are valid and null-terminated for this synchronous call.
    let result = unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        )
    };
    if result == 0 {
        eprintln!(
            "Could not display error dialog: {}",
            io::Error::last_os_error()
        );
    }
}

#[cfg(not(windows))]
fn show_error_dialog(_message: &str) {}
