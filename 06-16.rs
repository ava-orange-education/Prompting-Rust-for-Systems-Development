mod ffi {
    use std::os::raw::c_char;

    #[repr(C)]
    pub struct Hashtable {
        _private: [u8; 0],
    }

    extern "C" {
        // SAFETY: Returns NULL on allocation failure. Caller must free with hashtable_destroy.
        pub fn hashtable_create(initial_capacity: usize) -> *mut Hashtable;

        // SAFETY: table must be valid and not previously freed.
        pub fn hashtable_destroy(table: *mut Hashtable);

        // SAFETY: table must be valid, key must point to a null-terminated string.
        // Returns 0 on success, -1 on failure. Copies the key, does not take ownership.
        pub fn hashtable_insert(
            table: *mut Hashtable,
            key: *const c_char,
            value: *mut std::os::raw::c_void,
        ) -> std::os::raw::c_int;

        // SAFETY: table must be valid, key must point to a null-terminated string.
        // Returns NULL if key not found. Returned pointer remains valid until removed or table destroyed.
        pub fn hashtable_get(
            table: *mut Hashtable,
            key: *const c_char,
        ) -> *mut std::os::raw::c_void;

        // SAFETY: table must be valid, key must point to a null-terminated string.
        // Returns the removed value, or NULL if key not found. Caller must free the value if needed.
        pub fn hashtable_remove(
            table: *mut Hashtable,
            key: *const c_char,
        ) -> *mut std::os::raw::c_void;
    }
}
