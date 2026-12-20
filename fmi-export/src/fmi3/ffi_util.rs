//! Helpers for turning C (pointer, length) pairs into Rust slices.
//!
//! The FMI C API allows a NULL pointer when the length is 0 (for example
//! `fmi3SetDebugLogging(instance, true, 0, NULL)`), but `slice::from_raw_parts`
//! requires a non-null pointer even for empty slices. Passing NULL is undefined
//! behaviour and aborts debug builds.

/// Build a shared slice, treating a NULL pointer or a zero length as empty.
///
/// # Safety
/// When `ptr` is non-null and `len > 0`, the usual `slice::from_raw_parts` rules apply.
#[inline(always)]
pub unsafe fn raw_slice<'a, T>(ptr: *const T, len: usize) -> &'a [T] {
    if ptr.is_null() || len == 0 {
        &[]
    } else {
        unsafe { ::std::slice::from_raw_parts(ptr, len) }
    }
}

/// Build a mutable slice, treating a NULL pointer or a zero length as empty.
///
/// # Safety
/// When `ptr` is non-null and `len > 0`, the usual `slice::from_raw_parts_mut` rules apply.
#[inline(always)]
pub unsafe fn raw_slice_mut<'a, T>(ptr: *mut T, len: usize) -> &'a mut [T] {
    if ptr.is_null() || len == 0 {
        &mut []
    } else {
        unsafe { ::std::slice::from_raw_parts_mut(ptr, len) }
    }
}
