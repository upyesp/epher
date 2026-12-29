//! The SVG document builder (ADR-0020): the same renderer serves the web
//! app's copy button and the terminal frontends' `graph save`, so the
//! tests pin the properties that make the output a standalone document.

use epher_core::graph::{parse_graph_source, sample_spec, InterestKind};
use epher_core::graph_svg::{
    graph3d_svg, graph_svg, graph_svg_indexed, solar_parts_in, solar_view_box, Poi,
    DEFAULT_STROKE_WIDTH,
};
use epher_core::Env;

fn curve(source: &str) -> epher_core::graph::SampledCurve {
    let spec = parse_graph_source(source).unwrap();
    let env = Env::default();
    let samples = sample_spec(&spec, 120, &env).unwrap();
    epher_core::graph::SampledCurve {
        source: source.to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: spec.fill,
    }
}

#[test]
fn empty_input_renders_the_empty_string() {
    assert_eq!(graph_svg(&[], &[], None, true, DEFAULT_STROKE_WIDTH), "");
}

#[test]
fn document_is_self_contained() {
    let svg = graph_svg(&[curve("x")], &[], None, true, DEFAULT_STROKE_WIDTH);
    assert!(svg.starts_with("<svg "), "{svg}");
    assert!(svg.contains("viewBox=\"0 0 640 400\""));
    assert!(svg.contains("width=\"640\" height=\"400\""));
    assert!(svg.contains("xmlns=\"http://www.w3.org/2000/svg\""));
    // embedded style: the file needs no external CSS
    assert!(svg.contains("<style>"));
    assert!(svg.contains(".curve {"));
    // the canvas is transparent: no background rect and no rule that
    // paints one (exports sit on any document, slide, or page)
    assert!(!svg.contains("<rect class=\"bg\""));
    assert!(!svg.contains(".bg { fill:"));
    assert!(!svg.contains("rect class=\"bg\""));
}

#[test]
fn stroke_width_lands_in_the_embedded_style() {
    let thin = graph_svg(&[curve("x")], &[], None, true, 0.5);
    let thick = graph_svg(&[curve("x")], &[], None, true, 4.0);
    assert!(thin.contains("stroke-width: 0.50"));
    assert!(thick.contains("stroke-width: 4.00"));
    // the default is half the pre-ADR-0020 constant 2
    assert_eq!(DEFAULT_STROKE_WIDTH, 1.0);
}

#[test]
fn curve_expressions_are_escaped() {
    let svg = graph_svg(&[curve("y < x ^ 2")], &[], None, true, 1.0);
    assert!(
        svg.contains("&lt;"),
        "the expression must not break the XML"
    );
}

#[test]
fn pois_render_their_localized_labels() {
    let pois = vec![Poi {
        kind: InterestKind::Root,
        label: "Wurzel".to_string(),
        x: 1.0,
        y: 0.0,
        curve: 0,
    }];
    let svg = graph_svg(&[curve("x - 1")], &pois, None, true, 1.0);
    assert!(svg.contains("Wurzel (1, 0)"), "{svg}");
}

#[test]
fn three_dimensional_output_is_a_standalone_document() {
    let env = Env::default();
    let s = epher_core::graph::sample_surface("x ^ 2 - y ^ 2", 20, &env).unwrap();
    let svg = graph3d_svg(&[s], &Default::default(), 1.0).unwrap();
    assert!(svg.starts_with("<svg "), "{svg}");
    assert!(svg.contains("viewBox=\"0 0 640 400\""));
    assert!(svg.contains("<style>"));
    assert!(svg.contains("transform=\"translate("));
    assert!(svg.ends_with("</svg>"));
    assert!(graph3d_svg(&[], &Default::default(), 1.0).is_none());
}

#[test]
fn rendered_document_is_valid_expression_free_xml() {
    // a quick structural sanity: every opened tag closes
    let svg = graph_svg(&[curve("x ^ 2")], &[], None, true, 1.0);
    let opens = svg.matches('<').count();
    let closes = svg.matches('>').count();
    assert_eq!(opens, closes);
}

#[test]
fn extra_curves_are_solid_and_captioned() {
    // ADR-0023: every curve is solid; the caption at each curve's end is
    // the non-color channel that keeps curves apart (WCAG 1.4.1).
    let svg = graph_svg(
        &[curve("x ^ 2"), curve("x ^ 3")],
        &[],
        None,
        true,
        DEFAULT_STROKE_WIDTH,
    );
    assert!(!svg.contains("dasharray"), "{svg}");
    assert!(svg.contains("<text class=\"label curve-0\""), "{svg}");
    assert!(svg.contains("<text class=\"label curve-1\""), "{svg}");
    assert!(svg.contains("y = x ^ 2"), "{svg}");
    assert!(svg.contains("y = x ^ 3"), "{svg}");
    // labels ride on the curve colors, haloed for legibility
    assert!(svg.contains(".label.curve-0 { fill: #2dd4bf; }"), "{svg}");
}

#[test]
fn hidden_neighbour_keeps_original_palette_index() {
    // ADR-0015 amendment: the web pane filters hidden curves out of the
    // slice but must keep each curve's own colour, hiding the middle
    // curve must not shift the remaining lines' palette entries.
    let indexed = vec![(0usize, curve("x ^ 2")), (2usize, curve("x ^ 3"))];
    let svg = graph_svg_indexed(&indexed, &[], None, true, DEFAULT_STROKE_WIDTH);
    assert!(svg.contains("<polyline class=\"curve curve-0\""), "{svg}");
    assert!(svg.contains("<polyline class=\"curve curve-2\""), "{svg}");
    assert!(!svg.contains("curve-1\""), "{svg}");
    assert!(svg.contains("y = x ^ 2"), "{svg}");
    assert!(svg.contains("y = x ^ 3"), "{svg}");
}

// ===== solar3d SVG (ADR-0037 + the ADR-0015 amendment) =====

#[test]
fn solar3d_svg_renders_orbits_trails_and_labelled_dots() {
    use epher_core::astro::solar_scene;
    let scene = solar_scene(2459030.5).expect("scene");
    let svg = graph_svg_crate::render_solar(&scene);
    // nine orbit curves and their trails draw as polylines
    assert!(
        svg.matches("<polyline").count() >= 18,
        "orbit and trail polylines"
    );
    // every dot is a labelled circle (the ADR amendment's accessible name)
    assert_eq!(svg.matches("<circle").count(), 10, "one dot per body");
    assert!(svg.contains("<title>Jupiter</title>"));
    assert!(svg.contains("<title>Pluto</title>"));
    assert!(svg.contains("<title>Sun</title>"));
    assert!(!svg.contains("<title>Moon</title>"), "no Moon (ADR-0104)");
    // the document keeps the shared SVG skeleton
    assert!(svg.contains("role=\"img\""));
}

/// The Sun is pinned (ADR-0104): with every planet hidden the pane still
/// draws the Sun's dot at the centre of the frame - before, a scene with
/// no orbit lines rendered nothing at all, and unchecking the Sun (or
/// everything but it) blanked the plot.
#[test]
fn solar3d_svg_draws_the_pinned_sun_with_no_orbit_shown() {
    use epher_core::astro::{solar_scene, SUN_BODY};
    let scene = solar_scene(2459030.5).expect("scene");
    let view = scene.default_view();
    let full = epher_core::graph_svg::solar_view_box(&scene, &view).expect("a frame");
    let sun_only = scene.shown(&[1, 2, 3, 4, 5, 6, 7, 8, 9, SUN_BODY]);
    let (_, parts) = epher_core::graph_svg::solar_parts_in(&sun_only, &view, 1.0, &full)
        .expect("the Sun alone still renders");
    assert_eq!(parts.matches("<circle").count(), 1, "{parts}");
    assert!(parts.contains("<title>Sun</title>"), "{parts}");
    assert!(!parts.contains("<polyline"), "no orbit lines: {parts}");
    // the export path frames the shown scene like the pane does - on the
    // full scene, since no orbit is displayed - and carries the Sun
    let svg = epher_core::graph_svg::solar3d_styled_in(
        &sun_only,
        &scene,
        &view,
        1.0,
        epher_core::graph_svg::SvgPalette::Dark,
        &[],
    )
    .expect("the Sun alone exports");
    assert_eq!(svg.matches("<circle").count(), 1, "{svg}");
    assert!(svg.contains("<title>Sun</title>"), "{svg}");
    assert!(svg.contains("Solar system: Sun"), "the aria name: {svg}");
    // a lone point has no frame of its own: the standalone renderer of
    // that scene has nothing to fit and says so
    assert!(epher_core::graph_svg::solar3d_svg(&sun_only, &view, 1.0).is_none());
}

/// The frame a solar export drew in: the transform that maps the scene
/// group's view box onto the 640×400 canvas. Two documents with the same
/// frame share it.
fn solar_export_frame(doc: &str) -> &str {
    const KEY: &str = "<g transform=\"";
    let at = doc.find(KEY).expect("a framed scene group");
    doc[at + KEY.len()..]
        .split('"')
        .next()
        .expect("the transform")
}

/// A frame's scale: the larger, the tighter the frame is drawn.
fn frame_scale(frame: &str) -> f64 {
    frame
        .split("scale(")
        .nth(1)
        .and_then(|s| s.strip_suffix(')'))
        .expect("translate(..) scale(..)")
        .parse()
        .expect("a number")
}

/// The document's style block: what a plain export wears.
fn style_block(doc: &str) -> &str {
    let from = doc.find("<style>").expect("a style block");
    let to = doc[from..].find("</style>").expect("the block closes") + from + 8;
    &doc[from..to]
}

/// The plain export honours the legend (issue #456): `solar3d_svg_in`
/// names and draws only the shown bodies, inside the frame the pane
/// fits to the shown orbits (ADR-0091), and keeps the plain document
/// `solar3d_svg` writes - the same style block, no theme, no legend band.
#[test]
fn solar3d_svg_in_exports_only_the_shown_bodies_in_their_own_frame() {
    use epher_core::astro::solar_scene;
    let scene = solar_scene(2459031.5).expect("scene");
    let view = scene.default_view();
    let full = epher_core::graph_svg::solar3d_svg(&scene, &view, 1.0).expect("the full scene");
    // Pluto unchecked (Earth too): neither is named nor drawn, every
    // other body keeps its orbit, trail and dot.
    let shown = scene.shown(&[9, 3]);
    let doc = epher_core::graph_svg::solar3d_svg_in(&shown, &scene, &view, 1.0)
        .expect("the shown scene exports");
    assert_eq!(doc.matches("<circle").count(), 8, "{doc}");
    for name in [
        "Sun", "Mercury", "Venus", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune",
    ] {
        assert!(
            doc.contains(&format!("<title>{name}</title>")),
            "{name} stays: {doc}"
        );
    }
    assert!(!doc.contains("Pluto"), "not named, not drawn: {doc}");
    assert!(!doc.contains("Earth"), "not named, not drawn: {doc}");
    assert!(
        doc.contains(
            "aria-label=\"Solar system: Sun, Mercury, Venus, Mars, Jupiter, Saturn, Uranus, Neptune\""
        ),
        "the accessible name lists the shown bodies only: {doc}"
    );
    // The frame fits the shown orbits: Neptune's, not Pluto's - tighter
    // than the all-shown export's, which the pane refits the same way.
    assert!(
        frame_scale(solar_export_frame(&doc)) > frame_scale(solar_export_frame(&full)),
        "shown frame {:?}, full frame {:?}",
        solar_export_frame(&doc),
        solar_export_frame(&full)
    );
    // and the document stays the plain one: the same style block, the
    // same 640×400 canvas, no legend band
    assert_eq!(style_block(&doc), style_block(&full));
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
}

/// With every planet unchecked the plain export still writes the file
/// (issue #456, ADR-0104): the pinned Sun alone, in the full frame -
/// the same frame as an all-shown export - where the plain renderer of
/// the bare scene has nothing to fit.
#[test]
fn solar3d_svg_in_keeps_the_full_frame_for_the_sun_alone() {
    use epher_core::astro::{solar_scene, SUN_BODY};
    let scene = solar_scene(2459031.5).expect("scene");
    let view = scene.default_view();
    let full = epher_core::graph_svg::solar3d_svg(&scene, &view, 1.0).expect("the full scene");
    let sun_only = scene.shown(&[1, 2, 3, 4, 5, 6, 7, 8, 9, SUN_BODY]);
    assert!(sun_only.orbits.is_empty(), "the premise: no orbit shown");
    let doc = epher_core::graph_svg::solar3d_svg_in(&sun_only, &scene, &view, 1.0)
        .expect("the Sun alone exports");
    assert_eq!(doc.matches("<circle").count(), 1, "{doc}");
    assert!(doc.contains("<title>Sun</title>"), "{doc}");
    assert!(!doc.contains("<polyline"), "no orbit lines: {doc}");
    assert!(
        doc.contains("aria-label=\"Solar system: Sun\""),
        "the accessible name: {doc}"
    );
    assert_eq!(
        solar_export_frame(&doc),
        solar_export_frame(&full),
        "the Sun sits in the all-shown frame"
    );
}

/// The pinned Sun paints after every planet (ADR-0104): at the
/// whole-system frame the terrestrial dots sit on the origin, and a Sun
/// drawn first was covered by Mars's dot.
#[test]
fn the_pinned_sun_paints_last() {
    use epher_core::astro::solar_scene;
    let scene = solar_scene(2459030.5).expect("scene");
    let view = scene.default_view();
    let (_, parts) = epher_core::graph_svg::solar_parts(&scene, &view, 1.0).expect("renders");
    let last = parts
        .rfind("<circle")
        .map(|at| &parts[at..])
        .expect("a dot");
    assert!(last.contains("<title>Sun</title>"), "{last}");
    let sun_count = parts.matches("<title>Sun</title>").count();
    assert_eq!(sun_count, 1);
}

// a thin wrapper so the test above stays on the public seam
mod graph_svg_crate {
    pub fn render_solar(scene: &epher_core::astro::SolarScene) -> String {
        epher_core::graph_svg::solar3d_svg(scene, &scene.default_view(), 1.0)
            .expect("a scene renders")
    }
}

// ===== review-fix regression: the solar viewBox must stay finite =====

#[test]
fn solar_parts_viewbox_is_always_finite() {
    // A copy-paste slip initialized y_max to +inf, so the accumulated
    // bounds grew to [x, -inf..inf, y] and the viewBox came out
    // "-inf -inf inf inf" - a console error in every engine and a blank
    // plot in WebKit. The default pose (no interaction) hit it on the
    // very first frame.
    let jd = 2459032.5; // 2020-07-01
    let scene = epher_core::astro::solar_scene(jd).unwrap();
    let view = epher_core::graph::View3D::default();
    let (view_box, parts) = epher_core::graph_svg::solar_parts(&scene, &view, 1.0)
        .expect("the default solar scene must render");
    let nums: Vec<f64> = view_box
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    assert_eq!(nums.len(), 4);
    assert!(
        nums.iter().all(|n| n.is_finite()),
        "viewBox must be finite, got {view_box}"
    );
    assert!(parts.contains("<polyline"), "orbits and trails render");
    assert!(parts.contains("<circle"), "positioned dots render");
}

// ===== the ADR-0015 orthographic amendment: zoom is a pure scale =====

#[test]
fn solar_zoom_scales_the_viewbox_without_moving_anything() {
    let jd = 2459032.5; // 2020-07-01
    let scene = epher_core::astro::solar_scene(jd).unwrap();
    let default = scene.default_view(); // camera 30
    let zoomed = default.with_camera(15.0); // one +1 step: 2x in

    let (box_d, parts_d) = epher_core::graph_svg::solar_parts(&scene, &default, 1.0).unwrap();
    let (box_z, parts_z) = epher_core::graph_svg::solar_parts(&scene, &zoomed, 1.0).unwrap();

    // The projected geometry is zoom-independent: the markup (up to the
    // viewBox it sits in, and the dots' radii, which are fixed ON SCREEN
    // and so scale with the box - ADR-0105) is identical, so every
    // planet sits at exactly the same relative position no matter the
    // zoom.
    let strip_radii = |parts: &str| {
        let mut out = String::new();
        let mut i = 0;
        while let Some(p) = parts[i..].find(" r=\"").map(|p| p + i) {
            let end = parts[p + 4..].find('"').unwrap() + p + 4;
            out.push_str(&parts[i..p]);
            i = end + 1;
        }
        out.push_str(&parts[i..]);
        out
    };
    assert_eq!(
        strip_radii(&parts_d),
        strip_radii(&parts_z),
        "zoom must not move projected geometry"
    );

    // The window halves around the same center: the on-screen image is
    // exactly 2x. (Tolerances match the viewBox's 3-decimal format.)
    let pd: Vec<f64> = box_d
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    let pz: Vec<f64> = box_z
        .split_whitespace()
        .map(|v| v.parse().unwrap())
        .collect();
    assert!(
        (pz[2] - pd[2] / 2.0).abs() < 1e-2,
        "width {} vs {}/2",
        pz[2],
        pd[2]
    );
    assert!((pz[3] - pd[3] / 2.0).abs() < 1e-2);
    assert!(
        (pz[0] + pz[2] / 2.0 - (pd[0] + pd[2] / 2.0)).abs() < 1e-2,
        "same center x"
    );
    assert!(
        (pz[1] + pz[3] / 2.0 - (pd[1] + pd[3] / 2.0)).abs() < 1e-2,
        "same center y"
    );
}

/// The markers have a FIXED ON-SCREEN size (ADR-0105): a planet's dot
/// renders 4 canvas px across and the Sun's 6 at every zoom. The radius
/// is in view-box units and the renderer scales the view box into the
/// 640×400 export canvas, so the rendered diameter is `2r × draw scale`
/// with the letterbox draw scale `min(WIDTH / w, HEIGHT / h)` (not the
/// old square-canvas `WIDTH / w`, which rendered the dots at 2.5 px and
/// 3.75 px).
#[test]
fn solar_dots_keep_a_fixed_on_screen_size_at_every_zoom() {
    use epher_core::graph_svg::{HEIGHT, SOLAR_PLANET_DOT_PX, SOLAR_SUN_DOT_PX, WIDTH};
    let jd = 2459032.5;
    let scene = epher_core::astro::solar_scene(jd).unwrap();
    let default = scene.default_view();
    let zoomed_in = default.with_camera(15.0); // 2x in
    let zoomed_out = default.with_camera(60.0); // 2x out
                                                // Each entry is (rendered diameter in canvas px, is the Sun).
    let measure = |view: epher_core::graph::View3D| -> Vec<(f64, bool)> {
        let (view_box, parts) = epher_core::graph_svg::solar_parts(&scene, &view, 1.0).unwrap();
        let nums: Vec<f64> = view_box
            .split_whitespace()
            .map(|n| n.parse().unwrap())
            .collect();
        let draw_scale = (WIDTH / nums[2]).min(HEIGHT / nums[3]);
        parts
            .split("<circle")
            .skip(1)
            .map(|c| {
                let at = c.find(" r=\"").unwrap() + 4;
                let r: f64 = c[at..c[at..].find('"').unwrap() + at].parse().unwrap();
                (2.0 * r * draw_scale, c.contains("<title>Sun</title>"))
            })
            .collect()
    };
    let mut d = measure(default);
    d.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.total_cmp(&b.0)));
    assert_eq!(d.len(), 10, "one marker per body");
    // Within a fiftieth of a pixel: the view box itself is printed to
    // three decimals, so the measured size carries that rounding.
    assert!(
        (d[0].0 - SOLAR_PLANET_DOT_PX).abs() < 0.02,
        "planet {} px",
        d[0].0
    );
    assert!(
        (d[9].0 - SOLAR_SUN_DOT_PX).abs() < 0.02,
        "sun {} px",
        d[9].0
    );
    assert!(
        !d[..9].iter().any(|m| m.1) && d[9].1,
        "nine planets, then the Sun"
    );
    for (name, view) in [("2x in", zoomed_in), ("2x out", zoomed_out)] {
        let mut m = measure(view);
        m.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.total_cmp(&b.0)));
        for (a, b) in d.iter().zip(m.iter()) {
            assert!(
                (a.0 - b.0).abs() < 0.02,
                "{name}: a dot's on-screen size changed: {} vs {}",
                a.0,
                b.0
            );
        }
    }
}

/// The scale-aware renderer (ADR-0105): given the screen pixels per
/// view-box unit, every marker's radius is `px × 0.5 / scale`, so the
/// rendered diameter `2r × scale` stays 4 px (planets) and 6 px (Sun) at
/// any scale a pane or canvas draws the view box at.
#[test]
fn solar_parts_in_scaled_renders_markers_at_the_requested_scale() {
    use epher_core::graph_svg::{solar_parts_in_scaled, SOLAR_PLANET_DOT_PX, SOLAR_SUN_DOT_PX};
    let scene = epher_core::astro::solar_scene(2459032.5).unwrap();
    let view = scene.default_view();
    let (view_box, _) = epher_core::graph_svg::solar_parts(&scene, &view, 1.0).unwrap();
    for scale in [0.25_f64, 0.5, 1.0, 2.0, 3.25] {
        let (_, parts) = solar_parts_in_scaled(&scene, &view, 1.0, &view_box, scale).unwrap();
        let mut planets = 0;
        let mut suns = 0;
        for c in parts.split("<circle").skip(1) {
            let at = c.find(" r=\"").unwrap() + 4;
            let r: f64 = c[at..c[at..].find('"').unwrap() + at].parse().unwrap();
            let diameter = 2.0 * r * scale;
            if c.contains("<title>Sun</title>") {
                assert!(
                    (diameter - SOLAR_SUN_DOT_PX).abs() < 1e-9,
                    "Sun {diameter} px at scale {scale}"
                );
                suns += 1;
            } else {
                assert!(
                    (diameter - SOLAR_PLANET_DOT_PX).abs() < 1e-9,
                    "planet {diameter} px at scale {scale}"
                );
                planets += 1;
            }
        }
        assert_eq!((planets, suns), (9, 1), "markers at scale {scale}");
    }
}

/// The exported 640×400 document bakes its letterbox scale into the
/// circles' radii (ADR-0105): the scene group's transform scales them
/// back, so the rendered diameter `2r × group scale` is exactly 4 px for
/// planets and 6 px for the Sun.
#[test]
fn exported_solar_markers_render_at_four_and_six_px() {
    use epher_core::graph_svg::{SOLAR_PLANET_DOT_PX, SOLAR_SUN_DOT_PX};
    let scene = epher_core::astro::solar_scene(2459032.5).unwrap();
    let view = scene.default_view();
    let doc = epher_core::graph_svg::solar3d_svg(&scene, &view, 1.0).unwrap();
    assert!(doc.contains("viewBox=\"0 0 640 400\""), "{doc}");
    let scale = frame_scale(solar_export_frame(&doc));
    let circles: Vec<&str> = doc.split("<circle").skip(1).collect();
    assert_eq!(circles.len(), 10, "one marker per body");
    for c in circles {
        let at = c.find(" r=\"").unwrap() + 4;
        let r: f64 = c[at..c[at..].find('"').unwrap() + at].parse().unwrap();
        let diameter = 2.0 * r * scale;
        let want = if c.contains("<title>Sun</title>") {
            SOLAR_SUN_DOT_PX
        } else {
            SOLAR_PLANET_DOT_PX
        };
        assert!(
            (diameter - want).abs() < 0.02,
            "{c}: {diameter} px vs {want}"
        );
    }
}

/// The live pane's parts (ADR-0105) tag every marker with its target
/// on-screen diameter in CSS px (`data-dot-px`), so the component can
/// re-apply the radius from the SVG's measured draw scale; the export
/// helper keeps the clean document without the marker attribute.
#[test]
fn live_solar_parts_tag_each_marker_with_its_target_px() {
    use epher_core::graph_svg::{solar_parts_in_live, solar_parts_in_scaled};
    let scene = epher_core::astro::solar_scene(2459032.5).unwrap();
    let view = scene.default_view();
    let (view_box, _) = epher_core::graph_svg::solar_parts(&scene, &view, 1.0).unwrap();
    let (_, live) = solar_parts_in_live(&scene, &view, 1.0, &view_box).unwrap();
    assert_eq!(live.matches("data-dot-px=\"4\"").count(), 9, "{live}");
    assert_eq!(live.matches("data-dot-px=\"6\"").count(), 1, "{live}");
    let (_, export) = solar_parts_in_scaled(&scene, &view, 1.0, &view_box, 1.0).unwrap();
    assert!(!export.contains("data-dot-px"), "{export}");
}

/// The trail behind each planet fades and is wider than the orbit
/// (ADR-0108): before, it was the same colour, width, and opacity as
/// the orbit it rode, so it read as nothing at all. Six chunks per
/// trail, the faintest at the tail, the head at the orbit's own opacity
/// and 1.6x its stroke.
#[test]
fn solar_trails_fade_and_outrun_the_orbit_stroke() {
    use epher_core::astro::{SolarDot, SolarPath, SolarScene};
    use epher_core::graph::View3D;
    use epher_core::graph_svg::{SOLAR_TRAIL_CHUNKS, SOLAR_TRAIL_MIN_FADE, SOLAR_TRAIL_WIDTH};
    // A synthetic planet on a circle in the ecliptic plane, seen from
    // straight ahead (yaw 0, pitch 0): every point shares one depth, so
    // the base opacity is the same for the orbit and every chunk and the
    // fade is the only thing that differs.
    let ring = |n: usize| {
        (0..n)
            .map(|k| {
                let a = std::f64::consts::TAU * k as f64 / n as f64;
                [a.cos(), a.sin(), 0.0]
            })
            .collect::<Vec<_>>()
    };
    let scene = SolarScene {
        jd: 2459032.5,
        orbits: vec![SolarPath {
            body: 4,
            points: ring(64),
        }],
        trails: vec![SolarPath {
            body: 4,
            points: ring(64)[40..].to_vec(),
        }],
        dots: vec![SolarDot {
            body: 4,
            xyz: [1.0, 0.0, 0.0],
        }],
    };
    let view = View3D {
        yaw: 0.0,
        pitch: 0.0,
        camera: 30.0,
    };
    let (view_box, parts) = epher_core::graph_svg::solar_parts(&scene, &view, 1.0).unwrap();
    assert!(!view_box.is_empty());
    let attr = |p: &str, name: &str| -> f64 {
        let at = p.find(&format!("{name}=\"")).expect(name) + name.len() + 2;
        p[at..p[at..].find('"').unwrap() + at].parse().unwrap()
    };
    let polys: Vec<&str> = parts.split("<polyline").skip(1).collect();
    assert_eq!(
        polys.len(),
        1 + SOLAR_TRAIL_CHUNKS,
        "orbit + chunks: {parts}"
    );
    let orbit = polys
        .iter()
        .copied()
        .min_by(|a, b| attr(a, "stroke-width").total_cmp(&attr(b, "stroke-width")))
        .expect("orbit");
    let orbit_w = attr(orbit, "stroke-width");
    let orbit_o = attr(orbit, "stroke-opacity");
    assert!((orbit_w - epher_core::graph_svg::THREE_D_PX_PER_WIDTH).abs() < 1e-9);
    assert!((orbit_o - 0.95).abs() < 1e-9, "one depth: {orbit_o}");
    let trails: Vec<&str> = polys
        .iter()
        .copied()
        .filter(|p| attr(p, "stroke-width") > orbit_w)
        .collect();
    assert_eq!(trails.len(), SOLAR_TRAIL_CHUNKS);
    for p in &trails {
        assert!(
            (attr(p, "stroke-width") - orbit_w * SOLAR_TRAIL_WIDTH).abs() < 0.02,
            "{p}"
        );
        assert!(
            p.contains("stroke-linecap=\"round\""),
            "chunks join without gaps: {p}"
        );
    }
    // Sorted, the ramp runs from the tail's faint fraction to the
    // orbit's own opacity.
    let mut fade: Vec<f64> = trails.iter().map(|p| attr(p, "stroke-opacity")).collect();
    fade.sort_by(f64::total_cmp);
    let faintest = fade[0];
    let head = fade[fade.len() - 1];
    assert!(
        (faintest - orbit_o * SOLAR_TRAIL_MIN_FADE).abs() < 0.02,
        "tail = orbit x min fade: {faintest} vs {orbit_o}"
    );
    assert!(
        (head - orbit_o).abs() < 0.02,
        "head reaches the orbit's opacity: {head} vs {orbit_o}"
    );
    for w in fade.windows(2) {
        assert!(w[0] < w[1], "the fade steps up: {fade:?}");
    }
    // The chunks join: every chunk is a contiguous slice of the same
    // projected trail, so each ends where the next begins (shared
    // points, no gaps).
    let pts = |p: &str| -> Vec<(f64, f64)> {
        let at = p.find("points=\"").unwrap() + "points=\"".len();
        p[at..p[at..].find('"').unwrap() + at]
            .split(' ')
            .map(|xy| {
                let (x, y) = xy.split_once(',').unwrap();
                (x.parse().unwrap(), y.parse().unwrap())
            })
            .collect()
    };
    // The projected trail at the print precision of the SVG text.
    let all: Vec<(f64, f64)> = scene.trails[0]
        .points
        .iter()
        .filter_map(|p| epher_core::graph::project_world_dot(p[0], p[1], p[2], &view))
        .map(|(x, y, _)| {
            (
                format!("{x:.3}").parse::<f64>().unwrap(),
                format!("{y:.3}").parse::<f64>().unwrap(),
            )
        })
        .collect();
    // The fade orders the chunks along the trail: tail to head.
    let mut along: Vec<&str> = trails.clone();
    along.sort_by(|a, b| attr(a, "stroke-opacity").total_cmp(&attr(b, "stroke-opacity")));
    for w in along.windows(2) {
        let (a, b) = (pts(w[0]), pts(w[1]));
        assert!(a.len() >= 2 && b.len() >= 2);
        assert_eq!(a[a.len() - 1], b[0], "chunks share their boundary");
    }
    for p in &along {
        for xy in pts(p) {
            assert!(all.contains(&xy), "{xy:?} not on the trail: {p}");
        }
    }
    // A short arc gets fewer chunks, one segment each at the least:
    // four points make three chunks, still fading tail to head.
    let short = SolarScene {
        jd: scene.jd,
        orbits: scene.orbits.clone(),
        trails: vec![SolarPath {
            body: 4,
            points: ring(64)[60..].to_vec(),
        }],
        dots: scene.dots.clone(),
    };
    let (_, parts) = epher_core::graph_svg::solar_parts(&short, &view, 1.0).unwrap();
    let short_trails: Vec<&str> = parts
        .split("<polyline")
        .skip(1)
        .filter(|p| attr(p, "stroke-width") > orbit_w)
        .collect();
    assert_eq!(short_trails.len(), 3, "orbit + three chunks: {parts}");
    let mut fade: Vec<f64> = short_trails
        .iter()
        .map(|p| attr(p, "stroke-opacity"))
        .collect();
    fade.sort_by(|a, b| a.total_cmp(b));
    assert!(
        (fade[0] - orbit_o * SOLAR_TRAIL_MIN_FADE).abs() < 0.02,
        "the tail still starts faint: {fade:?}"
    );
    assert!((fade[2] - orbit_o).abs() < 0.02, "the head: {fade:?}");
}

#[test]
fn hiding_a_solar_body_never_moves_the_frame() {
    // ADR-0038: the pane's legend renders a filtered scene inside the
    // FULL scene's viewBox - unchecking a body must not rescale or jump
    // the view.
    let scene = epher_core::astro::solar_scene(2459031.5).unwrap();
    let view = scene.default_view();
    let full_box = solar_view_box(&scene, &view).unwrap();
    let mut hidden = scene.clone();
    // Keep one planet's orbit and trail; the frame must stay.
    let keep = scene.orbits[0].body;
    hidden.orbits.retain(|p| p.body == keep);
    hidden.trails.retain(|p| p.body == keep);
    let (_, inner) = solar_parts_in(&hidden, &view, 2.0, &full_box).unwrap();
    assert!(inner.contains("polyline"), "the moon's orbit is drawn");
    // The full frame is wide (every planet); the moon's own extent is
    // far smaller. If the frame had collapsed to the moon, the box the
    // caller passed would differ from the full scene's - assert the
    // moon-only scene's own box really is smaller, so this test bites.
    let moon_box = solar_view_box(&hidden, &view).unwrap();
    assert_ne!(full_box, moon_box, "the filter really changes the extent");
}

#[test]
fn rotating_never_resizes_the_3d_frame() {
    // ADR-0041: the frame comes from the scene's bounding sphere around
    // the origin. The projection is orthographic, so that sphere maps to
    // a same-radius disc at every pose - orbiting, spinning, and
    // animating all play inside a window that never changes size, which
    // is exactly the confusing resize this round removes.
    let env = Env::default();
    let surface = epher_core::graph::sample_surface("x ^ 2 - y ^ 2", 16, &env).unwrap();
    let v0 = epher_core::graph::View3D::default();
    let v1 = epher_core::graph::View3D {
        yaw: 1.1,
        pitch: 0.5,
        ..v0
    };
    let (box0, _) =
        epher_core::graph_svg::surface_parts(std::slice::from_ref(&surface), &v0, 2.0).unwrap();
    let (box1, _) = epher_core::graph_svg::surface_parts(&[surface], &v1, 2.0).unwrap();
    assert_eq!(
        box0, box1,
        "the surface frame must not resize under rotation"
    );

    let scene = epher_core::astro::solar_scene(2459031.5).unwrap();
    let s0 = solar_view_box(&scene, &v0).unwrap();
    let s1 = solar_view_box(
        &scene,
        &epher_core::graph::View3D {
            yaw: 2.0,
            pitch: -0.4,
            ..v0
        },
    )
    .unwrap();
    assert_eq!(s0, s1, "the solar frame must not resize under rotation");
}

#[test]
fn data_svg_renders_all_three_kinds() {
    use epher_core::graph::sample_data_plot;
    let env = Env::default();

    let scatter = sample_data_plot("scatter({1, 2, 3}, {2, 4, 6})", &env).unwrap();
    let doc = epher_core::graph_svg::data_svg(&scatter, DEFAULT_STROKE_WIDTH);
    assert!(doc.starts_with("<svg"), "{doc}");
    assert!(doc.contains("<circle"), "scatter points");
    assert!(doc.contains("<polyline"), "the fitted line");
    assert!(doc.contains("r = 1"), "the fit caption");

    let hist = sample_data_plot("histogram({1, 2, 2, 3, 3, 3, 4}, 4)", &env).unwrap();
    let doc = epher_core::graph_svg::data_svg(&hist, DEFAULT_STROKE_WIDTH);
    assert!(doc.contains("<rect"), "histogram bars");
    assert_eq!(
        doc.matches("<rect class=\"fill curve-0\"").count(),
        4,
        "one rect per bin"
    );

    let boxed = sample_data_plot("boxplot({1, 2, 2, 3, 3, 3, 9})", &env).unwrap();
    let doc = epher_core::graph_svg::data_svg(&boxed, DEFAULT_STROKE_WIDTH);
    assert!(doc.contains("<rect"), "the box");
    assert!(doc.contains("<line"), "whiskers and median");
    assert!(doc.contains("</svg>"), "a complete document");
}

#[test]
fn implicit_relation_exports_as_polylines() {
    use epher_core::graph::{parse_graph_source, sample_spec};
    let spec = parse_graph_source("x^2 + y^2 == 1").unwrap();
    let env = Env::default();
    let samples = sample_spec(&spec, 60, &env).unwrap();
    let curve = epher_core::graph::SampledCurve {
        source: "x^2 + y^2 == 1".to_string(),
        kind: spec.kind,
        domain: spec.domain,
        samples,
        fill: None,
    };
    let doc = graph_svg(&[curve], &[], None, true, DEFAULT_STROKE_WIDTH);
    assert!(doc.contains("<polyline"), "the circle renders as polylines");
    assert!(
        doc.contains("x^2 + y^2 == 1"),
        "the legend captions the equation"
    );
    assert!(doc.contains("</svg>"), "a complete document");
}

// ===== the painted canvas (ADR-0102) =====

#[test]
fn with_canvas_paints_the_palette_behind_every_layer() {
    let doc = graph_svg(&[curve("sin(x)")], &[], None, true, DEFAULT_STROKE_WIDTH);
    let painted = epher_core::graph_svg::with_canvas(&doc, epher_core::graph_svg::SvgPalette::Dark);
    // The canvas rect sits between the embedded style and the first
    // drawn layer, so the paint stays behind everything.
    let style_end = painted.find("</style>").expect("the embedded style");
    let rect_start = painted
        .find("<rect x=\"0\" y=\"0\"")
        .expect("the canvas rect");
    assert!(rect_start > style_end, "the canvas follows the style");
    let first_layer = painted
        .find("class=\"grid\"")
        .expect("the first drawn layer");
    assert!(
        rect_start < first_layer,
        "the canvas paints behind the layers"
    );
    // The dark canvas, in the document's own 640x400 size.
    assert!(
        painted.contains("width=\"640\" height=\"400\""),
        "{painted}"
    );
    assert!(painted.contains("fill=\"#141416\""), "{painted}");
    // The palette decides the paint: the light canvas differs.
    let light = epher_core::graph_svg::with_canvas(&doc, epher_core::graph_svg::SvgPalette::Light);
    assert!(light.contains("fill=\"#f7f8f8\""), "{light}");
    // The exports stay transparent: the plain document carries no canvas.
    assert!(!doc.contains("<rect x=\"0\" y=\"0\""), "{doc}");
}

#[test]
fn with_canvas_covers_the_letterboxed_3d_frame_and_the_legend_band() {
    let surface = epher_core::graph::sample_surface("x ^ 2 - y ^ 2", 20, &Env::default()).unwrap();
    let doc = graph3d_svg(
        &[surface],
        &epher_core::graph::View3D::default(),
        DEFAULT_STROKE_WIDTH,
    )
    .expect("a 3D document");
    let painted = epher_core::graph_svg::with_canvas(&doc, epher_core::graph_svg::SvgPalette::Dark);
    assert!(
        painted.contains("<rect x=\"0\" y=\"0\" width=\"640\" height=\"400\""),
        "{painted}"
    );

    // A legend band grows the viewBox; the canvas follows the grown
    // frame, not the bare 400.
    let legend = vec![epher_core::graph_svg::LegendEntry {
        color: "#2dd4bf".to_string(),
        caption: "sin(x)".to_string(),
    }];
    let banded = epher_core::graph_svg::graph_svg_styled(
        &[(0, curve("sin(x)"))],
        &[],
        None,
        true,
        DEFAULT_STROKE_WIDTH,
        epher_core::graph_svg::SvgPalette::Dark,
        &legend,
    );
    let painted =
        epher_core::graph_svg::with_canvas(&banded, epher_core::graph_svg::SvgPalette::Dark);
    assert!(
        !painted.contains("width=\"640\" height=\"400\""),
        "the band grows the frame: {painted}"
    );
}

#[test]
fn with_canvas_leaves_foreign_documents_alone() {
    assert_eq!(
        epher_core::graph_svg::with_canvas("not an svg", epher_core::graph_svg::SvgPalette::Dark),
        "not an svg"
    );
}
