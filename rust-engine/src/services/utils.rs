fn calc_geo_boost(
    user_lat: f64,
    user_lon: f64,
    venue_lat: Option<f64>,
    venue_lon: Option<f64>,
) -> f64 {
    match (venue_lat, venue_lon) {
        (Some(vlat), Some(vlon)) => {
            let d = haversine(user_lat, user_lon, vlat, vlon);
            if d < 5.0 {
                0.3
            } else if d < 20.0 {
                0.15
            } else {
                0.0
            }
        }
        _ => 0.1,
    }
}

fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0;
    let (dlat, dlon) = ((lat2 - lat1).to_radians(), (lon2 - lon1).to_radians());
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlon / 2.0).sin().powi(2);
    r * 2.0 * a.sqrt().atan2((1.0 - a).sqrt())
}
