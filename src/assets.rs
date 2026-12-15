use crate::model::{LatencyQuality, ProbeSample};
use crate::ui::theme;
use eframe::egui::{self, Color32, Painter, Pos2, Rect, Stroke, Vec2};
use std::f32::consts::{FRAC_PI_4, TAU};

const APP_ICON_SIZE: u32 = 64;
const APP_ICON_RGBA: &[u8] = include_bytes!("../assets/app-icon-64.rgba");
const _: () = assert!(APP_ICON_RGBA.len() == (APP_ICON_SIZE * APP_ICON_SIZE * 4) as usize);

/// Returns the embedded 64×64 RGBA window/taskbar icon generated from `assets/app-icon.png`.
#[must_use]
pub fn build_app_icon() -> egui::IconData {
    egui::IconData {
        rgba: APP_ICON_RGBA.to_vec(),
        width: APP_ICON_SIZE,
        height: APP_ICON_SIZE,
    }
}

/// Paints the custom tactical radar emblem in the app header.
pub fn paint_brand_emblem(painter: &Painter, rect: Rect, active: bool, time_secs: f64) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.5;

    painter.rect_filled(rect, 10.0, theme::BG_SURFACE);
    painter.rect_stroke(
        rect,
        10.0,
        Stroke::new(
            1.0,
            if active {
                theme::ACCENT.gamma_multiply(0.75)
            } else {
                theme::BORDER_SUBTLE
            },
        ),
        egui::StrokeKind::Inside,
    );

    // Concentric telemetry rings.
    painter.circle_stroke(
        center,
        radius * 0.72,
        Stroke::new(1.0, theme::BORDER_STRONG),
    );
    painter.circle_stroke(
        center,
        radius * 0.44,
        Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.32)),
    );

    // Crosshair ticks.
    let tick_in = radius * 0.62;
    let tick_out = radius * 0.80;
    let tick_stroke = Stroke::new(1.2, theme::ACCENT.gamma_multiply(0.5));
    for dir in [
        Vec2::new(1.0, 0.0),
        Vec2::new(-1.0, 0.0),
        Vec2::new(0.0, 1.0),
        Vec2::new(0.0, -1.0),
    ] {
        painter.line_segment([center + dir * tick_in, center + dir * tick_out], tick_stroke);
    }

    // Radar sweep arm (rotates smoothly while pinging, rests at -45 deg when idle).
    let angle = if active {
        (time_secs as f32 * 2.4) % TAU
    } else {
        -FRAC_PI_4
    };
    let arm_dir = Vec2::new(angle.cos(), angle.sin());
    let arm_tip = center + arm_dir * (radius * 0.70);
    painter.line_segment([center, arm_tip], Stroke::new(1.8, theme::ACCENT));

    // Trailing pulse dot near tip.
    let blip = center + arm_dir * (radius * 0.52);
    painter.circle_filled(blip, 2.2, theme::GOOD);
    painter.circle_filled(center, 3.0, theme::ACCENT);
}

/// Paints a 4-bar precision signal quality meter.
pub fn paint_signal_bars(
    painter: &Painter,
    rect: Rect,
    quality: Option<LatencyQuality>,
    active: bool,
    time_secs: f64,
) {
    const BAR_COUNT: usize = 4;
    let gap = 2.5_f32;
    let bar_width = ((rect.width() - gap * (BAR_COUNT as f32 - 1.0)) / BAR_COUNT as f32).max(2.5);
    let lit_bars = quality.map_or(0, LatencyQuality::bars) as usize;
    let active_color = quality.map_or(theme::ACCENT, theme::quality_color);
    let anim_bar = if active && quality.is_none() {
        Some(((time_secs * 5.0) as usize) % BAR_COUNT)
    } else {
        None
    };

    for i in 0..BAR_COUNT {
        let frac = (i as f32 + 1.0) / BAR_COUNT as f32;
        let h = rect.height() * (0.28 + 0.72 * frac);
        let x = rect.left() + i as f32 * (bar_width + gap);
        let bar_rect = Rect::from_min_max(
            Pos2::new(x, rect.bottom() - h),
            Pos2::new(x + bar_width, rect.bottom()),
        );
        let color = if i < lit_bars {
            active_color
        } else if anim_bar == Some(i) {
            theme::ACCENT.gamma_multiply(0.85)
        } else {
            theme::BORDER_STRONG
        };
        painter.rect_filled(bar_rect, 1.5, color);
    }
}

/// Paints a compact live latency sparkline for up to `max_probes` probes.
pub fn paint_sparkline(
    painter: &Painter,
    rect: Rect,
    samples: &[ProbeSample],
    max_probes: u8,
    line_color: Color32,
) {
    // Subtle baseline track.
    painter.rect_filled(rect, 4.0, theme::BG_BASE.gamma_multiply(0.75));
    painter.rect_stroke(
        rect,
        4.0,
        Stroke::new(1.0, theme::BORDER_SUBTLE.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );

    let pad_x = 6.0_f32;
    let pad_y = 5.0_f32;
    let inner = rect.shrink2(Vec2::new(pad_x, pad_y));
    if inner.width() <= 4.0 || inner.height() <= 4.0 {
        return;
    }

    // Midline guide.
    let mid_y = inner.center().y;
    painter.line_segment(
        [Pos2::new(inner.left(), mid_y), Pos2::new(inner.right(), mid_y)],
        Stroke::new(1.0, theme::BORDER_SUBTLE.gamma_multiply(0.45)),
    );

    if samples.is_empty() {
        return;
    }

    let limit = usize::from(max_probes.max(2));
    let mut min_v = u32::MAX;
    let mut max_v = 0u32;
    for &s in samples.iter().take(limit) {
        if let ProbeSample::ReplyMs(ms) = s {
            min_v = min_v.min(ms);
            max_v = max_v.max(ms);
        }
    }

    let slots = f32::from(max_probes.max(2) - 1);
    let step_x = inner.width() / slots;

    // Normalize Y with a sensible minimum spread of 16ms so ultra-stable pings look calm, not jittery.
    let (low, high) = if min_v <= max_v {
        let spread = (max_v - min_v).max(16) as f32;
        let center_v = (min_v as f32 + max_v as f32) * 0.5;
        (center_v - spread * 0.55, center_v + spread * 0.55)
    } else {
        (0.0, 100.0)
    };

    let mut prev_point: Option<Pos2> = None;
    for (i, &sample) in samples.iter().enumerate().take(limit) {
        let x = inner.left() + i as f32 * step_x;
        match sample {
            ProbeSample::ReplyMs(ms) => {
                let norm = ((ms as f32 - low) / (high - low)).clamp(0.0, 1.0);
                // Lower ping = higher on chart? No, intuitive latency charts have higher ms higher up.
                let y = inner.bottom() - norm * inner.height();
                let pt = Pos2::new(x, y);
                if let Some(prev) = prev_point {
                    painter.line_segment([prev, pt], Stroke::new(1.8, line_color));
                }
                painter.circle_filled(pt, 2.2, line_color);
                prev_point = Some(pt);
            }
            ProbeSample::Timeout => {
                // Break the line and mark the timeout clearly with a small red X.
                prev_point = None;
                let c = Pos2::new(x, inner.top() + 3.0);
                let d = 2.6;
                let s = Stroke::new(1.4, theme::POOR);
                painter.line_segment([c + Vec2::new(-d, -d), c + Vec2::new(d, d)], s);
                painter.line_segment([c + Vec2::new(-d, d), c + Vec2::new(d, -d)], s);
            }
        }
    }
}

/// Paints a sleek circular progress indicator (used for active single-row probing).
pub fn paint_progress_ring(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    progress: f32,
    color: Color32,
) {
    painter.circle_stroke(center, radius, Stroke::new(2.0, theme::BORDER_STRONG));
    let clamped = progress.clamp(0.0, 1.0);
    if clamped <= 0.01 {
        return;
    }
    let segments = 24;
    let max_angle = clamped * TAU;
    let start_angle = -std::f32::consts::FRAC_PI_2;
    let mut points = Vec::with_capacity(segments + 1);
    for i in 0..=segments {
        let t = i as f32 / segments as f32;
        let a = start_angle + t * max_angle;
        points.push(center + Vec2::new(a.cos(), a.sin()) * radius);
    }
    painter.add(egui::Shape::line(points, Stroke::new(2.2, color)));
}
