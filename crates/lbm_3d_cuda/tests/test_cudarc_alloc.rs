use cudarc::driver::sys::CUdevice_attribute;
use gororoba_gpu_cuda::Context;
use lbm_3d_cuda::sparse::{SparseBrickMap, SparseLbmSolver, SparseMemoryMode};
use lbm_3d_cuda::unified_runner::UnifiedInt8Runner;

#[test]
fn test_alloc() {
    let Ok(cuda) = Context::with_default_device() else {
        return;
    };
    let ctx = cuda.raw();
    let _ = unsafe { ctx.alloc_unified::<u8>(10, false) };
}

/// Builds an all-active sparse map of `nx * 8 * 8` cells and steps it once in
/// `mode`; on a device without concurrent managed access, checks that the
/// constructor refuses the mode through the capability check.
fn managed_mode_smoke(nx: usize, mode: SparseMemoryMode) {
    let Ok(cuda) = Context::with_default_device() else {
        return;
    };
    let ctx = cuda.raw().clone();
    let concurrent = ctx
        .attribute(CUdevice_attribute::CU_DEVICE_ATTRIBUTE_CONCURRENT_MANAGED_ACCESS)
        .expect("query concurrent managed access");
    let stream = cuda.default_stream();
    let mask = vec![1u8; nx * 8 * 8];
    let d_mask = stream.clone_htod(&mask).expect("upload test mask");
    let map = SparseBrickMap::new_from_geometry(ctx.clone(), stream.clone(), nx, 8, 8, &d_mask)
        .expect("build sparse map");
    let built = SparseLbmSolver::new_with_mode(map, mode);
    if concurrent == 0 {
        let err = built
            .err()
            .expect("a managed mode must be refused without concurrent managed access");
        assert!(
            format!("{err:#}").contains("needs concurrent managed access"),
            "refused for another reason: {err:#}"
        );
        return;
    }
    let mut solver = built.expect("managed sparse solver");
    assert_eq!(solver.memory_mode(), mode);
    solver.evolve(1).expect("managed sparse evolve");
}

#[test]
fn test_sparse_managed_mode_smoke() {
    managed_mode_smoke(8, SparseMemoryMode::ManagedUnifiedPrefetch);
}

#[test]
fn test_sparse_managed_tiled_mode_smoke() {
    managed_mode_smoke(16, SparseMemoryMode::ManagedUnifiedTilePrefetch);
}

/// Builds a unified INT8 runner on an `8^3` grid; on a device without
/// concurrent managed access, checks that the constructor refuses it through
/// the capability check.
#[test]
fn test_unified_runner_capability() {
    let Ok(cuda) = Context::with_default_device() else {
        return;
    };
    let concurrent = cuda
        .raw()
        .attribute(CUdevice_attribute::CU_DEVICE_ATTRIBUTE_CONCURRENT_MANAGED_ACCESS)
        .expect("query concurrent managed access");
    let built = UnifiedInt8Runner::new(8, 8, 8, 0.6);
    if concurrent == 0 {
        let err = built
            .err()
            .expect("the unified runner must be refused without concurrent managed access");
        assert!(
            format!("{err:#}").contains("needs concurrent managed access"),
            "refused for another reason: {err:#}"
        );
        return;
    }
    built.expect("unified INT8 runner");
}
