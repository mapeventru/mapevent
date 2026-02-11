pub fn are_coordinates_valid(latitude: f64, longitude: f64) -> bool {
    if f64::abs(latitude) > 90.0 {
        return false;
    }
    if f64::abs(longitude) > 180.0 {
        return false;
    }

    true
}
