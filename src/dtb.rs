use core::slice;

/// # Safety
/// `dtb_ptr` must be a valid, readable pointer to a Device Tree Blob in memory.
pub unsafe fn dtb_len(dtb_ptr: *const u8) -> Option<usize> {
    if dtb_ptr.is_null() {
        return None;
    }

    // Read the first 8 bytes (magic + totalsize)
    let header = unsafe { slice::from_raw_parts(dtb_ptr, 8) };

    let magic = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
    if magic != 0xd00d_feed {
        return None; // Invalid DTB magic number
    }

    let totalsize = u32::from_be_bytes([header[4], header[5], header[6], header[7]]);
    Some(totalsize as usize)
}
