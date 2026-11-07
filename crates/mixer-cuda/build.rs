use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    let cuda_dir = manifest_dir.join("cuda");
    //let cuda_home =
    //    PathBuf::from(env::var("CUDA_HOME").unwrap_or_else(|_| "/usr/local/cuda".to_string()));

    //let nvcc = cuda_home.join("bin/nvcc");
    let nvcc = PathBuf::from("/usr/bin/nvcc");

    let object = out_dir.join("cuda_api.o");
    let archive = out_dir.join("libsonicuda_cuda.a");

    // Compile CUDA source.
    let status = Command::new(&nvcc)
        .arg("-c")
        .arg(cuda_dir.join("cuda_api.cu"))
        .arg("-o")
        .arg(&object)
        .arg("-Xcompiler")
        .arg("-fPIC")
        .arg("-I")
        .arg(&cuda_dir)
        .status()
        .expect("Failed to execute nvcc");

    assert!(status.success(), "CUDA compilation failed");

    // Create static library.
    let status = Command::new(&nvcc)
        .arg("-lib")
        .arg(&object)
        .arg("-o")
        .arg(&archive)
        .status()
        .expect("Failed to create CUDA static library");

    assert!(status.success(), "CUDA archive creation failed");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=sonicuda_cuda");

    //println!(
    //    "cargo:rustc-link-search=native={}",
    //    cuda_home.join("lib64").display()
    //);

    println!("cargo:rustc-link-lib=dylib=cudart");
    println!("cargo:rustc-link-lib=dylib=stdc++");

    println!("cargo:rerun-if-changed=cuda/cuda_api.cu");
    println!("cargo:rerun-if-changed=cuda/cuda_api.h");
    println!("cargo:rerun-if-env-changed=CUDA_HOME");
}
