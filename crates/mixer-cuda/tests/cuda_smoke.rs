use mixer_cuda::{CudaError, add_one};

#[test]
fn executes_cuda_kernel() {
    let input = [1.0_f32, 2.0, 3.0, 4.0];
    let mut output = [0.0_f32; 4];

    let result = add_one(&input, &mut output);

    assert_eq!(result, Ok(()));
    assert_eq!(output, [2.0, 3.0, 4.0, 5.0]);
}

#[test]
fn rejects_mismatched_buffers() {
    let input = [1.0_f32, 2.0, 3.0];
    let mut output = [0.0_f32; 2];

    let result = add_one(&input, &mut output);

    assert_eq!(result, Err(CudaError::LengthMismatch));
}
