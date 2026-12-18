#[test]
fn emit_block_metal_sources() {
    for dim in [36, 39, 47, 48] {
        std::fs::write(
            format!("/tmp/block_pair_grid_{dim}.metal"),
            maph::search::kernel::block_pair_metal_source(dim),
        )
        .unwrap();
        std::fs::write(
            format!("/tmp/block_signs_{dim}.metal"),
            maph::search::kernel::block_signs_metal_source(dim),
        )
        .unwrap();
    }
    // keep the old fixed paths as aliases for the 48-limb check scripts
    let _ = std::fs::copy(
        "/tmp/block_pair_grid_48.metal",
        "/tmp/block_pair_grid.metal",
    );
    let _ = std::fs::copy("/tmp/block_signs_48.metal", "/tmp/block_signs.metal");
}
