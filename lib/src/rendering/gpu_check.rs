use iso_engine::gpu::GpuSuite;

/// The window the checks that draw run in, and the environment variables CI sets for them.
pub const SUITE: GpuSuite = GpuSuite {
    child: "ARMADA_GPU_SUITE",
    required: "ARMADA_GPU_REQUIRED",
    ..GpuSuite::DEFAULT
};

#[cfg(test)]
#[path = "gpu_check.test.rs"]
mod tests;
