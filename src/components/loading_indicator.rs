// The geometry and morph helpers in this module are adapted from AndroidX
// graphics-shapes (Apache License 2.0), RoundedPolygon and Morph.
use std::f32::consts::TAU;
use std::ops::{Add, Mul, Sub};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::theme::theme;

const MORPH_DURATION_MS: f64 = 650.0;
const ROTATION_DURATION_MS: f64 = 4666.0;
// Matches AndroidX LoadingIndicator spring(dampingRatio = 0.6f, stiffness = 200f).
const MORPH_SPRING: Spring = Spring {
    stiffness: 200.0,
    damping: 16.970562,
    mass: 1.0,
    velocity: None,
    frame_rate: None,
};
const INDICATOR_SIZE: f32 = 38.0;
const CONTAINER_SIZE: f32 = 48.0;

/// Shapes in the default M3 Expressive loading-indicator sequence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
pub enum SpinnerShape {
    /// Ten-point soft burst.
    #[default]
    SoftBurst,
    /// Nine-sided cookie.
    Cookie9Sided,
    /// Rounded pentagon.
    Pentagon,
    /// Rounded pill.
    Pill,
    /// Sixteen-point sunny burst.
    Sunny,
    /// Four-sided cookie.
    Cookie4Sided,
    /// Oval.
    Oval,
}

impl SpinnerShape {
    fn path(self) -> ShapePath {
        match self {
            // MaterialShapes.Oval is a 1 x 0.64 ellipse rotated -45 degrees.
            Self::Oval => {
                let cubics = normalize_cubics(ellipse_cubics(0.5, 0.32, -TAU / 8.0));
                let boundaries = cubic_boundaries(&cubics);
                let features = cubics
                    .iter()
                    .enumerate()
                    .map(|(index, cubic)| FeaturePoint {
                        progress: boundaries[index],
                        point: cubic.start,
                        convex: true,
                    })
                    .collect();
                ShapePath { cubics, features }
            }
            shape => {
                let (vertices, rounding) = shape.polygon_geometry();
                let (raw_cubics, convexity) = rounded_polygon_cubics(&vertices, &rounding);
                let cubics = normalize_cubics(raw_cubics);
                ShapePath {
                    features: corner_features(&cubics, &convexity),
                    cubics,
                }
            }
        }
    }

    fn polygon_geometry(self) -> (Vec<Point>, Vec<f32>) {
        match self {
            Self::SoftBurst => {
                repeated_geometry(&[(0.193, 0.277, 0.053), (0.176, 0.055, 0.053)], 10, false)
            }
            Self::Cookie9Sided => star_geometry(9, 0.8, 0.5, -TAU / 4.0),
            Self::Pentagon => repeated_geometry(
                &[
                    (0.500, -0.009, 0.172),
                    (1.030, 0.365, 0.164),
                    (0.828, 0.970, 0.169),
                ],
                1,
                true,
            ),
            Self::Pill => pill_geometry(),
            Self::Sunny => star_geometry(8, 0.8, 0.15, 0.0),
            Self::Cookie4Sided => {
                repeated_geometry(&[(1.237, 1.236, 0.258), (0.500, 0.918, 0.233)], 4, false)
            }
            Self::Oval => unreachable!(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: f32,
    y: f32,
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Mul<f32> for Point {
    type Output = Self;

    fn mul(self, value: f32) -> Self {
        Self {
            x: self.x * value,
            y: self.y * value,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Cubic {
    start: Point,
    control1: Point,
    control2: Point,
    end: Point,
}

#[derive(Clone, PartialEq)]
struct ShapePath {
    cubics: Vec<Cubic>,
    features: Vec<FeaturePoint>,
}

#[derive(Clone, Copy, PartialEq)]
struct FeaturePoint {
    progress: f32,
    point: Point,
    convex: bool,
}

impl Cubic {
    fn point(self, t: f32) -> Point {
        let u = 1.0 - t;
        Point {
            x: u * u * u * self.start.x
                + 3.0 * u * u * t * self.control1.x
                + 3.0 * u * t * t * self.control2.x
                + t * t * t * self.end.x,
            y: u * u * u * self.start.y
                + 3.0 * u * u * t * self.control1.y
                + 3.0 * u * t * t * self.control2.y
                + t * t * t * self.end.y,
        }
    }
}

/// Generates a star polygon at native outer radius 1.0 so `rounding` matches
/// AndroidX `RoundedPolygon.star` coordinates before normalization.
fn star_geometry(
    points: usize,
    inner_radius: f32,
    rounding: f32,
    rotation: f32,
) -> (Vec<Point>, Vec<f32>) {
    let mut vertices = Vec::with_capacity(points * 2);
    let mut roundings = Vec::with_capacity(points * 2);
    for index in 0..points * 2 {
        let angle = rotation + TAU * index as f32 / (points * 2) as f32;
        let radius = if index % 2 == 0 { 1.0 } else { inner_radius };
        vertices.push(Point {
            x: radius * angle.cos(),
            y: radius * angle.sin(),
        });
        roundings.push(rounding);
    }
    (vertices, roundings)
}

fn repeated_geometry(
    base: &[(f32, f32, f32)],
    repetitions: usize,
    mirroring: bool,
) -> (Vec<Point>, Vec<f32>) {
    let mut vertices = Vec::new();
    if mirroring {
        let actual_repetitions = repetitions * 2;
        let section_angle = TAU / actual_repetitions as f32;
        let angles = base
            .iter()
            .map(|(x, y, _)| (y - 0.5).atan2(x - 0.5))
            .collect::<Vec<_>>();
        let distances = base
            .iter()
            .map(|(x, y, _)| ((x - 0.5).powi(2) + (y - 0.5).powi(2)).sqrt())
            .collect::<Vec<_>>();
        for repetition in 0..actual_repetitions {
            let reverse = repetition % 2 == 1;
            let indices: Vec<usize> = if reverse {
                (0..base.len()).rev().collect()
            } else {
                (0..base.len()).collect()
            };
            for index in indices {
                if reverse && index == 0 {
                    continue;
                }
                let angle = section_angle * repetition as f32
                    + if reverse {
                        section_angle - angles[index] + 2.0 * angles[0]
                    } else {
                        angles[index]
                    };
                vertices.push((
                    0.5 + distances[index] * angle.cos(),
                    0.5 + distances[index] * angle.sin(),
                    base[index].2,
                ));
            }
        }
    } else {
        for repetition in 0..repetitions {
            let angle = TAU * repetition as f32 / repetitions as f32;
            for &(x, y, rounding) in base {
                let dx = x - 0.5;
                let dy = y - 0.5;
                vertices.push((
                    0.5 + dx * angle.cos() - dy * angle.sin(),
                    0.5 + dx * angle.sin() + dy * angle.cos(),
                    rounding,
                ));
            }
        }
    }
    vertices
        .into_iter()
        .map(|(x, y, rounding)| (Point { x, y }, rounding))
        .unzip()
}

fn pill_geometry() -> (Vec<Point>, Vec<f32>) {
    repeated_geometry(
        &[
            (0.961, 0.039, 0.426),
            (1.001, 0.428, 0.0),
            (1.000, 0.609, 1.0),
        ],
        2,
        true,
    )
}

fn normalize_cubics(cubics: Vec<Cubic>) -> Vec<Cubic> {
    let bounds = curve_bounds(&cubics);
    let scale = bounds.width().max(bounds.height()).max(0.001);
    let offset_x = (scale - bounds.width()) * 0.5 - bounds.min_x;
    let offset_y = (scale - bounds.height()) * 0.5 - bounds.min_y;
    let transform = |point: Point| Point {
        x: (point.x + offset_x) / scale,
        y: (point.y + offset_y) / scale,
    };
    cubics
        .into_iter()
        .map(|cubic| Cubic {
            start: transform(cubic.start),
            control1: transform(cubic.control1),
            control2: transform(cubic.control2),
            end: transform(cubic.end),
        })
        .collect()
}

fn rounded_polygon_cubics(vertices: &[Point], rounding: &[f32]) -> (Vec<Cubic>, Vec<bool>) {
    let n = vertices.len();
    let signed_area: f32 = (0..n)
        .map(|i| {
            let a = vertices[i];
            let b = vertices[(i + 1) % n];
            a.x * b.y - b.x * a.y
        })
        .sum();
    let winding_sign = if signed_area >= 0.0 { 1.0 } else { -1.0 };

    let mut expected = Vec::with_capacity(n);
    let mut convexity = Vec::with_capacity(n);
    for index in 0..n {
        let vertex = vertices[index];
        let previous = vertices[(index + n - 1) % n];
        let next = vertices[(index + 1) % n];
        let d1 = normalized(previous - vertex);
        let d2 = normalized(next - vertex);
        let cos_angle = dot(d1, d2).clamp(-1.0, 1.0);
        let sin_angle = (1.0 - cos_angle * cos_angle).sqrt();
        let radius = rounding[index];
        let round_cut = if sin_angle > 0.001 {
            radius * (cos_angle + 1.0) / sin_angle
        } else {
            0.0
        };
        let turn = cross(vertex - previous, next - vertex) * winding_sign;
        expected.push((d1, d2, radius, round_cut));
        convexity.push(turn >= 0.0);
    }

    // Constrain cuts per edge, then take the minimum of incoming and outgoing
    // edge ratios per vertex (matching AndroidX RoundedPolygon).
    let edge_ratios: Vec<f32> = (0..n)
        .map(|index| {
            let next = (index + 1) % n;
            let side = distance(vertices[index], vertices[next]);
            let cut_sum = expected[index].3 + expected[next].3;
            if cut_sum > side && cut_sum > 0.0001 {
                side / cut_sum
            } else {
                1.0
            }
        })
        .collect();

    let mut corners = Vec::with_capacity(n);
    for index in 0..n {
        let vertex = vertices[index];
        let (d1, d2, radius, expected_cut) = expected[index];
        let ratio = edge_ratios[(index + n - 1) % n].min(edge_ratios[index]);
        let cut = expected_cut * ratio;
        if cut < 0.001 || radius < 0.001 || expected_cut < 0.001 {
            corners.push((vertex, vertex, vertex));
            continue;
        }
        let actual_radius = radius * cut / expected_cut;
        let center_direction = normalized(d1 + d2);
        let center_distance = (actual_radius * actual_radius + cut * cut).sqrt();
        let center = vertex + center_direction * center_distance;
        let incoming = vertex + d1 * cut;
        let outgoing = vertex + d2 * cut;
        corners.push((incoming, outgoing, center));
    }

    let mut cubics = Vec::with_capacity(n * 2);
    for index in 0..n {
        let current = corners[index];
        let next = corners[(index + 1) % n];
        cubics.push(arc_cubic(current.0, current.1, current.2));
        cubics.push(Cubic {
            start: current.1,
            control1: current.1,
            control2: next.0,
            end: next.0,
        });
    }
    (cubics, convexity)
}

fn arc_cubic(start: Point, end: Point, center: Point) -> Cubic {
    let start_vector = start - center;
    let end_vector = end - center;
    let cross_val = cross(start_vector, end_vector);
    let dot_product = dot(start_vector, end_vector);
    let mut angle = cross_val.atan2(dot_product);
    if angle.abs() < 0.0001 {
        return Cubic {
            start,
            control1: start,
            control2: end,
            end,
        };
    }
    if angle > std::f32::consts::PI {
        angle -= TAU;
    } else if angle < -std::f32::consts::PI {
        angle += TAU;
    }
    let tangent_scale = 4.0 / 3.0 * (angle / 4.0).tan();
    let start_tangent = Point {
        x: -start_vector.y,
        y: start_vector.x,
    };
    let end_tangent = Point {
        x: -end_vector.y,
        y: end_vector.x,
    };
    Cubic {
        start,
        control1: start + start_tangent * tangent_scale,
        control2: end - end_tangent * tangent_scale,
        end,
    }
}

fn ellipse_cubics(radius_x: f32, radius_y: f32, rotation: f32) -> Vec<Cubic> {
    let kappa = 0.5522848;
    let rotate = |point: Point| rotate_point(point, rotation);
    (0..4)
        .map(|index| {
            let start_angle = index as f32 * TAU / 4.0;
            let end_angle = start_angle + TAU / 4.0;
            let start = ellipse_point(start_angle, radius_x, radius_y);
            let end = ellipse_point(end_angle, radius_x, radius_y);
            let tangent_start = Point {
                x: -radius_x * start_angle.sin(),
                y: radius_y * start_angle.cos(),
            };
            let tangent_end = Point {
                x: -radius_x * end_angle.sin(),
                y: radius_y * end_angle.cos(),
            };
            Cubic {
                start: rotate(start),
                control1: rotate(Point {
                    x: start.x + tangent_start.x * kappa,
                    y: start.y + tangent_start.y * kappa,
                }),
                control2: rotate(Point {
                    x: end.x - tangent_end.x * kappa,
                    y: end.y - tangent_end.y * kappa,
                }),
                end: rotate(end),
            }
        })
        .collect()
}

fn ellipse_point(angle: f32, radius_x: f32, radius_y: f32) -> Point {
    Point {
        x: radius_x * angle.cos(),
        y: radius_y * angle.sin(),
    }
}

fn rotate_point(point: Point, rotation: f32) -> Point {
    let (sin, cos) = rotation.sin_cos();
    Point {
        x: point.x * cos - point.y * sin,
        y: point.x * sin + point.y * cos,
    }
}

fn distance(first: Point, second: Point) -> f32 {
    ((first.x - second.x).powi(2) + (first.y - second.y).powi(2)).sqrt()
}

fn dot(first: Point, second: Point) -> f32 {
    first.x * second.x + first.y * second.y
}

fn cross(first: Point, second: Point) -> f32 {
    first.x * second.y - first.y * second.x
}

fn normalized(point: Point) -> Point {
    let length = (point.x * point.x + point.y * point.y).sqrt();
    if length < 0.001 {
        Point { x: 0.0, y: 0.0 }
    } else {
        point * (1.0 / length)
    }
}

#[derive(Clone, PartialEq)]
struct MorphPath {
    cubics: Vec<(Cubic, Cubic)>,
}

fn morph_sequence(shapes: &[SpinnerShape]) -> Vec<MorphPath> {
    shapes
        .iter()
        .copied()
        .zip(shapes.iter().copied().cycle().skip(1))
        .map(|(from, to)| MorphPath {
            cubics: match_paths(&from.path(), &to.path()),
        })
        .collect()
}

fn morph_markup(morph: &MorphPath, progress: f32, scale: f32) -> String {
    let center = Point { x: 0.5, y: 0.5 };
    let cubics = morph
        .cubics
        .iter()
        .map(|(start, end)| interpolate_cubic(*start, *end, progress))
        .collect::<Vec<_>>();
    let first = svg_point(cubics[0].start, scale, center);
    let mut path = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1" preserveAspectRatio="xMidYMid meet"><path fill="currentColor" d="M{:.4} {:.4}"#,
        first.x, first.y
    );
    for cubic in cubics {
        let control1 = svg_point(cubic.control1, scale, center);
        let control2 = svg_point(cubic.control2, scale, center);
        let end = svg_point(cubic.end, scale, center);
        path.push_str(&format!(
            "C{:.4} {:.4} {:.4} {:.4} {:.4} {:.4}",
            control1.x, control1.y, control2.x, control2.y, end.x, end.y
        ));
    }
    path.push_str("Z\"/></svg>");
    path
}

fn svg_point(point: Point, scale: f32, center: Point) -> Point {
    Point {
        x: 0.5 + (point.x - center.x) * scale,
        y: 0.5 + (point.y - center.y) * scale,
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
}

impl Bounds {
    fn width(self) -> f32 {
        self.max_x - self.min_x
    }

    fn height(self) -> f32 {
        self.max_y - self.min_y
    }

    fn center(self) -> Point {
        Point {
            x: (self.min_x + self.max_x) * 0.5,
            y: (self.min_y + self.max_y) * 0.5,
        }
    }
}

fn curve_bounds(cubics: &[Cubic]) -> Bounds {
    let mut bounds = Bounds {
        min_x: f32::INFINITY,
        min_y: f32::INFINITY,
        max_x: f32::NEG_INFINITY,
        max_y: f32::NEG_INFINITY,
    };
    for cubic in cubics {
        for step in 0..=16 {
            let point = cubic.point(step as f32 / 16.0);
            bounds.min_x = bounds.min_x.min(point.x);
            bounds.min_y = bounds.min_y.min(point.y);
            bounds.max_x = bounds.max_x.max(point.x);
            bounds.max_y = bounds.max_y.max(point.y);
        }
    }
    bounds
}

fn shape_scale_factor(shapes: &[SpinnerShape]) -> f32 {
    shapes
        .iter()
        .copied()
        .map(SpinnerShape::path)
        .map(|shape| {
            let bounds = curve_bounds(&shape.cubics);
            let center = bounds.center();
            let max_radius = shape
                .cubics
                .iter()
                .flat_map(|cubic| [cubic.start, cubic.point(0.5)])
                .map(|point| distance(point, center))
                .fold(0.0, f32::max);
            let max_bounds = (2.0 * max_radius).max(0.001);
            let scale_x = bounds.width() / max_bounds;
            let scale_y = bounds.height() / max_bounds;
            scale_x.max(scale_y)
        })
        .fold(1.0, f32::min)
}

fn interpolate_cubic(start: Cubic, end: Cubic, progress: f32) -> Cubic {
    let lerp = |a: Point, b: Point| Point {
        x: a.x + (b.x - a.x) * progress,
        y: a.y + (b.y - a.y) * progress,
    };
    Cubic {
        start: lerp(start.start, end.start),
        control1: lerp(start.control1, end.control1),
        control2: lerp(start.control2, end.control2),
        end: lerp(start.end, end.end),
    }
}

fn match_paths(start: &ShapePath, end: &ShapePath) -> Vec<(Cubic, Cubic)> {
    let mapper = feature_mapper(start, end);
    let cut_point = mapper.map(0.0);
    let start = MeasuredOutline::new(start.cubics.clone());
    let end = MeasuredOutline::new(shift_outline(&end.cubics, cut_point));
    let mut start_index = 0;
    let mut end_index = 0;
    let mut start_cubic = start.cubics.get(start_index).cloned();
    let mut end_cubic = end.cubics.get(end_index).cloned();
    let mut result = Vec::new();

    while let (Some(start_cubic_value), Some(end_cubic_value)) =
        (start_cubic.as_ref(), end_cubic.as_ref())
    {
        let start_end = if start_index + 1 == start.cubics.len() {
            1.0
        } else {
            start_cubic_value.end_progress
        };
        let end_end = if end_index + 1 == end.cubics.len() {
            1.0
        } else {
            mapper.map_back(positive_mod(end_cubic_value.end_progress + cut_point, 1.0))
        };
        let matched_end = start_end.min(end_end);

        let (start_segment, next_start) = if start_end > matched_end + 0.0001 {
            let (left, right) = start_cubic_value.cut_at(matched_end);
            (left.cubic, Some(right))
        } else {
            (start_cubic_value.cubic, None)
        };
        let end_progress = positive_mod(mapper.map(matched_end) - cut_point, 1.0);
        let (end_segment, next_end) = if end_end > matched_end + 0.0001 {
            let (left, right) = end_cubic_value.cut_at(end_progress);
            (left.cubic, Some(right))
        } else {
            (end_cubic_value.cubic, None)
        };
        result.push((start_segment, end_segment));

        match next_start {
            Some(next) => start_cubic = Some(next),
            None => {
                start_index += 1;
                start_cubic = start.cubics.get(start_index).cloned();
            }
        }
        match next_end {
            Some(next) => end_cubic = Some(next),
            None => {
                end_index += 1;
                end_cubic = end.cubics.get(end_index).cloned();
            }
        }
    }
    assert!(
        start_cubic.is_none() && end_cubic.is_none(),
        "Morph outlines did not finish together"
    );
    result
}

#[derive(Clone)]
struct MeasuredCubic {
    cubic: Cubic,
    start_progress: f32,
    end_progress: f32,
    measured_size: f32,
}

impl MeasuredCubic {
    fn new(cubic: Cubic, start_progress: f32, end_progress: f32) -> Self {
        Self {
            measured_size: cubic_length(cubic),
            cubic,
            start_progress,
            end_progress,
        }
    }

    fn cut_at(&self, progress: f32) -> (Self, Self) {
        debug_assert!(
            progress >= self.start_progress - 0.001 && progress <= self.end_progress + 0.001,
            "cut progress {} outside [{}, {}]",
            progress,
            self.start_progress,
            self.end_progress
        );
        let progress = progress.clamp(self.start_progress, self.end_progress);
        let outline_size = (self.end_progress - self.start_progress).max(0.0001);
        let relative_progress = (progress - self.start_progress) / outline_size;
        let cut = find_cubic_cut_point(self.cubic, relative_progress * self.measured_size);
        let (left, right) = split_cubic(self.cubic, cut);
        (
            Self::new(left, self.start_progress, progress),
            Self::new(right, progress, self.end_progress),
        )
    }
}

#[derive(Clone)]
struct MeasuredOutline {
    cubics: Vec<MeasuredCubic>,
}

impl MeasuredOutline {
    fn new(cubics: Vec<Cubic>) -> Self {
        let lengths = cubics
            .iter()
            .map(|cubic| cubic_length(*cubic))
            .collect::<Vec<_>>();
        let total = lengths.iter().sum::<f32>().max(0.001);
        let mut progress = 0.0;
        let cubics = cubics
            .into_iter()
            .zip(lengths)
            .filter_map(|(cubic, length)| {
                let start = progress;
                progress += length / total;
                if length < 0.0001 {
                    None
                } else {
                    Some(MeasuredCubic::new(cubic, start, progress))
                }
            })
            .collect();
        Self { cubics }
    }
}

fn corner_features(cubics: &[Cubic], convex: &[bool]) -> Vec<FeaturePoint> {
    let boundaries = cubic_boundaries(cubics);
    convex
        .iter()
        .copied()
        .enumerate()
        .filter_map(|(index, convex)| {
            let cubic_index = index * 2;
            let cubic = cubics.get(cubic_index)?;
            if cubic_length(*cubic) < 0.0001 {
                return None;
            }
            Some(FeaturePoint {
                progress: (boundaries[cubic_index] + boundaries[cubic_index + 1]) * 0.5,
                point: cubic.point(0.5),
                convex,
            })
        })
        .collect()
}

fn feature_mapper(start: &ShapePath, end: &ShapePath) -> DoubleMapper {
    let mut candidates = start
        .features
        .iter()
        .enumerate()
        .flat_map(|(start_index, first)| {
            end.features
                .iter()
                .enumerate()
                .filter_map(move |(end_index, second)| {
                    if first.convex != second.convex {
                        return None;
                    }
                    Some((
                        distance(first.point, second.point),
                        start_index,
                        end_index,
                        first.progress,
                        second.progress,
                    ))
                })
        })
        .collect::<Vec<_>>();
    candidates.sort_by(|first, second| first.0.total_cmp(&second.0));

    let mut helper = MappingHelper::default();
    for (_, start_index, end_index, start_progress, end_progress) in candidates {
        helper.add(start_index, end_index, start_progress, end_progress);
    }
    if helper.pairs.is_empty() {
        return DoubleMapper::identity();
    }
    if helper.pairs.len() == 1 {
        let (start_progress, end_progress) = helper.pairs[0];
        return DoubleMapper::from_pairs(vec![
            (start_progress, end_progress),
            (
                positive_mod(start_progress + 0.5, 1.0),
                positive_mod(end_progress + 0.5, 1.0),
            ),
        ]);
    }
    DoubleMapper::from_pairs(helper.pairs)
}

#[derive(Default)]
struct MappingHelper {
    pairs: Vec<(f32, f32)>,
    used_start: Vec<usize>,
    used_end: Vec<usize>,
}

impl MappingHelper {
    fn add(&mut self, start_index: usize, end_index: usize, start: f32, end: f32) {
        if self.used_start.contains(&start_index) || self.used_end.contains(&end_index) {
            return;
        }
        let insertion = self
            .pairs
            .binary_search_by(|pair| pair.0.total_cmp(&start))
            .unwrap_or_else(|index| index);
        let count = self.pairs.len();
        if count > 0 {
            let before = self.pairs[(insertion + count - 1) % count];
            let after = self.pairs[insertion % count];
            if progress_distance(start, before.0) < 0.0001
                || progress_distance(start, after.0) < 0.0001
                || progress_distance(end, before.1) < 0.0001
                || progress_distance(end, after.1) < 0.0001
            {
                return;
            }
            if count > 1 && !progress_in_range(end, before.1, after.1) {
                return;
            }
        }
        self.pairs.insert(insertion, (start, end));
        self.used_start.push(start_index);
        self.used_end.push(end_index);
    }
}

fn progress_distance(first: f32, second: f32) -> f32 {
    let distance = (first - second).abs();
    distance.min(1.0 - distance)
}

fn progress_in_range(value: f32, start: f32, end: f32) -> bool {
    positive_mod(value - start, 1.0) <= positive_mod(end - start, 1.0)
}

#[derive(Clone)]
struct DoubleMapper {
    pairs: Vec<(f32, f32)>,
}

impl DoubleMapper {
    fn identity() -> Self {
        Self::from_pairs(vec![(0.0, 0.0), (0.5, 0.5)])
    }

    fn from_pairs(pairs: Vec<(f32, f32)>) -> Self {
        Self { pairs }
    }

    fn map(&self, progress: f32) -> f32 {
        self.interpolate(progress, &self.pairs)
    }

    fn map_back(&self, progress: f32) -> f32 {
        let reverse = self
            .pairs
            .iter()
            .map(|(start, end)| (*end, *start))
            .collect::<Vec<_>>();
        self.interpolate(progress, &reverse)
    }

    fn interpolate(&self, progress: f32, pairs: &[(f32, f32)]) -> f32 {
        let progress = positive_mod(progress, 1.0);
        for index in 0..pairs.len() {
            let current = pairs[index];
            let next = pairs[(index + 1) % pairs.len()];
            let source_size = positive_mod(next.0 - current.0, 1.0);
            let source_distance = positive_mod(progress - current.0, 1.0);
            if source_distance <= source_size + 0.0001 {
                let amount = if source_size < 0.0001 {
                    0.5
                } else {
                    (source_distance / source_size).clamp(0.0, 1.0)
                };
                let target_size = positive_mod(next.1 - current.1, 1.0);
                return positive_mod(current.1 + target_size * amount, 1.0);
            }
        }
        progress
    }
}

fn shift_outline(cubics: &[Cubic], progress: f32) -> Vec<Cubic> {
    let progress = positive_mod(progress, 1.0);
    if progress == 0.0 {
        return cubics.to_vec();
    }
    let measured = MeasuredOutline::new(cubics.to_vec());
    let index = measured
        .cubics
        .iter()
        .position(|cubic| progress <= cubic.end_progress)
        .unwrap_or(measured.cubics.len() - 1);
    let (left, right) = measured.cubics[index].cut_at(progress);
    let mut result = Vec::with_capacity(measured.cubics.len() + 1);
    result.push(right.cubic);
    result.extend(measured.cubics[index + 1..].iter().map(|cubic| cubic.cubic));
    result.extend(measured.cubics[..index].iter().map(|cubic| cubic.cubic));
    if left.measured_size > 0.0001 {
        result.push(left.cubic);
    }
    result
}

fn positive_mod(value: f32, modulus: f32) -> f32 {
    value.rem_euclid(modulus)
}

/// Returns `cubics.len() + 1` cumulative progress boundaries starting at `0.0`,
/// so cubic `i` spans `[boundaries[i], boundaries[i + 1]]`.
fn cubic_boundaries(cubics: &[Cubic]) -> Vec<f32> {
    let lengths = cubics
        .iter()
        .map(|cubic| cubic_length(*cubic))
        .collect::<Vec<_>>();
    let total = lengths.iter().sum::<f32>().max(0.001);
    let mut boundaries = Vec::with_capacity(cubics.len() + 1);
    boundaries.push(0.0);
    let mut progress = 0.0;
    for length in lengths {
        progress += length / total;
        boundaries.push(progress);
    }
    boundaries
}

fn cubic_length(cubic: Cubic) -> f32 {
    let mut length = 0.0;
    let mut previous = cubic.start;
    for index in 1..=16 {
        let point = cubic.point(index as f32 / 16.0);
        length += distance(previous, point);
        previous = point;
    }
    length
}

fn find_cubic_cut_point(cubic: Cubic, distance_from_start: f32) -> f32 {
    let total = cubic_length(cubic);
    if distance_from_start <= 0.0 {
        return 0.0;
    }
    if distance_from_start >= total {
        return 1.0;
    }
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..20 {
        let middle = (low + high) * 0.5;
        if cubic_length_to(cubic, middle) < distance_from_start {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) * 0.5
}

fn cubic_length_to(cubic: Cubic, progress: f32) -> f32 {
    let progress = progress.clamp(0.0, 1.0);
    let mut length = 0.0;
    let mut previous = cubic.start;
    for index in 1..=24 {
        let point = cubic.point(progress * index as f32 / 24.0);
        length += distance(previous, point);
        previous = point;
    }
    length
}

fn split_cubic(cubic: Cubic, progress: f32) -> (Cubic, Cubic) {
    let lerp = |a: Point, b: Point| Point {
        x: a.x + (b.x - a.x) * progress,
        y: a.y + (b.y - a.y) * progress,
    };
    let ab = lerp(cubic.start, cubic.control1);
    let bc = lerp(cubic.control1, cubic.control2);
    let cd = lerp(cubic.control2, cubic.end);
    let abc = lerp(ab, bc);
    let bcd = lerp(bc, cd);
    let midpoint = lerp(abc, bcd);
    (
        Cubic {
            start: cubic.start,
            control1: ab,
            control2: abc,
            end: midpoint,
        },
        Cubic {
            start: midpoint,
            control1: bcd,
            control2: cd,
            end: cubic.end,
        },
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct AnimationFrame {
    morph_index: u64,
    morph_progress: f32,
    global_rotation: f32,
}

impl Default for AnimationFrame {
    fn default() -> Self {
        Self {
            morph_index: 0,
            morph_progress: 0.0,
            global_rotation: 0.0,
        }
    }
}

fn animate_frame(
    frame: Signal<AnimationFrame>,
    started: Instant,
    generation: Arc<AtomicU64>,
    my_generation: u64,
) {
    request_animation_frame(move |_| {
        if generation.load(Ordering::Relaxed) != my_generation {
            return;
        }
        if reduce_motion() {
            frame.set(AnimationFrame::default());
            return;
        }

        let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
        let morph_position = elapsed_ms / MORPH_DURATION_MS;
        let morph_index = morph_position.floor() as u64;
        // Keep unclamped so the underdamped spring overshoots (~1.095) on rotation.
        // Note: if `nsh_core::Spring::progress` expects seconds instead of ms,
        // divide `(morph_position.fract() * MORPH_DURATION_MS)` by `1000.0`.
        let morph_progress =
            MORPH_SPRING.progress((morph_position.fract() * MORPH_DURATION_MS) as f32);
        let global_rotation = (elapsed_ms / ROTATION_DURATION_MS).rem_euclid(1.0) as f32 * 360.0;

        frame.set(AnimationFrame {
            morph_index,
            morph_progress,
            global_rotation,
        });
        animate_frame(frame, started, generation, my_generation);
    });
}

/// Properties shared by M3 Expressive loading indicators.
#[derive(Clone, Debug, PartialEq, Props)]
pub struct LoadingIndicatorProps {
    /// Active indicator size in logical pixels. Defaults to 38.
    pub size: Prop<Option<f32>>,
    /// The sequence of shapes to rotate through. At least two are required.
    pub shapes: Prop<Option<Vec<SpinnerShape>>>,
    /// Accessible name announced while the indicator is visible.
    pub accessibility_label: Prop<Option<SharedString>>,
}

#[derive(Clone, Copy)]
enum LoadingIndicatorVariant {
    Uncontained,
    Contained,
}

fn indicator(props: LoadingIndicatorProps, variant: LoadingIndicatorVariant) -> impl IntoElement {
    let shapes = computed(move || {
        let shapes = props.shapes.get().unwrap_or_else(|| {
            vec![
                SpinnerShape::SoftBurst,
                SpinnerShape::Cookie9Sided,
                SpinnerShape::Pentagon,
                SpinnerShape::Pill,
                SpinnerShape::Sunny,
                SpinnerShape::Cookie4Sided,
                SpinnerShape::Oval,
            ]
        });
        assert!(
            shapes.len() > 1,
            "LoadingIndicator requires at least two shapes"
        );
        shapes
    });
    let morphs = computed(move || morph_sequence(&shapes.get()));
    let active_size = move || props.size.get().unwrap_or(INDICATOR_SIZE).max(0.0);
    let container_size = move || active_size() * (CONTAINER_SIZE / INDICATOR_SIZE);
    let scale_factor =
        computed(move || shape_scale_factor(&shapes.get()) * (INDICATOR_SIZE / CONTAINER_SIZE));
    let frame = signal(AnimationFrame::default());
    let generation = Arc::new(AtomicU64::new(0));
    {
        let generation = Arc::clone(&generation);
        effect(move || {
            let next_gen = generation.fetch_add(1, Ordering::Relaxed) + 1;
            if reduce_motion() {
                frame.set(AnimationFrame::default());
            } else {
                animate_frame(frame, Instant::now(), Arc::clone(&generation), next_gen);
            }
        });
    }
    let label = move || {
        props
            .accessibility_label
            .get()
            .unwrap_or_else(|| "Loading".into())
    };
    let active_color = match variant {
        LoadingIndicatorVariant::Contained => {
            move || theme().adaptive(|colors| colors.on_primary_container)
        }
        LoadingIndicatorVariant::Uncontained => move || theme().adaptive(|colors| colors.primary),
    };
    let content = svg(move || {
        let current = frame.get();
        morphs.with(|morphs| {
            let index = (current.morph_index % morphs.len() as u64) as usize;
            ImageSrc::svg_markup(&morph_markup(
                &morphs[index],
                current.morph_progress.clamp(0.0, 1.0),
                scale_factor.get(),
            ))
        })
    })
    .size(move || px(container_size()))
    .text_color(active_color)
    .rotate(move || {
        deg(if reduce_motion() {
            0.0
        } else {
            let current = frame.get();
            let morph_rotation = (current.morph_index % 4) as f32 * 90.0;
            morph_rotation + current.morph_progress * 90.0 + current.global_rotation
        })
    });

    if matches!(variant, LoadingIndicatorVariant::Contained) {
        view()
            .size(move || px(container_size()))
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(move || theme().adaptive(|colors| colors.primary_container))
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(label)
            .child(content)
    } else {
        view()
            .size(move || px(container_size()))
            .items_center()
            .justify_center()
            .accessible(true)
            .role(AccessibilityRole::Progressbar)
            .label(label)
            .child(content)
    }
}

/// An uncontained M3 Expressive loading indicator.
#[component]
pub fn LoadingIndicator(props: LoadingIndicatorProps) -> impl IntoElement {
    indicator(props, LoadingIndicatorVariant::Uncontained)
}

/// An M3 Expressive loading indicator with a circular contrast container.
#[component]
pub fn ContainedLoadingIndicator(props: LoadingIndicatorProps) -> impl IntoElement {
    indicator(props, LoadingIndicatorVariant::Contained)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn default_shapes() -> Vec<SpinnerShape> {
        vec![
            SpinnerShape::SoftBurst,
            SpinnerShape::Cookie9Sided,
            SpinnerShape::Pentagon,
            SpinnerShape::Pill,
            SpinnerShape::Sunny,
            SpinnerShape::Cookie4Sided,
            SpinnerShape::Oval,
        ]
    }

    fn assert_close(first: Point, second: Point) {
        assert!((first.x - second.x).abs() < 0.001);
        assert!((first.y - second.y).abs() < 0.001);
    }

    fn assert_valid_outline(cubics: &[Cubic]) {
        assert!(!cubics.is_empty());
        for cubic in cubics {
            for step in 0..=8 {
                let point = cubic.point(step as f32 / 8.0);
                assert!(point.x.is_finite());
                assert!(point.y.is_finite());
                assert!((-0.01..=1.01).contains(&point.x));
                assert!((-0.01..=1.01).contains(&point.y));
            }
        }
        for pair in cubics.windows(2) {
            assert_close(pair[0].end, pair[1].start);
        }
        assert_close(cubics.last().unwrap().end, cubics[0].start);
    }

    #[test]
    fn default_shapes_are_normalized_and_closed() {
        for shape in default_shapes() {
            assert_valid_outline(&shape.path().cubics);
        }
        assert!(shape_scale_factor(&default_shapes()) > 0.0);
    }

    #[test]
    fn pill_has_no_backwards_edge_segments() {
        let (vertices, rounding) = pill_geometry();
        let (cubics, _) = rounded_polygon_cubics(&vertices, &rounding);
        for index in 0..vertices.len() {
            let edge_dir = normalized(vertices[(index + 1) % vertices.len()] - vertices[index]);
            let seg = cubics[index * 2 + 1];
            let seg_vec = seg.end - seg.start;
            assert!(
                dot(edge_dir, seg_vec) >= -0.0001,
                "pill edge {index} folded backwards"
            );
        }
        assert_eq!(SpinnerShape::Pill.path().features.len(), 6);
    }

    #[test]
    fn star_and_cookie_convexity_matches_geometry() {
        let soft_burst = SpinnerShape::SoftBurst.path();
        assert!(!soft_burst.features[0].convex);
        assert!(soft_burst.features[1].convex);

        let cookie4 = SpinnerShape::Cookie4Sided.path();
        assert!(cookie4.features[0].convex);
        assert!(!cookie4.features[1].convex);
    }

    #[test]
    fn default_morphs_are_closed_at_both_endpoints() {
        let shapes = default_shapes();
        for morph in morph_sequence(&shapes) {
            for progress in [0.0, 0.5, 1.0] {
                let cubics = morph
                    .cubics
                    .iter()
                    .map(|(start, end)| interpolate_cubic(*start, *end, progress))
                    .collect::<Vec<_>>();
                assert_valid_outline(&cubics);
            }
        }
    }

    #[test]
    fn morphs_have_matched_segments() {
        let shapes = default_shapes();
        for morph in morph_sequence(&shapes) {
            assert!(morph.cubics.len() > 1);
        }
    }

    #[test]
    fn morph_endpoints_keep_the_target_bounds() {
        let shapes = default_shapes();
        let morphs = morph_sequence(&shapes);
        for index in 0..shapes.len() {
            let source = shapes[index].path();
            let target = shapes[(index + 1) % shapes.len()].path();
            let cut_point = feature_mapper(&source, &target).map(0.0);
            let expected = curve_bounds(&shift_outline(&target.cubics, cut_point));
            let actual = curve_bounds(
                &morphs[index]
                    .cubics
                    .iter()
                    .map(|(_, end)| *end)
                    .collect::<Vec<_>>(),
            );
            assert!(
                (actual.min_x - expected.min_x).abs() < 0.002,
                "morph {index} min x {} != {}",
                actual.min_x,
                expected.min_x
            );
            assert!(
                (actual.min_y - expected.min_y).abs() < 0.002,
                "morph {index} min y {} != {}",
                actual.min_y,
                expected.min_y
            );
            assert!(
                (actual.max_x - expected.max_x).abs() < 0.002,
                "morph {index} max x {} != {}",
                actual.max_x,
                expected.max_x
            );
            assert!(
                (actual.max_y - expected.max_y).abs() < 0.002,
                "morph {index} max y {} != {}",
                actual.max_y,
                expected.max_y
            );
        }
    }

    #[test]
    fn scaled_morphs_remain_inside_the_svg_view_box() {
        let shapes = default_shapes();
        let scale = shape_scale_factor(&shapes) * (INDICATOR_SIZE / CONTAINER_SIZE);
        let center = Point { x: 0.5, y: 0.5 };
        for morph in morph_sequence(&shapes) {
            for step in 0..=20 {
                let progress = step as f32 / 20.0;
                let cubics = morph
                    .cubics
                    .iter()
                    .map(|(start, end)| interpolate_cubic(*start, *end, progress))
                    .collect::<Vec<_>>();
                for cubic in cubics {
                    for sample in 0..=8 {
                        let point = svg_point(cubic.point(sample as f32 / 8.0), scale, center);
                        assert!((-0.001..=1.001).contains(&point.x));
                        assert!((-0.001..=1.001).contains(&point.y));
                    }
                }
            }
        }
    }

    #[test]
    fn morph_markup_uses_the_normalized_view_box() {
        let shapes = default_shapes();
        let morph = &morph_sequence(&shapes)[0];
        let markup = morph_markup(morph, 0.5, shape_scale_factor(&shapes));
        assert!(markup.contains("viewBox=\"0 0 1 1\""));
        assert!(!markup.contains("NaN"));
        assert!(!markup.contains("inf"));
    }
}
