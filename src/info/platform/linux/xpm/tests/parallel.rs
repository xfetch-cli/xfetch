use super::super::parallel::map;

#[test]
fn maps_small_input_sequentially() {
    let items: Vec<usize> = (0..16).collect();
    assert_eq!(map(&items, |value| value + 1), (1..17).collect::<Vec<_>>());
}

#[test]
fn maps_large_input_in_parallel_preserving_order() {
    let items: Vec<usize> = (0..512).collect();
    let mapped = map(&items, |value| value * 3);
    assert_eq!(
        mapped,
        items.iter().map(|value| value * 3).collect::<Vec<_>>()
    );
}
