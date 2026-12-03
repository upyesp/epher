//! Graph data and the trace cursor through the facade (ADR-0006,
//! ADR-0104): core samples, the app draws, both agree on the view box.

use epher_mobile::{CurveShape, FillSide, MobileError, Session};

#[test]
fn a_source_samples_into_renderable_data() {
    let session = Session::new().expect("the worker thread starts");
    let graph = session
        .graph(vec!["x^2".to_string()], 40)
        .expect("x^2 samples");
    let curves = graph.curves();
    assert_eq!(curves.len(), 1);
    let curve = &curves[0];
    assert_eq!(curve.source, "x^2");
    assert_eq!(curve.caption, "y = x^2");
    assert_eq!(curve.shape, CurveShape::Cartesian);
    assert_eq!(curve.fill, None);
    // The default domain is -10..10, sampled at both ends.
    assert_eq!(curve.x_min, -10.0);
    assert_eq!(curve.x_max, 10.0);
    assert_eq!(curve.samples.len(), 40);
    assert!((curve.samples[0].x + 10.0).abs() < 1e-9);
    assert!((curve.samples[0].y - 100.0).abs() < 1e-9);
    assert_eq!(graph.view_box().width, 640.0);
    assert_eq!(graph.view_box().height, 400.0);
}

#[test]
fn sampling_runs_against_the_session_environment() {
    let session = Session::new().expect("the worker thread starts");
    // A user definition lives in the session's function table, which the
    // sampler's child environment shares: this proves the plot samples
    // against this session and not a fresh one.
    let output = session.submit("def twice(x) = 2 * x".to_string()).unwrap();
    assert!(output.is_empty(), "{output}");
    let graph = session
        .graph(vec!["twice(x)".to_string()], 3)
        .expect("twice(x) samples");
    let curve = &graph.curves()[0];
    assert_eq!(curve.samples.len(), 3);
    assert!((curve.samples[0].y + 20.0).abs() < 1e-9);
    assert!((curve.samples[2].y - 20.0).abs() < 1e-9);
}

#[test]
fn a_domain_override_and_a_fill_survive_the_crossing() {
    let session = Session::new().expect("the worker thread starts");
    let graph = session
        .graph(vec!["y <= x^2 from 0 to 4".to_string()], 5)
        .expect("a filled curve samples");
    let curve = &graph.curves()[0];
    assert_eq!(curve.x_min, 0.0);
    assert_eq!(curve.x_max, 4.0);
    assert_eq!(curve.fill, Some(FillSide::Below));
    assert_eq!(curve.samples.len(), 5);
}

#[test]
fn several_sources_make_several_curves() {
    let session = Session::new().expect("the worker thread starts");
    let graph = session
        .graph(vec!["x".to_string(), "sin(x)".to_string()], 10)
        .expect("both curves sample");
    assert_eq!(graph.curves().len(), 2);
    assert_eq!(graph.curves()[1].source, "sin(x)");
}

#[test]
fn the_trace_finds_the_sample_under_the_pointer() {
    let session = Session::new().expect("the worker thread starts");
    // y = x over the symmetric default domain: the middle sample sits at
    // the centre of the view box whatever the y padding is.
    let graph = session.graph(vec!["x".to_string()], 5).unwrap();
    let middle = graph
        .trace_nearest(340.0, 190.0)
        .expect("the origin sample");
    assert_eq!(middle.curve, 0);
    assert_eq!(middle.index, 2);
    assert!(middle.x.abs() < 1e-9 && middle.y.abs() < 1e-9);

    // The top-right corner is within the 100px radius of the last sample.
    let last = graph.trace_nearest(632.0, 12.0).expect("the right edge");
    assert_eq!(last.index, 4);
    assert!((last.x - 10.0).abs() < 1e-9);

    // The top-left corner is far from every sample on this line.
    assert!(graph.trace_nearest(0.0, 0.0).is_none());
}

#[test]
fn a_bad_source_is_refused_with_the_core_message() {
    let session = Session::new().expect("the worker thread starts");
    match session.graph(vec!["x^".to_string()], 0) {
        Err(MobileError::Graph { message }) => assert!(!message.is_empty()),
        Ok(graph) => panic!(
            "a parse error must cross as MobileError::Graph, got {} curves",
            graph.curves().len()
        ),
        Err(other) => panic!("unexpected error kind: {other:?}"),
    }
}

#[test]
fn an_empty_graph_has_no_geometry() {
    let session = Session::new().expect("the worker thread starts");
    let graph = session.graph(Vec::new(), 0).unwrap();
    assert!(graph.curves().is_empty());
    assert!(graph.trace_nearest(340.0, 190.0).is_none());
}
