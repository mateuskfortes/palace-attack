use super::*;

#[test]
fn address_maps_chunk_edges_to_expected_slots() {
    assert_eq!(address(UVec3::new(15, 0, 15)), (UVec2::ZERO, 255));
    assert_eq!(address(UVec3::new(16, 0, 0)), (UVec2::new(1, 0), 0));
    assert_eq!(address(UVec3::new(31, 0, 31)), (UVec2::ONE, 255));
    assert_eq!(
        address(UVec3::new(15, 1, 15)),
        (UVec2::ZERO, CHUNK_AREA + 255)
    );
    assert_eq!(
        address(UVec3::new(16, 255, 0)),
        (UVec2::new(1, 0), 255 * CHUNK_AREA)
    );
}
