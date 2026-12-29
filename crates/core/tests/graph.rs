//! Tests for the graph command grammar, analysis, tables, and tick steps
//! (ADR-0014), pure math, no rendering.

use epher_core::graph::{
    analyze, free_names, nice_step, parse_graph_source, project_clipped, project_mesh,
    project_point, project_surface, sample_space_curve, sample_spec, sample_surface, surface_frame,
    table_rows, zoom_window, CurveKind, Fill, InterestKind, SampledCurve, View3D,
};
use epher_core::{parse, Env, Session, Value};

fn env() -> Env {
    Env::default()
}

fn float(v: &Value) -> f64 {
    match v {
        Value::Float(f) => *f,
        other => panic!("expected float, got {other:?}"),
    }
}

fn sampled(source: &str) -> SampledCurve {
    let spec = parse_graph_source(source).unwrap();
    let samples = sample_spec(&spec, 120, &env()).unwrap();
    SampledCurve {
        source: source.to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: spec.fill,
    }
}

#[test]
fn parses_plain_cartesian_with_default_domain() {
    let spec = parse_graph_source("x ^ 2").unwrap();
    assert!(matches!(spec.kind, CurveKind::Cartesian(_)));
    assert_eq!(spec.domain, (-10.0, 10.0));
    assert_eq!(spec.fill, None);
}

#[test]
fn parses_fill_prefixes() {
    assert_eq!(
        parse_graph_source("y < x ^ 2").unwrap().fill,
        Some(Fill::Below)
    );
    assert_eq!(
        parse_graph_source("y <= x ^ 2").unwrap().fill,
        Some(Fill::Below)
    );
    assert_eq!(
        parse_graph_source("y > sin(x)").unwrap().fill,
        Some(Fill::Above)
    );
    assert_eq!(
        parse_graph_source("y >= sin(x)").unwrap().fill,
        Some(Fill::Above)
    );
    assert_eq!(parse_graph_source("x + 1").unwrap().fill, None);
}

#[test]
fn parses_domain_bounds_including_expressions() {
    let spec = parse_graph_source("x ^ 2 from -5 to 5").unwrap();
    assert_eq!(spec.domain, (-5.0, 5.0));
    let spec = parse_graph_source("sin(x) from 0 to 2*pi").unwrap();
    assert!((spec.domain.0 - 0.0).abs() < 1e-12);
    assert!((spec.domain.1 - std::f64::consts::TAU).abs() < 1e-12);
}

#[test]
fn rejects_backwards_domain() {
    assert!(parse_graph_source("x from 5 to -5").is_err());
    assert!(parse_graph_source("x from 2 to 2").is_err());
}

#[test]
fn non_numeric_domain_bounds_are_a_keyed_type_error() {
    // The bounds evaluate as expressions (`2*pi` works), so a bound
    // that evaluates to something other than a number (`{1, 2}` is a
    // list) is the keyed type error, not a parse failure (ADR-0098).
    let e = parse_graph_source("sin(x) from {1, 2} to 6").unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-type-graph-domain-bounds-must-be-numbers")
    );
    assert_eq!(e.message_args(), vec![]);
    assert_eq!(
        e.to_string(),
        "type error: graph domain bounds must be numbers"
    );
    // A bare unbound name never reaches the type check: it fails
    // evaluation first, as an unknown name.
    let e = parse_graph_source("sin(x) from nosuch to 6").unwrap_err();
    assert_eq!(e.message_key(), Some("err-unknown-name"));
}

#[test]
fn parses_parametric_with_commas_in_function_args() {
    let spec = parse_graph_source("param max(0, t), min(t, 1)").unwrap();
    assert!(matches!(spec.kind, CurveKind::Parametric { .. }));
    assert_eq!(spec.domain, (0.0, std::f64::consts::TAU));
    let spec = parse_graph_source("param t, t ^ 2 from 0 to 3").unwrap();
    assert_eq!(spec.domain, (0.0, 3.0));
}

#[test]
fn rejects_parametric_without_two_expressions() {
    assert!(parse_graph_source("param t").is_err());
    assert!(parse_graph_source("param t, t, t").is_err());
}

#[test]
fn parses_polar() {
    let spec = parse_graph_source("polar 2").unwrap();
    assert!(matches!(spec.kind, CurveKind::Polar(_)));
    assert_eq!(spec.domain, (0.0, std::f64::consts::TAU));
}

#[test]
fn samples_each_kind() {
    let spec = parse_graph_source("x ^ 2").unwrap();
    let s = sample_spec(&spec, 51, &env()).unwrap();
    assert_eq!(s.len(), 51);
    assert_eq!(s[0].x, -10.0);
    assert!((s[25].y - 0.0).abs() < 1e-9, "x=0 maps to y=0");

    let spec = parse_graph_source("param t, t").unwrap();
    let s = sample_spec(&spec, 50, &env()).unwrap();
    assert!((s[0].x - 0.0).abs() < 1e-9);
    assert!((s[0].y - 0.0).abs() < 1e-9);

    // A circle of radius 2: every sampled point lies on r = 2.
    let spec = parse_graph_source("polar 2").unwrap();
    let s = sample_spec(&spec, 64, &env()).unwrap();
    assert!(s.iter().all(|p| (p.x * p.x + p.y * p.y - 4.0).abs() < 1e-9));
}

#[test]
fn nice_steps_follow_one_two_five() {
    assert!((nice_step(10.0, 5) - 2.0).abs() < 1e-12);
    assert!((nice_step(100.0, 5) - 20.0).abs() < 1e-12);
    assert!((nice_step(1.0, 10) - 0.1).abs() < 1e-12);
    assert!((nice_step(7.0, 6) - 2.0).abs() < 1e-12);
    assert!((nice_step(0.03, 4) - 0.01).abs() < 1e-12);
}

#[test]
fn tables_keep_x_and_blank_undefined_rows() {
    let expr = parse("x ^ 2").unwrap();
    let rows = table_rows(&expr, None, -2.0, 2.0, 5, &env());
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0], (-2.0, Some(4.0), None));
    assert_eq!(rows[2], (0.0, Some(0.0), None));

    let expr = parse("1 / x").unwrap();
    let rows = table_rows(&expr, None, -1.0, 1.0, 5, &env());
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[2].1, None, "1/x is undefined at x=0");
    assert_eq!(rows[1].1, Some(-2.0));
    assert_eq!(rows[3].1, Some(2.0));
}

fn kinds(curves: &[SampledCurve]) -> Vec<(InterestKind, f64, f64)> {
    let pts = analyze(curves, &env());
    pts.iter().map(|p| (p.kind, p.x, p.y)).collect()
}

fn assert_point(pts: &[(InterestKind, f64, f64)], kind: InterestKind, x: f64, y: f64) {
    assert!(
        pts.iter()
            .any(|(k, px, py)| *k == kind && (px - x).abs() < 1e-4 && (py - y).abs() < 1e-4),
        "expected {kind:?} at ({x}, {y}) in {pts:?}"
    );
}

#[test]
fn finds_roots_by_sign_change() {
    let curves = [sampled("x ^ 2 - 1")];
    let pts = kinds(&curves);
    assert_point(&pts, InterestKind::Root, -1.0, 0.0);
    assert_point(&pts, InterestKind::Root, 1.0, 0.0);
}

#[test]
fn finds_extrema() {
    let curves = [sampled("-(x ^ 2) + 4")];
    let pts = kinds(&curves);
    assert_point(&pts, InterestKind::Maximum, 0.0, 4.0);

    let curves = [sampled("x ^ 2")];
    let pts = kinds(&curves);
    assert_point(&pts, InterestKind::Minimum, 0.0, 0.0);
}

#[test]
fn finds_intersections_between_curves() {
    let curves = [sampled("x ^ 2"), sampled("2 - x")];
    let pts = kinds(&curves);
    assert_point(&pts, InterestKind::Intersection, -2.0, 4.0);
    assert_point(&pts, InterestKind::Intersection, 1.0, 1.0);
}

#[test]
fn intersections_respect_domain_overlap() {
    // Second curve lives entirely left of the first: no overlap, so no
    // *intersections* (roots of the first curve may still appear).
    let curves = [
        sampled("x ^ 2 from 0 to 10"),
        sampled("x ^ 2 - 1 from -10 to -1"),
    ];
    assert!(analyze(&curves, &env())
        .iter()
        .all(|p| p.kind != InterestKind::Intersection));
}

#[test]
fn free_names_collects_variables_deeply() {
    let expr = parse("a * x ^ 2 + sin(b)").unwrap();
    let mut names = std::collections::BTreeSet::new();
    free_names(&expr, &mut names);
    assert_eq!(
        names,
        ["a", "b", "x"].iter().map(|s| s.to_string()).collect()
    );
}

#[test]
fn session_set_constant_updates_value_and_source() {
    let mut s = Session::new();
    s.submit("const a = 2");
    assert!((float(s.env().constant("a").unwrap()) - 2.0).abs() < 1e-12);
    s.set_constant("a", Value::float(3.5), "const a = 3.5".to_string());
    assert!((float(s.env().constant("a").unwrap()) - 3.5).abs() < 1e-12);
    assert_eq!(s.const_sources().get("a").unwrap(), "const a = 3.5");
}

// ===== 3D surfaces (ADR-0015) =====

#[test]
fn surface_sampling_fills_a_square_mesh() {
    let env = Env::default();
    let s = sample_surface("x ^ 2 + y ^ 2", 8, &env).unwrap();
    assert_eq!(s.xs.len(), 9);
    assert_eq!(s.ys.len(), 9);
    assert_eq!(s.zs.len(), 9);
    assert_eq!(s.zs[0].len(), 9);
    assert_eq!(s.domain, (-5.0, 5.0));
    // z = x² + y²: the corner (5, 5) is 50, the center is 0.
    assert!((s.zs[0][0] - 50.0).abs() < 1e-9);
    assert!((s.zs[4][4] - 0.0).abs() < 1e-9);
}

#[test]
fn surface_domain_and_errors() {
    let env = Env::default();
    let s = sample_surface("x * y from -2 to 2", 4, &env).unwrap();
    assert_eq!(s.domain, (-2.0, 2.0));
    assert!(sample_surface("x * y from 2 to -2", 4, &env).is_err());
    assert!(sample_surface("x * y from 3 to 3", 4, &env).is_err());
    assert!(sample_surface("", 4, &env).is_err());
}

#[test]
fn surface_drops_undefined_cells_but_keeps_the_mesh() {
    let env = Env::default();
    // Undefined at the origin: the hole must not produce segments touching
    // it, but the rest of the mesh stays.
    let s = sample_surface("1 / (x ^ 2 + y ^ 2)", 8, &env).unwrap();
    assert!(s.zs[4][4].is_nan());
    let segs = project_surface(&s, &View3D::default());
    // A full 8×8 mesh would have 8*7*2 = 112 segments; the hole removes the
    // few around the origin only.
    assert!(segs.len() > 100);
    for seg in &segs {
        assert!(seg.depth.is_finite());
    }
}

#[test]
fn projection_matches_hand_computed_views() {
    let view = View3D {
        yaw: 0.0,
        pitch: 0.0,
        camera: 12.0,
    };
    // Top-down at z = 0 (f = 1): x right, y up after the screen flip.
    let (sx, sy, _d) = project_point(2.0, 3.0, 0.0, &view);
    assert!((sx - 2.0).abs() < 1e-9);
    assert!((sy + 3.0).abs() < 1e-9);

    // Yaw 90°: the world x axis points along screen −y... verify with
    // sin/cos symmetry: rotating a point on the x axis by 90° puts it on
    // the y axis of the rotated frame.
    let yaw = View3D {
        yaw: std::f64::consts::FRAC_PI_2,
        pitch: 0.0,
        camera: 12.0,
    };
    let (sx, sy, _d) = project_point(2.0, 0.0, 0.0, &yaw);
    assert!(sx.abs() < 1e-9);
    assert!((sy + 2.0).abs() < 1e-9);
}

#[test]
fn orthographic_projection_is_depth_fair() {
    let view = View3D {
        yaw: 0.0,
        pitch: 0.0,
        camera: 12.0,
    };
    // The projection is affine (the ADR-0015 amendment): the same world
    // offset covers the same screen distance at every depth - zoom and
    // pose never distort relative positions.
    let (_, a1, _) = project_point(0.0, 1.0, 3.0, &view);
    let (_, a2, _) = project_point(0.0, 2.0, 3.0, &view);
    let (_, b1, _) = project_point(0.0, 1.0, -3.0, &view);
    let (_, b2, _) = project_point(0.0, 2.0, -3.0, &view);
    assert!(((a2 - a1) - (b2 - b1)).abs() < 1e-12);
}

#[test]
fn painter_orders_far_before_near() {
    let env = Env::default();
    let s = sample_surface("x ^ 2 - y ^ 2", 12, &env).unwrap();
    let segs = project_surface(&s, &View3D::default());
    let depths: Vec<f64> = segs.iter().map(|s| s.depth).collect();
    let mut sorted = depths.clone();
    sorted.sort_by(|a, b| b.total_cmp(a));
    assert_eq!(depths, sorted);
}

#[test]
fn surface_frame_has_ground_square_and_axes() {
    let env = Env::default();
    let s = sample_surface("x + y", 8, &env).unwrap();
    let frame = surface_frame(&s, &View3D::default());
    // 4 ground edges + 3 axes = 7 segments.
    assert_eq!(frame.len(), 7);
    for seg in &frame {
        assert!(seg.depth.is_finite());
    }
}

#[test]
fn surface_uses_constants_from_the_environment() {
    let mut env = Env::default();
    env.set_constant("c", Value::float(2.0));
    let s = sample_surface("c * x * y", 6, &env).unwrap();
    // z = 2xy at every grid point (x = xs[c], y = ys[r]).
    for r in 0..s.zs.len() {
        for c in 0..s.zs[r].len() {
            let expect = 2.0 * s.xs[c] * s.ys[r];
            assert!((s.zs[r][c] - expect).abs() < 1e-9);
        }
    }
}

#[test]
fn mesh_projection_splits_runs_at_undefined_cells() {
    let env = Env::default();
    let s = sample_surface("1 / (x ^ 2 + y ^ 2)", 10, &env).unwrap();
    let lines = epher_core::graph::project_mesh(&s, &View3D::default());
    // 11 rows + 11 columns, some split at the hole; painter-sorted.
    assert!(lines.len() >= 22);
    let depths: Vec<f64> = lines.iter().map(|l| l.depth).collect();
    let mut sorted = depths.clone();
    sorted.sort_by(|a, b| b.total_cmp(a));
    assert_eq!(depths, sorted);
    for line in &lines {
        assert!(line.points.len() >= 2);
    }
}

#[test]
fn orthographic_projection_stays_bounded_at_every_depth() {
    let env = Env::default();
    // z = x^2 - y^2 over [-5, 5] reaches z = -25; the old perspective
    // divide blew up near the camera plane (viewBox in the thousands,
    // plot a sliver). The orthographic projection is affine, so every
    // projected coordinate stays at the rotated world magnitude.
    let s = sample_surface("x ^ 2 - y ^ 2", 20, &env).unwrap();
    let view = View3D::default();
    let lines = project_mesh(&s, &view);
    assert!(lines.len() > 10);
    for line in &lines {
        for &(x, y) in &line.points {
            assert!(x.is_finite() && x.abs() < 200.0, "x = {x}");
            assert!(y.is_finite() && y.abs() < 200.0, "y = {y}");
        }
    }
    let frame = surface_frame(&s, &view);
    for seg in &frame {
        for (x, y) in [(seg.x1, seg.y1), (seg.x2, seg.y2)] {
            assert!(x.is_finite() && x.abs() < 200.0);
            assert!(y.is_finite() && y.abs() < 200.0);
        }
    }
}

#[test]
fn segments_project_at_any_depth() {
    let view = View3D {
        yaw: 0.0,
        pitch: 0.0,
        camera: 12.0,
    };
    // Orthographic: depth changes nothing about the mapping, so a
    // segment "behind" the old camera plane projects like any other.
    let (x1, _y1, zp1, x2, _y2, zp2) = project_clipped(0.0, 0.0, 13.0, 1.0, 0.0, 14.0, &view)
        .expect("finite segments always project");
    assert!(zp2 > zp1);
    assert!((x2 - x1 - 1.0).abs() < 1e-12);
    // Undefined cells are dropped.
    assert!(project_clipped(0.0, 0.0, f64::NAN, 1.0, 0.0, 0.0, &view).is_none());
}

#[test]
fn zoom_scales_the_window_without_distortion() {
    // The zoom contract (the ADR-0015 amendment): projected geometry is
    // zoom-independent, and the render window scales around its center,
    // so every point lands exactly k x its default-zoom screen position.
    let default = View3D::default();
    let zoomed = default.with_camera(15.0); // one +1 zoom step: 2x in
    let pts = [[2.0, -1.0, 0.5], [-3.0, 4.0, -2.0], [0.0, 0.0, 7.0]];
    let mut base = Vec::new();
    let mut close = Vec::new();
    for &[x, y, z] in &pts {
        base.push(project_point(x, y, z, &default));
        close.push(project_point(x, y, z, &zoomed));
    }
    for (b, c) in base.iter().zip(&close) {
        assert_eq!(b.0, c.0);
        assert_eq!(b.1, c.1);
        assert!((b.2 - c.2).abs() < 1e-12);
    }
    // The window around those projections halves, centered identically.
    let (x_min, x_max, y_min, y_max) = (-3.0, 5.0, -2.0, 6.0);
    let (bx, by, bw, bh) = zoom_window(x_min, x_max, y_min, y_max, &default);
    let (zx, zy, zw, zh) = zoom_window(x_min, x_max, y_min, y_max, &zoomed);
    assert!((zw - bw / 2.0).abs() < 1e-12);
    assert!((zh - bh / 2.0).abs() < 1e-12);
    assert!(
        (zx + zw / 2.0 - (bx + bw / 2.0)).abs() < 1e-12,
        "same center x"
    );
    assert!(
        (zy + zh / 2.0 - (by + bh / 2.0)).abs() < 1e-12,
        "same center y"
    );
    // End to end: map each point into its window's canvas (0..1), then
    // the zoomed canvas position must be exactly the default position
    // pulled k = bw/zw times toward the center - a pure scale, nothing
    // else.
    let k = bw / zw;
    for (b, c) in base.iter().zip(&close) {
        let base_x = (b.0 - bx) / bw;
        let zoom_x = (c.0 - zx) / zw;
        assert!((zoom_x - (0.5 + k * (base_x - 0.5))).abs() < 1e-12);
        let base_y = (b.1 - by) / bh;
        let zoom_y = (c.1 - zy) / zh;
        assert!((zoom_y - (0.5 + k * (base_y - 0.5))).abs() < 1e-12);
    }
}

#[test]
fn surface_with_undefined_name_reports_the_name() {
    let env = Env::default();
    // The guide's animated example without the defining constant: every
    // cell fails, and the error must say why instead of the generic
    // no-finite-values message.
    let err = sample_surface("sin(a * (x ^ 2 + y ^ 2)) from -3 to 3", 8, &env).unwrap_err();
    assert_eq!(err.to_string(), "unknown name: a");
}

#[test]
fn surface_with_all_holes_keeps_the_generic_message() {
    let env = Env::default();
    // inf - inf is NaN silently (IEEE arithmetic, no error raised):
    // holes, not errors, the generic message. sqrt(-1), ln(-1) and
    // fractional powers of negative bases raise domain errors that are
    // reported as the cause when they take out the whole grid (the ^
    // one points at root(); partial failures stay holes per the
    // sampler's first-err machinery).
    let err = sample_surface("1e308 * 1e308 - 1e308 * 1e308 + x", 8, &env).unwrap_err();
    assert!(err.to_string().contains("no finite values for the surface"));
    let err = sample_surface("(-1) ^ 0.5 + x", 8, &env).unwrap_err();
    assert!(err.to_string().contains("use root(n, x)"), "{err}");
}

#[test]
fn surface_reporting_division_by_zero_when_everywhere() {
    let env = Env::default();
    let err = sample_surface("1 / 0", 8, &env).unwrap_err();
    assert_eq!(err.to_string(), "division by zero");
}

// ===== The solar system scene (ADR-0037 + the ADR-0015 amendment) =====

use epher_core::astro::{solar_scene, SolarScene};
use epher_core::graph::{project_space_curve, project_world_dot};

fn scene() -> SolarScene {
    solar_scene(2459030.5).expect("the scene builds at 2020-07-01")
}

#[test]
fn the_scene_carries_ten_dots_and_nine_orbits() {
    let s = scene();
    // Sun, Mercury, Venus, Earth, Mars, Jupiter, Saturn, Uranus,
    // Neptune, Pluto - ten dots. The Moon is not in the scene
    // (ADR-0104): at heliocentric scale it sits on Earth to sub-pixel
    // distance, so it only overpainted Earth and the Sun, and it was
    // left behind as an orphan dot when Earth was unchecked.
    assert_eq!(s.dots.len(), 10, "dots: {:?}", s.dots);
    assert!(
        !s.dots.iter().any(|d| d.body == 11),
        "the Moon has no dot: {:?}",
        s.dots
    );
    // orbits for Mercury..Neptune plus Pluto (the Sun is the focus and
    // has no orbit)
    assert_eq!(s.orbits.len(), 9, "orbits: {}", s.orbits.len());
    assert_eq!(s.trails.len(), 9);
    // the Sun sits at the origin
    let sun = s.dots.iter().find(|d| d.body == 10).expect("the Sun");
    assert!(sun.xyz.iter().all(|c| c.abs() < 1e-9));
    // every orbit is a closed-ish run of finite points
    for orbit in &s.orbits {
        assert!(
            orbit.points.len() >= 128,
            "orbit {} sampled thinly",
            orbit.body
        );
        assert!(orbit.points.iter().all(|p| p.iter().all(|c| c.is_finite())));
    }
}

#[test]
fn planet_dots_sit_at_their_almanac_distances() {
    let s = scene();
    let norm = |d: &epher_core::astro::SolarDot| {
        (d.xyz[0] * d.xyz[0] + d.xyz[1] * d.xyz[1] + d.xyz[2] * d.xyz[2]).sqrt()
    };
    // 2020-07-01: Jupiter about 4.85 AU, Neptune about 29.7 AU out
    let jupiter = s.dots.iter().find(|d| d.body == 5).expect("Jupiter");
    assert!(
        (4.5..5.2).contains(&norm(jupiter)),
        "jupiter r = {}",
        norm(jupiter)
    );
    let neptune = s.dots.iter().find(|d| d.body == 8).expect("Neptune");
    assert!(
        (29.0..30.5).contains(&norm(neptune)),
        "neptune r = {}",
        norm(neptune)
    );
    // Earth is an ordinary planet about 1 AU out, with no Moon dot
    // riding on it
    let earth = s.dots.iter().find(|d| d.body == 3).expect("Earth");
    assert!(
        (0.98..1.02).contains(&norm(earth)),
        "earth r = {}",
        norm(earth)
    );
}

// ===== The pinned Sun and the one visibility filter (ADR-0104) =====

#[test]
fn the_sun_is_pinned_and_earth_is_an_ordinary_planet() {
    use epher_core::astro::{solar_is_pinned, SUN_BODY};
    let s = scene();
    assert_eq!(SUN_BODY, 10);
    assert!(solar_is_pinned(SUN_BODY), "only the Sun is pinned");
    for body in [1, 2, 3, 4, 5, 6, 7, 8, 9] {
        assert!(!solar_is_pinned(body), "planet {body} can hide");
    }
    // Hiding Earth drops its orbit, trail, and dot like any planet's -
    // nothing else moves, and no orphan stays behind at its place.
    let shown = s.shown(&[3]);
    assert_eq!(shown.dots.len(), 9);
    assert!(shown.dots.iter().all(|d| d.body != 3), "Earth gone");
    assert!(shown.orbits.iter().all(|p| p.body != 3));
    assert!(shown.trails.iter().all(|p| p.body != 3));
    assert!(shown.dots.iter().any(|d| d.body == 10), "the Sun stays");
    // A list naming the Sun cannot hide it: every planet off leaves the
    // Sun alone at the origin, the one dot the pane always draws.
    let every = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    let sun_only = s.shown(&every);
    assert_eq!(sun_only.dots.len(), 1);
    assert_eq!(sun_only.dots[0].body, 10);
    assert!(sun_only.dots[0].xyz.iter().all(|c| c.abs() < 1e-9));
    assert!(sun_only.orbits.is_empty());
    assert!(sun_only.trails.is_empty());
    // And the empty list is the whole scene.
    assert_eq!(s.shown(&[]), s);
}

#[test]
fn trails_end_where_the_dots_are() {
    let s = scene();
    for trail in &s.trails {
        let dot = s
            .dots
            .iter()
            .find(|d| d.body == trail.body)
            .expect("its dot");
        let last = trail.points.last().expect("a non-empty trail");
        let gap: f64 = last
            .iter()
            .zip(dot.xyz.iter())
            .map(|(a, b)| (a - b) * (a - b))
            .sum::<f64>()
            .sqrt();
        // the trail's final sample is on the orbit near the dot: within
        // a couple of percent of the orbital radius
        let radius: f64 = (dot.xyz[0] * dot.xyz[0] + dot.xyz[1] * dot.xyz[1]).sqrt();
        assert!(
            gap < radius * 0.05 + 1e-6,
            "body {}: trail ends {gap} from the dot",
            trail.body
        );
    }
}

#[test]
fn projection_maps_the_scene_to_screen_space() {
    let s = scene();
    let view = s.default_view();
    // orbit runs project to bounded polylines with depths
    let orbit = &s
        .orbits
        .iter()
        .find(|o| o.body == 5)
        .expect("Jupiter orbit");
    let runs = project_space_curve(&orbit.points, &view);
    assert!(!runs.is_empty());
    for run in &runs {
        assert!(run
            .points
            .iter()
            .all(|(x, y)| x.is_finite() && y.is_finite()));
    }
    // dots project inside a sane screen window
    for dot in &s.dots {
        if let Some((x, y, _depth)) = project_world_dot(dot.xyz[0], dot.xyz[1], dot.xyz[2], &view) {
            assert!(x.abs() < 1000.0 && y.abs() < 1000.0);
        }
    }
}

// ===== implicit relations (ADR-0048) =====

#[test]
fn implicit_relations_parse_and_sample_the_zero_contour() {
    use epher_core::graph::{parse_graph_source, sample_spec};
    let env = Env::default();
    let spec = parse_graph_source("x^2 + y^2 == 1").expect("parses");
    assert!(matches!(
        spec.kind,
        epher_core::graph::CurveKind::Implicit(_)
    ));
    assert_eq!(spec.domain, (-10.0, 10.0));
    let samples = sample_spec(&spec, 120, &env).expect("samples");
    assert!(samples.len() > 50, "a circle has a long contour");
    // every finite sample lies on the circle
    let mut finite = 0;
    for s in &samples {
        if !s.y.is_finite() {
            continue;
        }
        finite += 1;
        let r2 = s.x * s.x + s.y * s.y;
        assert!(
            (r2 - 1.0).abs() < 0.05,
            "point ({}, {}) off the unit circle: {r2}",
            s.x,
            s.y
        );
    }
    assert!(finite > 40, "the contour is mostly finite");
    // branches separate with pen-up markers (the renderers' gap)
    let mut pens = 0;
    for w in samples.windows(2) {
        if !w[1].y.is_finite() {
            pens += 1;
        }
    }
    assert!(pens >= 1, "the circle comes out as branches, got {pens}");

    // `y == x^2` and `x == 2` are relations too
    let spec = parse_graph_source("y == x^2").expect("parses");
    assert!(matches!(
        spec.kind,
        epher_core::graph::CurveKind::Implicit(_)
    ));
    let samples = sample_spec(&spec, 60, &env).expect("samples");
    let mut hit = 0;
    for s in &samples {
        if s.y.is_finite() && (s.y - s.x * s.x).abs() < 0.1 {
            hit += 1;
        }
    }
    assert!(hit > 20, "the parabola's points sit on y = x^2, got {hit}");

    // an equation with a fill prefix is rejected
    assert!(parse_graph_source("y < x^2 + y^2 == 1").is_err());
    // plain inequalities stay Cartesian (the existing shading)
    assert!(matches!(
        parse_graph_source("y < x^2").expect("parses").kind,
        epher_core::graph::CurveKind::Cartesian(_)
    ));
}

#[test]
fn implicit_relations_respect_the_domain() {
    use epher_core::graph::{parse_graph_source, sample_spec};
    let env = Env::default();
    let spec = parse_graph_source("x^2 + y^2 == 1 from -2 to 2").expect("parses");
    let samples = sample_spec(&spec, 60, &env).expect("samples");
    for s in &samples {
        if s.y.is_finite() {
            assert!((-2.0..=2.0).contains(&s.x), "x {} outside the domain", s.x);
            assert!((-2.0..=2.0).contains(&s.y), "y {} outside the square", s.y);
        }
    }
    // the equation's variables drive sliders like any curve's
    let mut names = std::collections::BTreeSet::new();
    epher_core::graph::free_names(
        &epher_core::parse("x^2 + y^2 == r^2").expect("parses"),
        &mut names,
    );
    assert!(names.contains("x"));
    assert!(names.contains("y"));
    assert!(names.contains("r"));
}

// ===== scatter models, table keywords, and 3D parametric curves (ADR-0054) =====

#[test]
fn scatter_models_fit_the_family() {
    let env = epher_core::Env::default();
    let exact =
        epher_core::graph::sample_data_plot("scatter({1, 2, 3, 4}, {1, 4, 9, 16}, quadreg)", &env)
            .unwrap();
    let fit = exact.fit.expect("quad fit for 4 points");
    assert_eq!(fit.model, epher_core::graph::ScatterFit::Quadreg);
    assert!((fit.fit.a - 1.0).abs() < 1e-9);
    assert!((fit.fit.b.abs()) < 1e-9);
    assert!((fit.fit.c.abs()) < 1e-9);
    assert!((fit.fit.r - 1.0).abs() < 1e-9);

    // The default stays linreg.
    let line = epher_core::graph::sample_data_plot("scatter({1, 2}, {2, 4})", &env).unwrap();
    assert_eq!(
        line.fit.unwrap().model,
        epher_core::graph::ScatterFit::Linreg
    );

    // An unknown model word is a parse error naming the family.
    let err = epher_core::graph::sample_data_plot("scatter({1}, {1}, cubreg)", &env)
        .unwrap_err()
        .to_string();
    assert!(err.contains("linreg"), "{err}");

    // The quadratic needs three points, like quadreg does.
    let err = epher_core::graph::sample_data_plot("scatter({1, 2}, {1, 4}, quadreg)", &env)
        .unwrap_err()
        .to_string();
    assert!(err.contains("at least 3"), "{err}");
}

#[test]
fn table_parses_values_and_exact_keywords() {
    let spec = epher_core::graph::parse_table_source("x^2 values {1, 2, 3}").unwrap();
    assert!(spec.values.is_some());
    assert!(spec.exact.is_none());

    let spec = epher_core::graph::parse_table_source("x/3 from 1 to 3 exact").unwrap();
    assert_eq!(spec.exact, Some(true));
    assert!(spec.values.is_none());

    let spec = epher_core::graph::parse_table_source("x/3 from 1 to 3 approx").unwrap();
    assert_eq!(spec.exact, Some(false));

    // `values` and a domain are mutually exclusive.
    let err = epher_core::graph::parse_table_source("x^2 from 0 to 2 values {1, 2}")
        .unwrap_err()
        .to_string();
    assert!(err.contains("choose one"), "{err}");

    // `values` with a derivative column parses.
    let spec = epher_core::graph::parse_table_source("x^2 values d derivative 2*x").unwrap();
    assert!(spec.derivative.is_some());
    assert!(spec.values.is_some());
}

#[test]
fn table_rows_at_evaluates_the_list() {
    let env = epher_core::Env::default();
    let expr = epher_core::parse("x^2").unwrap();
    let rows = epher_core::graph::table_rows_at(&expr, None, &[1.0, 2.0, 3.5], &env).unwrap();
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0], (1.0, Some(1.0), None));
    assert_eq!(rows[2].0, 3.5);
    assert_eq!(rows[2].1, Some(12.25));
    // The empty list is rejected with the capped message shape.
    let err = epher_core::graph::table_rows_at(&expr, None, &[], &env)
        .unwrap_err()
        .to_string();
    assert!(err.contains("at least one x"), "{err}");
}

#[test]
fn space_curves_parse_sample_and_project() {
    let env = epher_core::Env::default();
    let curve = epher_core::graph::sample_space_curve(
        "param cos(t), sin(t), t from 0 to 6.28318",
        50,
        &env,
    )
    .unwrap();
    assert_eq!(curve.points.len(), 50);
    // The helix starts at (1, 0, 0) and climbs.
    let first = curve.points[0];
    assert!((first[0] - 1.0).abs() < 1e-4, "{first:?}");
    assert!(first[1].abs() < 1e-4);
    assert!(curve.points.last().unwrap()[2] > 6.0);

    // `param` requires three expressions.
    let err = epher_core::graph::parse_space_curve_source("param cos(t), sin(t)")
        .unwrap_err()
        .to_string();
    assert!(err.contains("three expressions"), "{err}");
    // Non-param bodies are rejected with the spelling.
    let err = epher_core::graph::parse_space_curve_source("x^2 + y^2")
        .unwrap_err()
        .to_string();
    assert!(err.contains("graph3d param"), "{err}");

    // The curve projects to painter-ordered runs, and its frame has the
    // ground square plus three axes.
    let view = epher_core::graph::View3D::default();
    let runs = epher_core::graph::project_curve(&curve, &view);
    assert!(!runs.is_empty());
    let frame = epher_core::graph::curve_frame(&curve, &view);
    assert_eq!(frame.len(), 7);
}

// ===== the wrong-plot-variable rejection (ticket #430) =====

#[test]
fn a_wrong_variable_cartesian_plot_errors_at_sample_naming_x() {
    // `graph sin(s)`: the sampler binds x, every point fails to
    // evaluate, and the skip-each-error loop used to answer `Ok` with
    // no samples - an accepted plot that draws nothing. The sampler
    // names the plot variable instead (ticket #430).
    let spec = parse_graph_source("sin(s) from -6 to 6").unwrap();
    let e = sample_spec(&spec, 120, &env()).unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-type-graph-plots-the-free-variable")
    );
    assert_eq!(
        e.message_args(),
        vec![("variable", "x".to_string()), ("names", "s".to_string())]
    );
    assert_eq!(
        e.to_string(),
        "type error: graphs plot the free variable(s) x: this plot only uses s"
    );
}

#[test]
fn wrong_variable_kinds_each_name_their_plot_variables() {
    // Parametric binds t, polar binds theta, and implicit relations
    // and 3D surfaces bind x and y: the same wrong-variable shape
    // names the kind's own variables (ticket #430).
    let spec = parse_graph_source("param sin(s), s").unwrap();
    let e = sample_spec(&spec, 120, &env()).unwrap_err();
    assert_eq!(e.message_args()[0], ("variable", "t".to_string()));

    let spec = parse_graph_source("polar sin(s)").unwrap();
    let e = sample_spec(&spec, 120, &env()).unwrap_err();
    assert_eq!(e.message_args()[0], ("variable", "theta".to_string()));

    let spec = parse_graph_source("s ^ 2 == 1").unwrap();
    let e = sample_spec(&spec, 120, &env()).unwrap_err();
    assert_eq!(e.message_args()[0], ("variable", "x and y".to_string()));
}

#[test]
fn constant_and_env_bound_plots_stay_legal() {
    // The refined trigger fires only on empty samples: `graph 5` is a
    // legal constant horizontal line, and a name the session binds
    // (`amp = 2`, `graph amp`) samples to points everywhere.
    let spec = parse_graph_source("5").unwrap();
    assert_eq!(sample_spec(&spec, 120, &env()).unwrap().len(), 120);

    let spec = parse_graph_source("polar 2").unwrap();
    let s = sample_spec(&spec, 64, &env()).unwrap();
    assert_eq!(s.len(), 64);

    let mut session = Session::default();
    session.submit("amp = 2");
    let spec = parse_graph_source("amp").unwrap();
    let s = sample_spec(&spec, 120, session.env()).unwrap();
    assert_eq!(s.len(), 120);
    assert!(s.iter().all(|p| (p.y - 2.0).abs() < 1e-12));
}

#[test]
fn a_genuinely_empty_domain_keeps_the_ok_contract() {
    // A plot variable PRESENT whose every point fails (`sqrt(x - 100)`
    // over 0..1) is not a wrong-variable shape: it keeps today's
    // empty-Ok contract, and `graph-empty` stays the save-time message
    // for it (ticket #430). Same for a free name that is merely
    // unbound beside a real x.
    let spec = parse_graph_source("sqrt(x - 100) from 0 to 1").unwrap();
    let samples = sample_spec(&spec, 120, &env()).unwrap();
    assert!(samples.is_empty());

    let spec = parse_graph_source("nosuch * sin(x) from 0 to 6").unwrap();
    let samples = sample_spec(&spec, 120, &env()).unwrap();
    assert!(samples.is_empty());
}

#[test]
fn a_wrong_variable_surface_names_x_and_y() {
    // `graph3d sin(s)` binds neither x nor y: the surface names both
    // instead of the first cell's unknown-name error (ticket #430).
    let e = sample_surface("sin(s)", 8, &env()).unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-type-graph-plots-the-free-variable")
    );
    assert_eq!(
        e.message_args(),
        vec![
            ("variable", "x and y".to_string()),
            ("names", "s".to_string())
        ]
    );
    // A constant plane and a real surface keep sampling.
    assert_eq!(sample_surface("5", 8, &env()).unwrap().zs.len(), 9);
    assert_eq!(
        sample_surface("x ^ 2 + y ^ 2", 8, &env()).unwrap().zs.len(),
        9
    );
    // An x (or y) beside an unknown name keeps the cell's own error:
    // the wrong-variable shape is specifically about the plot
    // variables being absent.
    let e = sample_surface("x + s", 8, &env()).unwrap_err();
    assert_eq!(e.message_key(), Some("err-unknown-name"));
}

#[test]
fn a_wrong_variable_space_curve_names_t() {
    // `graph3d param sin(s), 0, 0` needs two defined points and
    // cannot get one: the error names t instead of the generic count
    // message (ticket #430). A t the sampler binds but the domain
    // cannot evaluate keeps the generic message, and a real space
    // curve keeps sampling.
    let e = sample_space_curve("param sin(s), 0, 0", 240, &env()).unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-type-graph-plots-the-free-variable")
    );
    assert_eq!(e.message_args()[0], ("variable", "t".to_string()));

    let e = sample_space_curve("param sqrt(t - 100), 0, 0", 240, &env()).unwrap_err();
    assert_eq!(
        e.message_key(),
        Some("err-type-the-space-curve-needs-two-defined-points")
    );

    let curve = sample_space_curve("param cos(t), sin(t), t / 6", 240, &env()).unwrap();
    assert_eq!(curve.points.len(), 240);
}

// ===== the fully-undefined-domain contract and the draw-env snapshot (ADR-0012) =====

#[test]
fn a_fully_undefined_domain_samples_to_ok_not_an_error() {
    // The contract the frontends must guard: `sample` drops every
    // erroring point, so a domain the expression cannot evaluate
    // anywhere reports `Ok` with NO samples — not an error. A caller
    // that assigns that result over drawn samples silently wipes the
    // curve (the 2026-11 "graph disappears" incident).
    let spec = parse_graph_source("ln(x) from -2 to -0.001").unwrap();
    let samples = sample_spec(&spec, 120, &env()).unwrap();
    assert!(samples.is_empty());
}

#[test]
fn absorb_defs_restores_a_script_scoped_def_for_resampling() {
    // The web/PWA submit: a multi-piece script runs in a scope that
    // closes before the session is published, and its defs cross only
    // by `share` (ADR-0012 amendment). The pane keeps a draw-time env
    // snapshot and absorbs it before every re-sample.
    let mut session = Session::default();
    session.begin_script();
    assert!(
        !session.submit("def f(x) = x ^ 2 + 1").contains("error"),
        "the def runs inside the script scope"
    );
    let draw_env = session.env().clone();
    let spec = parse_graph_source("f(x) from 0 to 3").unwrap();
    let drawn = sample_spec(&spec, 24, session.env()).unwrap();
    assert_eq!(drawn.len(), 24, "the draw-time env samples the curve");

    session.end_script();
    // The def did not cross back: the published session cannot sample it.
    assert!(sample_spec(&spec, 24, session.env()).unwrap().is_empty());

    // Absorbing the draw-time snapshot restores the curve exactly.
    let mut env = session.env().clone();
    env.absorb_defs(&draw_env);
    let fresh = sample_spec(&spec, 24, &env).unwrap();
    assert_eq!(fresh.len(), 24);
    assert!(fresh.iter().all(|s| s.y.is_finite()));

    // Existing definitions win: a session-level redefinition shadows
    // the stored snapshot (the newest scope is authoritative).
    session.submit("def f(x) = -x");
    let mut env2 = session.env().clone();
    env2.absorb_defs(&draw_env);
    let fresh2 = sample_spec(&spec, 24, &env2).unwrap();
    assert_eq!(fresh2.len(), 24);
    assert!(
        fresh2.iter().all(|s| s.y <= 0.0),
        "the session's own def shadows the absorbed snapshot"
    );
}

#[test]
fn sampling_sees_the_sessions_own_variables() {
    // A graph over an assignment (#402): `amp = 3` then
    // `graph amp * sin(x)`. The sampler evaluates each point against
    // the session's bindings (the same scratchpad every other
    // statement reads), so the curve has points to draw.
    let mut session = Session::default();
    session.submit("amp = 3");
    let spec = parse_graph_source("amp * sin(x) from 0 to 6").unwrap();
    let samples = sample_spec(&spec, 120, session.env()).unwrap();
    assert_eq!(
        samples.len(),
        120,
        "every point samples, got {}",
        samples.len()
    );
    assert!(samples.iter().all(|s| s.y.is_finite()));
    // the data really carries the assignment: y is amp * sin at the
    // sampled x, with amp the session's 3 (the grid need not land on
    // the exact peak, so judge a sampled point, not the maximum)
    let mid = &samples[40];
    assert!(
        (mid.y - 3.0 * mid.x.sin()).abs() < 1e-9,
        "y carries amp = 3 at x = {}: {} vs {}",
        mid.x,
        mid.y,
        3.0 * mid.x.sin()
    );

    // A moved constant re-samples with its fresh value (the slider
    // contract): `const a = 1` then `graph a * x ^ 2`.
    let mut session = Session::default();
    session.submit("const a = 1");
    let spec = parse_graph_source("a * x ^ 2").unwrap();
    let moved = sample_spec(&spec, 24, session.env()).unwrap();
    assert_eq!(moved.len(), 24);
    assert!(
        (moved[23].y - moved[23].x * moved[23].x).abs() < 1e-9,
        "the curve carries a = 1: y == x ^ 2 at every point"
    );

    // A name the session never bound still yields no points (the web
    // pane's documented Ok-with-no-points state), not an error.
    let spec = parse_graph_source("nosuch * sin(x) from 0 to 6").unwrap();
    let empty = sample_spec(&spec, 120, session.env()).unwrap();
    assert!(empty.is_empty());
}
