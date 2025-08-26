use std::{ffi::CStr, fmt::Display};

pub const RED: &str = "\x1b[1;91m";
pub const GREEN: &str = "\x1b[1;92m";
pub const YELLOW: &str = "\x1b[1;93m";
pub const WHITE: &str = "\x1b[1;97m";
pub const END: &str = "\x1b[0m";
pub const BOX_EMOJI: &str = "\u{1f4e6}";

pub fn get_current_user() -> Option<String> {
    // getpwuid definition is not so portable accross different systems.
    // Perhaps we should limit this for OpenBSD only?
    let pw = unsafe { libc::getpwuid(libc::getuid()) };
    if pw.is_null() {
        // We need to otherwise craft a UTF8Error message,
        // if we return Result.
        return None;
    }

    Some(unsafe { CStr::from_ptr((*pw).pw_name).to_str().ok()?.to_string() })
}

pub fn get_value_from_key<'a>(data: &'a str, key: &str) -> Option<&'a str> {
    for line in data.lines() {
        if line.contains('=') {
            let two_elems = line.split_once('=')?;
            if two_elems.0.trim() == key {
                return Some(two_elems.1.trim());
            }
        }
    }

    None
}

#[macro_export]
macro_rules! print_pretty {
    ($name:expr) => {
        println!("{}", $name)
    };

    ($name:expr, $size:expr) => {
        // If we provide width at runtime, that'd mean find the largest
        // package name, which would requires iterating over the entire
        // package list. I don't really want to do that, as it'd require
        // consume more time, especially when the package index will get
        // larger.
        println!("{:<57}{}", $name, $size)
    };
}

#[allow(unused)]
// Hacky way to ensure that show() was invoked.
#[must_use]
pub enum Logs<T: AsRef<str>> {
    Ok(T),
    Err(T),
    Warn(T),
}

impl<T: AsRef<str> + Display> Logs<T> {
    #[inline]
    pub fn show(&self) {
        match self {
            Self::Ok(msg) => println!("{GREEN}ok{WHITE}:{END} {}", msg),
            Self::Err(msg) => eprintln!("{RED}error{WHITE}:{END} {}", msg),
            Self::Warn(msg) => eprintln!("{YELLOW}warn{WHITE}:{END} {}", msg),
        }
    }
}
