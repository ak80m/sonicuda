#include "cuda_api.h"

#include <cuda_runtime.h>

__global__ void add_one_kernel(
    const float* input,
    float* output,
    size_t count
) {
    const size_t index =
        static_cast<size_t>(blockIdx.x) * blockDim.x
        + threadIdx.x;

    if (index < count) {
        output[index] = input[index] + 1.0f;
    }
}

extern "C" int sonicuda_add_one(
    const float* input,
    float* output,
    size_t count
) {
    constexpr unsigned int threads_per_block = 256;
    const unsigned int blocks =
        static_cast<unsigned int>(
            (count + threads_per_block - 1) / threads_per_block
        );

    if (input == nullptr || output == nullptr || count == 0) {
        return 1;
    }

    float* device_input = nullptr;
    float* device_output = nullptr;

    int result = 2;

    const size_t bytes = count * sizeof(float);

    cudaError_t error;

    // Allocate device input.
    error = cudaMalloc(&device_input, bytes);
    if (error != cudaSuccess) {
        goto cleanup;
    }

    // Allocate device output.
    error = cudaMalloc(&device_output, bytes);
    if (error != cudaSuccess) {
        goto cleanup;
    }

    // Copy input from host to device.
    error = cudaMemcpy(
        device_input,
        input,
        bytes,
        cudaMemcpyHostToDevice
    );

    if (error != cudaSuccess) {
        goto cleanup;
    }

    // Launch kernel.
    

    

    add_one_kernel<<<blocks, threads_per_block>>>(
        device_input,
        device_output,
        count
    );

    // Check launch configuration and execution errors.
    error = cudaGetLastError();
    if (error != cudaSuccess) {
        goto cleanup;
    }

    error = cudaDeviceSynchronize();
    if (error != cudaSuccess) {
        goto cleanup;
    }

    // Copy result back to host.
    error = cudaMemcpy(
        output,
        device_output,
        bytes,
        cudaMemcpyDeviceToHost
    );

    if (error != cudaSuccess) {
        goto cleanup;
    }

    result = 0;

cleanup:
    if (device_output != nullptr) {
        cudaFree(device_output);
    }

    if (device_input != nullptr) {
        cudaFree(device_input);
    }

    return result;
}