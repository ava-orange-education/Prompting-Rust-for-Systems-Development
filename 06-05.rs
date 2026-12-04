mod ffi {
    use std::os::raw::{c_char, c_int, c_void};

    #[repr(C)]
    pub struct CompressorState {
        _private: [u8; 0],
    }

    extern "C" {
        // SAFETY: Must be called before any other compression operations.
        // Returns NULL on allocation failure.
        pub fn compressor_create() -> *mut CompressorState;

        // SAFETY: state must be a valid pointer returned from compressor_create
        // and not previously freed. After calling, state is freed and must not be used.
        pub fn compressor_destroy(state: *mut CompressorState);

        // SAFETY: state must be valid, input must point to at least input_len bytes
        // of valid memory, output must point to a buffer of at least output_capacity bytes.
        // Returns the number of bytes written to output, or -1 on error.
        pub fn compressor_compress(
            state: *mut CompressorState,
            input: *const u8,
            input_len: usize,
            output: *mut u8,
            output_capacity: usize,
        ) -> c_int;
    }
}
