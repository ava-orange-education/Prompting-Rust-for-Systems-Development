use std::fmt;

#[derive(Debug)]
pub enum CompressError {
    CompressionFailed,
    OutputBufferTooSmall,
    InitializationFailed,
}

impl fmt::Display for CompressError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CompressError::CompressionFailed => write!(f, "compression operation failed"),
            CompressError::OutputBufferTooSmall => write!(f, "output buffer too small"),
            CompressError::InitializationFailed => write!(f, "failed to initialize compressor"),
        }
    }
}

impl std::error::Error for CompressError {}

pub struct Compressor {
    state: *mut ffi::CompressorState,
}

impl Compressor {
    pub fn new() -> Result<Self, CompressError> {
        // SAFETY: compressor_create returns NULL on failure, which we check.
        // A non-null return is a valid state pointer that we own.
        let state = unsafe { ffi::compressor_create() };

        if state.is_null() {
            return Err(CompressError::InitializationFailed);
        }

        Ok(Compressor { state })
    }

    pub fn compress(&mut self, input: &[u8]) -> Result<Vec<u8>, CompressError> {
        // Estimate compressed size: typically smaller than input, but allocate
        // the same size to be safe. If this is insufficient, the library tells us.
        let mut output = Vec::with_capacity(input.len());

        // SAFETY:
        // - self.state is valid (non-null, created by compressor_create)
        // - input.as_ptr() and input.len() describe a valid slice
        // - output.as_mut_ptr() and output.capacity() describe a valid buffer
        // - We check the return value before assuming output was written
        let result = unsafe {
            ffi::compressor_compress(
                self.state,
                input.as_ptr(),
                input.len(),
                output.as_mut_ptr(),
                output.capacity(),
            )
        };

        if result < 0 {
            return Err(CompressError::CompressionFailed);
        }

        // SAFETY: The C function wrote `result` bytes to output.
        // We trust the C library to have written exactly this many initialized bytes.
        unsafe {
            output.set_len(result as usize);
        }

        Ok(output)
    }
}

impl Drop for Compressor {
    fn drop(&mut self) {
        // SAFETY: self.state is valid and has not been freed yet.
        // After this call, state is invalid, but we are being dropped
        // so no further access is possible.
        unsafe {
            ffi::compressor_destroy(self.state);
        }
    }
}

// SAFETY: CompressorState is an opaque C struct. The C library documentation
// states that each compressor instance is independent and thread-safe as long
// as no two threads call methods on the same instance concurrently. We hold
// state as *mut to prevent automatic Send, and must explicitly implement Send.
// This is safe because Compressor requires &mut self for compress, preventing
// concurrent access.
unsafe impl Send for Compressor {}
