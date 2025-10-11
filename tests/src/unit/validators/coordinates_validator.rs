#[cfg(test)]
mod unit_tests {
    use domain::validators::coordinates_validator::are_coordinates_valid;

    #[test]
    fn test_valid_coordinates() {
        assert_eq!(are_coordinates_valid(0.0, 0.0), true);
        assert_eq!(are_coordinates_valid(1.0, 1.0), true);
        assert_eq!(are_coordinates_valid(0.1, 0.1), true);
        assert_eq!(are_coordinates_valid(0.1, -0.1), true);
        assert_eq!(are_coordinates_valid(-0.1, 0.1), true);
        assert_eq!(are_coordinates_valid(-0.1, -0.1), true);
        assert_eq!(are_coordinates_valid(0.0, -180.0), true);
        assert_eq!(are_coordinates_valid(0.0, 180.0), true);
        assert_eq!(are_coordinates_valid(-90.0, 0.0), true);
        assert_eq!(are_coordinates_valid(90.0, 0.0), true);
        assert_eq!(are_coordinates_valid(90.0, 90.0), true);
        assert_eq!(are_coordinates_valid(90.0, 180.0), true);
        assert_eq!(are_coordinates_valid(90.0, -180.0), true);
        assert_eq!(are_coordinates_valid(-90.0, 180.0), true);
        assert_eq!(are_coordinates_valid(-90.0, -180.0), true);
    }

    #[test]
    fn test_invalid_coordinates() {
        assert_eq!(are_coordinates_valid(0.0, -180.1), false);
        assert_eq!(are_coordinates_valid(0.0, 180.1), false);
        assert_eq!(are_coordinates_valid(-90.1, 0.0), false);
        assert_eq!(are_coordinates_valid(90.1, 0.0), false);
        assert_eq!(are_coordinates_valid(90.1, 90.0), false);
        assert_eq!(are_coordinates_valid(90.1, 180.0), false);
        assert_eq!(are_coordinates_valid(90.1, -180.0), false);
        assert_eq!(are_coordinates_valid(-90.1, 180.0), false);
        assert_eq!(are_coordinates_valid(-90.1, -180.0), false);
        assert_eq!(are_coordinates_valid(90.0, 180.1), false);
        assert_eq!(are_coordinates_valid(90.0, -180.1), false);
        assert_eq!(are_coordinates_valid(-90.0, 180.1), false);
        assert_eq!(are_coordinates_valid(-90.0, -180.1), false);
        assert_eq!(are_coordinates_valid(90.1, 180.1), false);
        assert_eq!(are_coordinates_valid(90.1, -180.1), false);
        assert_eq!(are_coordinates_valid(-90.1, 180.1), false);
        assert_eq!(are_coordinates_valid(-90.1, -180.1), false);
        assert_eq!(are_coordinates_valid(0.0, 12345.6), false);
        assert_eq!(are_coordinates_valid(12345.6, 0.0), false);
        assert_eq!(are_coordinates_valid(0.0, -12345.6), false);
        assert_eq!(are_coordinates_valid(-12345.6, 0.0), false);
        assert_eq!(are_coordinates_valid(12345.6, 12345.6), false);
        assert_eq!(are_coordinates_valid(-12345.6, 12345.6), false);
        assert_eq!(are_coordinates_valid(12345.6, -12345.6), false);
        assert_eq!(are_coordinates_valid(-12345.6, -12345.6), false);
    }
}
