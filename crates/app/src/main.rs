mod bridge;
mod layout;
mod notation;

mod config {
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;
    extern "C" {
        fn plektrum_config_get(key: *const c_char) -> *mut c_char;
        fn plektrum_config_set(key: *const c_char, value: *const c_char);
        fn plektrum_free(p: *mut c_char);
    }
    pub fn get(key: &str) -> Option<String> {
        let k = CString::new(key).ok()?;
        unsafe {
            let p = plektrum_config_get(k.as_ptr());
            if p.is_null() {
                return None;
            }
            let s = CStr::from_ptr(p).to_string_lossy().into_owned();
            plektrum_free(p);
            Some(s)
        }
    }
    pub fn set(key: &str, value: &str) {
        if let (Ok(k), Ok(v)) = (CString::new(key), CString::new(value)) {
            unsafe { plektrum_config_set(k.as_ptr(), v.as_ptr()) }
        }
    }
}

/// Translated text; %1, %2 … are replaced by `args`. Extracted by po/extract.sh.
pub fn i18n(text: &str, args: &[&str]) -> String {
    use std::ffi::{CStr, CString};
    use std::os::raw::c_char;
    extern "C" {
        fn plektrum_i18n(text: *const c_char, args: *const *const c_char, count: i32) -> *mut c_char;
        fn plektrum_free(p: *mut c_char);
    }
    let clean = |s: &str| CString::new(s.replace('\0', "")).unwrap_or_default();
    let (text_c, args_c): (CString, Vec<CString>) = (clean(text), args.iter().map(|a| clean(a)).collect());
    let ptrs: Vec<*const c_char> = args_c.iter().map(|a| a.as_ptr()).collect();
    unsafe {
        let p = plektrum_i18n(text_c.as_ptr(), ptrs.as_ptr(), ptrs.len() as i32);
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        plektrum_free(p);
        s
    }
}

extern "C" {
    fn plektrum_run(argc: i32, argv: *mut *mut std::os::raw::c_char) -> i32;
}

fn main() {
    cxx_qt::init_crate!(cxx_qt_lib);
    cxx_qt::init_qml_module!("org.kde.plektrum");
    let args: Vec<std::ffi::CString> = std::env::args().map(|a| std::ffi::CString::new(a).unwrap()).collect();
    let mut argv: Vec<*mut std::os::raw::c_char> = args.iter().map(|a| a.as_ptr() as *mut _).collect();
    argv.push(std::ptr::null_mut());
    let code = unsafe { plektrum_run(args.len() as i32, argv.as_mut_ptr()) };
    std::process::exit(code);
}
