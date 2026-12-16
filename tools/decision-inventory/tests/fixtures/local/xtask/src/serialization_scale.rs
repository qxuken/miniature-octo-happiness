#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn axes_are_not_interchangeable() {
        assert_eq!(Axis::Breadth.name(), "breadth");
        assert_eq!(Axis::History.name(), "history");
    }
}
