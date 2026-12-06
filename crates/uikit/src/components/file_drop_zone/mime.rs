use std::borrow::Cow;
use std::path::Path;

pub fn for_path(path: &Path) -> Option<Cow<'static, str>> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    let mime = match extension.as_str() {
        "avif" => "image/avif",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        "heic" => "image/heic",
        "heif" => "image/heif",
        "ico" => "image/vnd.microsoft.icon",
        "jpeg" | "jpg" => "image/jpeg",
        "png" => "image/png",
        "svg" | "svgz" => "image/svg+xml",
        "tif" | "tiff" => "image/tiff",
        "webp" => "image/webp",
        "csv" => "text/csv",
        "htm" | "html" => "text/html",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "json" => "application/json",
        "xml" => "application/xml",
        "pdf" => "application/pdf",
        "zip" => "application/zip",
        "gz" => "application/gzip",
        "m4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "wav" => "audio/wav",
        "webm" => "video/webm",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => return system_mime(&extension).map(Cow::Owned),
    };
    Some(Cow::Borrowed(mime))
}

#[cfg(not(target_os = "macos"))]
fn system_mime(_: &str) -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn system_mime(extension: &str) -> Option<String> {
    use std::ffi::{CStr, CString, c_char, c_void};
    use std::ptr::null;

    #[link(name = "UniformTypeIdentifiers", kind = "framework")]
    unsafe extern "C" {
        static UTTagClassFilenameExtension: *const c_void;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringCreateWithCString(
            allocator: *const c_void,
            string: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFStringGetCString(
            string: *const c_void,
            buffer: *mut c_char,
            size: isize,
            encoding: u32,
        ) -> u8;
        fn CFRelease(object: *const c_void);
    }

    #[link(name = "objc")]
    unsafe extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *const c_void;
        fn objc_autoreleasePoolPush() -> *const c_void;
        fn objc_autoreleasePoolPop(pool: *const c_void);
        fn objc_msgSend();
    }

    const UTF8: u32 = 0x0800_0100;
    let extension = CString::new(extension).ok()?;
    let mut buffer = [0u8; 512];
    let copied = unsafe {
        let tag = CFStringCreateWithCString(null(), extension.as_ptr(), UTF8);
        if tag.is_null() {
            return None;
        }
        let pool = objc_autoreleasePoolPush();
        let type_with_tag: unsafe extern "C" fn(
            *const c_void,
            *const c_void,
            *const c_void,
            *const c_void,
            *const c_void,
        ) -> *const c_void = std::mem::transmute(objc_msgSend as *const ());
        let preferred_mime_type: unsafe extern "C" fn(
            *const c_void,
            *const c_void,
        ) -> *const c_void = std::mem::transmute(objc_msgSend as *const ());
        let file_type = type_with_tag(
            objc_getClass(c"UTType".as_ptr()),
            sel_registerName(c"typeWithTag:tagClass:conformingToType:".as_ptr()),
            tag,
            UTTagClassFilenameExtension,
            null(),
        );
        CFRelease(tag);
        let mime = preferred_mime_type(file_type, sel_registerName(c"preferredMIMEType".as_ptr()));
        let copied = !mime.is_null()
            && CFStringGetCString(
                mime,
                buffer.as_mut_ptr().cast(),
                buffer.len() as isize,
                UTF8,
            ) != 0;
        objc_autoreleasePoolPop(pool);
        copied
    };
    if !copied {
        return None;
    }
    Some(
        CStr::from_bytes_until_nul(&buffer)
            .ok()?
            .to_str()
            .ok()?
            .to_ascii_lowercase(),
    )
}
