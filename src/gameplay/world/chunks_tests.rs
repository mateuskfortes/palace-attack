use super::*;

#[test]
fn address_maps_chunk_edges_to_expected_slots() {
    assert_eq!(address(UVec2::new(15, 15)), (UVec2::ZERO, 255));
    assert_eq!(address(UVec2::new(16, 0)), (UVec2::new(1, 0), 0));
    assert_eq!(address(UVec2::new(31, 31)), (UVec2::ONE, 255));
}
