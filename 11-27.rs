// Copying approach
fn transform_data(input: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len());
    for &byte in input {
        output.push(transform_byte(byte));
    }
    output
}

// Zero-copy approach (if semantics allow)
fn transform_data_inplace(buffer: &mut [u8]) {
    for byte in buffer {
        *byte = transform_byte(*byte);
    }
}
