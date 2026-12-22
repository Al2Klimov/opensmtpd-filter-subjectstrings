use crate::ffi;
use std::ffi::CStr;
use std::os::raw::c_void;
use std::sync::Once;

static INIT: Once = Once::new();

/// Parses an eMail and returns its (decoded) Subject: header, if any.
/// Returns None if the eMail is malformed.
pub(crate) fn subject(mail: &[u8]) -> Option<Option<String>> {
    INIT.call_once(|| unsafe { ffi::g_mime_init() });

    unsafe {
        let stream =
            ffi::g_mime_stream_mem_new_with_buffer(mail.as_ptr() as *const _, mail.len() as _);
        let parser = ffi::g_mime_parser_new_with_stream(stream);
        let message = ffi::g_mime_parser_construct_message(parser, std::ptr::null_mut());

        let result = if message.is_null() {
            None
        } else {
            let subj = ffi::g_mime_message_get_subject(message);
            let out = if subj.is_null() {
                None
            } else {
                Some(CStr::from_ptr(subj).to_string_lossy().into_owned())
            };
            ffi::g_object_unref(message as *mut c_void);
            Some(out)
        };

        ffi::g_object_unref(parser as *mut c_void);
        ffi::g_object_unref(stream as *mut c_void);

        result
    }
}
