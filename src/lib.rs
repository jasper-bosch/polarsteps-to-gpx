use anyhow::{Context, Result};
use geo_types::Point;
use gpx::{TrackSegment, Waypoint};

pub struct Route {
    pub track: TrackSegment,
}

impl Route {
    /// # Errors
    /// - If the JSON has no `locations` array.
    /// - If latitude, longitude, or time cannot be parsed from the JSON.
    pub fn from_json(json: &serde_json::Value) -> Result<Self> {
        let mut trkseg = TrackSegment::new();
        let locations = json["locations"]
            .as_array()
            .context("No `locations` array in the JSON. Is this a Polarsteps locations.json?")?;

        let mut points: Vec<Waypoint> = vec![];
        for point in locations {
            let mut new_point = Waypoint::new(Point::new(
                point["lon"].as_f64().context("Can't parse longitude")?,
                point["lat"].as_f64().context("Can't parse latitude")?,
            ));

            // Polarsteps stores timestamp as a Unix timestamp.
            let t = point["time"]
                .as_f64()
                .context(format!("Can't parse time as f64: {}", point["time"]))?;
            let duration =
                time::Duration::checked_seconds_f64(t).context("Timestamp out of range")?;
            // Round to milliseconds: an f64 can't hold a current timestamp to the nanosecond.
            let millis = (duration.whole_nanoseconds() + 500_000).div_euclid(1_000_000);
            let timestamp = time::OffsetDateTime::from_unix_timestamp_nanos(millis * 1_000_000)?;
            new_point.time = Some(timestamp.into());

            points.push(new_point);
        }

        // Waypoints are not guaranteed to be in chronological order in the .json file.
        points.sort_by_key(|p| p.time);

        trkseg.points = points;

        Ok(Self { track: trkseg })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn timestamps(route: &Route) -> Vec<i64> {
        route
            .track
            .points
            .iter()
            .map(|p| {
                let t: time::OffsetDateTime = p.time.unwrap().into();
                t.unix_timestamp()
            })
            .collect()
    }

    #[test]
    fn sorts_out_of_order_waypoints_chronologically() {
        let input = json!({
            "locations": [
                { "lat": 52.0, "lon": 4.0, "time": 1_000_000 },
                { "lat": 53.0, "lon": 5.0, "time":   500_000 },
                { "lat": 54.0, "lon": 6.0, "time": 1_500_000 },
            ]
        });

        let route = Route::from_json(&input).unwrap();

        assert_eq!(timestamps(&route), vec![500_000, 1_000_000, 1_500_000]);
    }

    #[test]
    fn errors_when_locations_key_is_missing() {
        let input = json!({ "trip": { "name": "Spain" } });

        let err = Route::from_json(&input).err().expect("expected an error");

        assert!(err.to_string().contains("locations"), "got: {err}");
    }

    #[test]
    fn errors_when_locations_is_not_an_array() {
        let input = json!({ "locations": { "lat": 52.0, "lon": 4.0 } });

        assert!(Route::from_json(&input).is_err());
    }

    #[test]
    fn accepts_an_empty_locations_array() {
        let input = json!({ "locations": [] });

        let route = Route::from_json(&input).unwrap();

        assert_eq!(route.track.points, [] as [gpx::Waypoint; 0]);
    }

    #[test]
    fn parses_float_timestamps() {
        let input = json!({
            "locations": [
                { "lat": 0.0, "lon": 2.0, "time": 1_777_557_266.193 },
                { "lat": 0.0, "lon": 1.0, "time": 1_000_000.75 },
                { "lat": 0.0, "lon": 0.0, "time": 1_000_000.25 },
                { "lat": 0.0, "lon": -1.0, "time": -0.25 },
                { "lat": 0.0, "lon": -2.0, "time": -1.0006 },
                { "lat": 0.0, "lon": 3.0, "time": 0.9996 },
            ]
        });

        let route = Route::from_json(&input).unwrap();
        let points: Vec<_> = route
            .track
            .points
            .iter()
            .map(|p| {
                let timestamp: time::OffsetDateTime = p.time.unwrap().into();
                (p.point().x(), timestamp.unix_timestamp_nanos())
            })
            .collect();
        assert_eq!(
            points,
            vec![
                (-2.0, -1_001_000_000),
                (-1.0, -250_000_000),
                (3.0, 1_000_000_000),
                (0.0, 1_000_000_250_000_000),
                (1.0, 1_000_000_750_000_000),
                (2.0, 1_777_557_266_193_000_000),
            ]
        );
    }

    #[test]
    fn maps_lon_to_x_and_lat_to_y() {
        let input = json!({
            "locations": [{ "lat": 52.37, "lon": 4.89, "time": 1_000_000 }]
        });

        let route = Route::from_json(&input).unwrap();

        let point = route.track.points[0].point();
        assert_eq!(point.x(), 4.89, "longitude should be x");
        assert_eq!(point.y(), 52.37, "latitude should be y");
    }

    #[test]
    fn keeps_coordinates_with_their_timestamp_when_sorting() {
        let input = json!({
            "locations": [
                { "lat": 52.0, "lon": 4.0, "time": 2_000_000 },
                { "lat": 53.0, "lon": 5.0, "time": 1_000_000 },
            ]
        });

        let route = Route::from_json(&input).unwrap();

        let coords: Vec<(f64, f64)> = route
            .track
            .points
            .iter()
            .map(|p| (p.point().y(), p.point().x()))
            .collect();
        assert_eq!(coords, vec![(53.0, 5.0), (52.0, 4.0)]);
    }

    #[test]
    fn sets_only_the_time_on_each_waypoint() {
        let input = json!({
            "locations": [{ "lat": 52.0, "lon": 4.0, "time": 1_000_000 }]
        });

        let route = Route::from_json(&input).unwrap();

        let mut expected = Waypoint::new(Point::new(4.0, 52.0));
        expected.time = Some(
            time::OffsetDateTime::from_unix_timestamp(1_000_000)
                .unwrap()
                .into(),
        );
        assert_eq!(route.track.points, vec![expected]);
    }

    fn assert_error_contains(input: &serde_json::Value, needle: &str) {
        let err = Route::from_json(input).err().expect("expected an error");
        let message = format!("{err:#}");
        assert!(
            message.contains(needle),
            "expected {needle:?} in: {message}"
        );
    }

    #[test]
    fn errors_when_longitude_is_missing() {
        let input = json!({ "locations": [{ "lat": 52.0, "time": 1_000_000 }] });

        assert_error_contains(&input, "longitude");
    }

    #[test]
    fn errors_when_latitude_is_missing() {
        let input = json!({ "locations": [{ "lon": 4.0, "time": 1_000_000 }] });

        assert_error_contains(&input, "latitude");
    }

    #[test]
    fn errors_when_time_is_missing() {
        let input = json!({ "locations": [{ "lat": 52.0, "lon": 4.0 }] });

        assert_error_contains(&input, "time");
    }

    #[test]
    fn errors_when_coordinates_are_not_numbers() {
        let input = json!({
            "locations": [{ "lat": "52.0", "lon": "4.0", "time": 1_000_000 }]
        });

        assert!(Route::from_json(&input).is_err());
    }

    #[test]
    fn error_for_unparseable_time_includes_the_value() {
        let input = json!({
            "locations": [{ "lat": 52.0, "lon": 4.0, "time": "yesterday" }]
        });

        assert_error_contains(&input, "yesterday");
    }

    #[test]
    fn errors_when_timestamp_is_out_of_range() {
        let input = json!({
            "locations": [{ "lat": 52.0, "lon": 4.0, "time": 1e18 }]
        });

        assert!(Route::from_json(&input).is_err());
    }

    #[test]
    fn one_bad_location_fails_the_whole_route() {
        let input = json!({
            "locations": [
                { "lat": 52.0, "lon": 4.0, "time": 1_000_000 },
                { "lat": 53.0, "time": 2_000_000 },
            ]
        });

        assert!(Route::from_json(&input).is_err());
    }
}
