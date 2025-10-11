#[cfg(test)]
mod unit_tests {
    use domain::entities::coordinates::{Coordinates, Latitude, Longitude};

    #[test]
    fn test_haversine_same() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "0.0");
    }

    #[test]
    fn test_haversine_1_degree_longitude() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(46.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "78.6");
    }

    #[test]
    fn test_haversine_1_degree_latitude() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(46.0).unwrap(), Longitude::new(45.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "111.2");
    }

    #[test]
    fn test_haversine_1_degree_both() {
        let coord_a = Coordinates::new(Latitude::new(45.0).unwrap(), Longitude::new(45.0).unwrap());
        let coord_b = Coordinates::new(Latitude::new(46.0).unwrap(), Longitude::new(46.0).unwrap());
        let distance_km = coord_a.distance_km(&coord_b);
        assert_eq!(format!("{:.1}", distance_km), "135.8");
    }
}
