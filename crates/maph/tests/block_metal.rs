#[test]
fn emit_block_pair_metal_source() {
    let src = maph::search::kernel::block_pair_metal_source();
    std::fs::write("/tmp/block_pair_grid.metal", src).unwrap();
}
