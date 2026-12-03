//! Sampled graph data for the native renderers (ADR-0006, ADR-0104).
//!
//! Core owns the grammar, the sampler, the geometry and the trace rule;
//! this module flattens the result into records an app can draw and
//! answers trace queries with the same 100px radius the web and the TUI
//! use. Nothing here re-implements maths.

use epher_core::graph::{parse_graph_source, sample_spec, CurveKind, Fill, SampledCurve};
use epher_core::graph_svg::{curve_caption, geometry, trace_nearest, Geometry, HEIGHT, WIDTH};
use epher_core::Env;

use crate::MobileError;

/// The sample count the TUI uses when a caller asks for the default; a
/// zoomed plot asks for more (ADR-0104).
const DEFAULT_POINTS: u32 = 120;

/// Which grammar produced a curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CurveShape {
    Cartesian,
    Parametric,
    Polar,
    Implicit,
}

/// How a curve fills toward the plot edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum FillSide {
    Below,
    Above,
}

/// One sample of a curve, in data coordinates. A point where the function
/// is undefined is absent from the list, so the renderer draws a gap.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct GraphPoint {
    pub x: f64,
    pub y: f64,
}

/// A sampled curve, ready to draw: the source as typed, the accessible
/// caption core composes, the shape, the domain, the fill and the samples.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct GraphCurve {
    pub source: String,
    pub caption: String,
    pub shape: CurveShape,
    pub x_min: f64,
    pub x_max: f64,
    pub fill: Option<FillSide>,
    pub samples: Vec<GraphPoint>,
}

/// The plot's view box, in the coordinates `trace_nearest` expects. The
/// app maps a touch to this box before asking for the nearest sample.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct ViewBox {
    pub width: f64,
    pub height: f64,
}

/// The sample nearest a pointer, within the 100px trace radius.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct TracePoint {
    pub curve: u32,
    pub index: u32,
    pub x: f64,
    pub y: f64,
}

/// The curves of one plot. Immutable: a new source list makes a new
/// `Graph`, which is how the web and the TUI keep their plot state.
#[derive(uniffi::Object)]
pub struct Graph {
    curves: Vec<SampledCurve>,
    /// Core's plot geometry, computed once from the curves.
    geometry: Option<Geometry>,
}

impl Graph {
    /// Parse and sample every source against the session's environment.
    /// Called on the session worker, because `Env` never leaves it.
    pub(crate) fn sample(sources: &[String], points: u32, env: &Env) -> Result<Self, MobileError> {
        let points = if points == 0 { DEFAULT_POINTS } else { points } as usize;
        let mut curves = Vec::with_capacity(sources.len());
        for source in sources {
            let spec = parse_graph_source(source).map_err(graph_error)?;
            let samples = sample_spec(&spec, points, env).map_err(graph_error)?;
            curves.push(SampledCurve {
                source: source.trim().to_string(),
                kind: spec.kind,
                domain: spec.domain,
                samples,
                fill: spec.fill,
            });
        }
        let geometry = geometry(&curves);
        Ok(Self { curves, geometry })
    }
}

#[uniffi::export]
impl Graph {
    /// The curves, in source order.
    pub fn curves(&self) -> Vec<GraphCurve> {
        self.curves.iter().map(GraphCurve::from).collect()
    }

    /// The plot's view box: 640 by 400, the box every frontend draws.
    pub fn view_box(&self) -> ViewBox {
        ViewBox {
            width: WIDTH,
            height: HEIGHT,
        }
    }

    /// The sample nearest the pointer, or none when nothing is within the
    /// trace radius. Coordinates are view-box pixels.
    pub fn trace_nearest(&self, x: f64, y: f64) -> Option<TracePoint> {
        let geometry = self.geometry.as_ref()?;
        trace_nearest(&self.curves, geometry, x, y).map(|trace| TracePoint {
            curve: trace.curve as u32,
            index: trace.index as u32,
            x: trace.x,
            y: trace.y,
        })
    }
}

impl From<&SampledCurve> for GraphCurve {
    fn from(curve: &SampledCurve) -> Self {
        Self {
            source: curve.source.clone(),
            caption: curve_caption(curve),
            shape: match curve.kind {
                CurveKind::Cartesian(_) => CurveShape::Cartesian,
                CurveKind::Parametric { .. } => CurveShape::Parametric,
                CurveKind::Polar(_) => CurveShape::Polar,
                CurveKind::Implicit(_) => CurveShape::Implicit,
            },
            x_min: curve.domain.0,
            x_max: curve.domain.1,
            fill: curve.fill.map(|fill| match fill {
                Fill::Below => FillSide::Below,
                Fill::Above => FillSide::Above,
            }),
            samples: curve
                .samples
                .iter()
                .map(|sample| GraphPoint {
                    x: sample.x,
                    y: sample.y,
                })
                .collect(),
        }
    }
}

fn graph_error(error: epher_core::EpherError) -> MobileError {
    MobileError::Graph {
        message: error.to_string(),
    }
}
