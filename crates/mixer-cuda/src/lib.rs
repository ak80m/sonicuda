#[derive(Debug, PartialEq, Eq)]
pub enum CudaError {
    LengthMismatch,
    RuntimeError(i32),
}

unsafe extern "C" {
    unsafe fn sonicuda_add_one(input: *const f32, output: *mut f32, count: usize) -> i32;
}

/// Adds 1.0 to every input element using the CUDA GPU.
pub fn add_one(input: &[f32], output: &mut [f32]) -> Result<(), CudaError> {
    if input.len() != output.len() {
        return Err(CudaError::LengthMismatch);
    }

    if input.is_empty() {
        return Ok(());
    }

    let result = unsafe { sonicuda_add_one(input.as_ptr(), output.as_mut_ptr(), input.len()) };

    match result {
        0 => Ok(()),
        error => Err(CudaError::RuntimeError(error)),
    }
}
