#[test]
fn emit_block_metal_sources() {
    std::fs::write(
        "/tmp/block_pair_grid.metal",
        maph::search::kernel::block_pair_metal_source(),
    )
    .unwrap();
    std::fs::write(
        "/tmp/block_signs.metal",
        maph::search::kernel::block_signs_metal_source(),
    )
    .unwrap();
}
