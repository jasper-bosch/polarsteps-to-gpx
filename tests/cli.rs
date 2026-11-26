//! End-to-end tests that run the compiled `polarsteps-to-gpx` binary.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use gpx::{Gpx, GpxVersion};
use serde_json::json;
use tempfile::TempDir;

const BIN: &str = env!("CARGO_BIN_EXE_polarsteps-to-gpx");

/// Two locations, deliberately out of chronological order.
fn sample_locations() -> String {
    json!({
        "locations": [
            { "lat": 53.0, "lon": 5.0, "time": 2_000_000 },
            { "lat": 52.0, "lon": 4.0, "time": 1_000_000 },
        ]
    })
    .to_string()
}

fn run_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(BIN)
        .args(args)
        .current_dir(dir)
        .output()
        .expect("failed to run binary")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read_gpx(path: &Path) -> Gpx {
    let file = fs::File::open(path).expect("output file should exist");
    gpx::read(file).expect("output should be valid GPX")
}

fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "expected success, got {:?}\nstderr: {}",
        output.status,
        stderr(output)
    );
}

fn assert_failure(output: &Output) {
    assert_eq!(
        output.status.code(),
        Some(1),
        "expected exit code 1\nstdout: {}\nstderr: {}",
        stdout(output),
        stderr(output)
    );
}

#[test]
fn writes_a_gpx_file_with_a_single_sorted_track() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("trip.json"), sample_locations()).unwrap();

    let output = run_in(
        dir.path(),
        &["--input", "trip.json", "--output", "trip.gpx"],
    );

    assert_success(&output);
    let gpx = read_gpx(&dir.path().join("trip.gpx"));
    assert_eq!(gpx.version, GpxVersion::Gpx11);
    assert_eq!(gpx.creator.as_deref(), Some("polarsteps-to-gpx"));
    assert_eq!(gpx.tracks.len(), 1);
    assert_eq!(gpx.tracks[0].segments.len(), 1);

    let points: Vec<(f64, f64, i64)> = gpx.tracks[0].segments[0]
        .points
        .iter()
        .map(|p| {
            let t: time::OffsetDateTime = p.time.unwrap().into();
            (p.point().y(), p.point().x(), t.unix_timestamp())
        })
        .collect();
    assert_eq!(
        points,
        vec![(52.0, 4.0, 1_000_000), (53.0, 5.0, 2_000_000)],
        "points should be (lat, lon, time) in chronological order"
    );
}

#[test]
fn reports_point_count_and_output_path() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("trip.json"), sample_locations()).unwrap();

    let output = run_in(dir.path(), &["-i", "trip.json", "-o", "out.gpx"]);

    assert_success(&output);
    assert_eq!(stdout(&output), "2 points written to out.gpx\n");
}

#[test]
fn defaults_output_to_input_path_with_gpx_extension() {
    let dir = TempDir::new().unwrap();
    fs::create_dir(dir.path().join("spain")).unwrap();
    fs::write(dir.path().join("spain/trip.json"), sample_locations()).unwrap();

    let output = run_in(dir.path(), &["-i", "spain/trip.json"]);

    assert_success(&output);
    assert!(dir.path().join("spain/trip.gpx").is_file());
}

#[test]
fn defaults_input_to_locations_json() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("locations.json"), sample_locations()).unwrap();

    let output = run_in(dir.path(), &[]);

    assert_success(&output);
    assert_eq!(stdout(&output), "2 points written to locations.gpx\n");
    assert!(dir.path().join("locations.gpx").is_file());
}

#[test]
fn overwrites_an_existing_output_file() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("locations.json"), sample_locations()).unwrap();
    fs::write(dir.path().join("locations.gpx"), "stale contents").unwrap();

    let output = run_in(dir.path(), &[]);

    assert_success(&output);
    let gpx = read_gpx(&dir.path().join("locations.gpx"));
    assert_eq!(gpx.tracks[0].segments[0].points.len(), 2);
}

#[test]
fn writes_an_empty_track_for_an_empty_locations_array() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("locations.json"), r#"{ "locations": [] }"#).unwrap();

    let output = run_in(dir.path(), &[]);

    assert_success(&output);
    assert_eq!(stdout(&output), "0 points written to locations.gpx\n");
    let gpx = read_gpx(&dir.path().join("locations.gpx"));
    assert_eq!(gpx.tracks[0].segments[0].points, []);
}

#[test]
fn fails_when_input_file_does_not_exist() {
    let dir = TempDir::new().unwrap();

    let output = run_in(dir.path(), &["-i", "missing.json"]);

    assert_failure(&output);
    assert!(
        stderr(&output).contains("missing.json"),
        "{}",
        stderr(&output)
    );
    assert!(!dir.path().join("missing.gpx").exists());
}

#[test]
fn fails_on_invalid_json_without_writing_output() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("locations.json"), "{ not json").unwrap();

    let output = run_in(dir.path(), &[]);

    assert_failure(&output);
    assert!(!dir.path().join("locations.gpx").exists());
}

#[test]
fn fails_when_json_has_no_locations_without_writing_output() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("trip.json"), r#"{ "trip": {} }"#).unwrap();

    let output = run_in(dir.path(), &["-i", "trip.json"]);

    assert_failure(&output);
    assert!(stderr(&output).contains("locations"), "{}", stderr(&output));
    assert!(!dir.path().join("trip.gpx").exists());
}

#[test]
fn fails_when_output_cannot_be_created() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("locations.json"), sample_locations()).unwrap();

    let output = run_in(dir.path(), &["-o", "no-such-dir/out.gpx"]);

    assert_failure(&output);
    assert!(
        stderr(&output).contains("no-such-dir/out.gpx"),
        "{}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "");
}

#[test]
fn help_describes_the_arguments() {
    let dir = TempDir::new().unwrap();

    let output = run_in(dir.path(), &["--help"]);

    assert_success(&output);
    let help = stdout(&output);
    assert!(
        help.contains("Path to the input locations.json file"),
        "{help}"
    );
    assert!(help.contains("Path to the output .gpx file"), "{help}");
}
