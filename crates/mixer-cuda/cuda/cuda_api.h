#ifndef SONICUDA_CUDA_API_H
#define SONICUDA_CUDA_API_H

#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/**
 * Adds 1.0f to every input element.
 *
 * input:  Host pointer to input samples.
 * output: Host pointer to output samples.
 * count:  Number of elements.
 *
 * Returns:
 *   0 = success
 *   1 = invalid arguments
 *   2 = CUDA error
 */
int sonicuda_add_one(
    const float* input,
    float* output,
    size_t count
);

#ifdef __cplusplus
}
#endif

#endif