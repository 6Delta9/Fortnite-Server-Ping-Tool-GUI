pub mod theme;

use crate::assets;
use crate::model::{
    LOCATIONS, Region, RegionFilter, ServerResult, ServerState, SortMode, TestPreset,
    count_for_filter, find_best_server, format_summary_report, indices_for_filter, visible_indices,
};
use crate::ping::{PingCoordinator, WorkerEvent};
use eframe::egui::{
    self, Align, CornerRadius, CursorIcon, FontId, Key, Layout, Margin, RichText, Sense, Stroke,
    Vec2,
};
use std::time::{Duration, Instant};

const FILTER_TABS: [RegionFilter; 7] = [
    RegionFilter::All,
    RegionFilter::Only(Region::NorthAmerica),
    RegionFilter::Only(Region::Europe),
    RegionFilter::Only(Region::MiddleEast),
    RegionFilter::Only(Region::Brazil),
    RegionFilter::Only(Region::Asia),
    RegionFilter::Only(Region::Oceania),
];

const COL_ACTION_W: f32 = 76.0;
const COL_LOSS_W: f32 = 54.0;
const COL_RANGE_W: f32 = 122.0;
const COL_AVG_W: f32 = 78.0;
const COL_SPARK_W: f32 = 124.0;
const SPARKLINE_MIN_WIDTH: f32 = 840.0;

pub struct FortnitePingApp {
    filter: RegionFilter,
    sort_mode: SortMode,
    preset: TestPreset,
    results: Vec<ServerResult>,
    coordinator: PingCoordinator,
    active_run_label: String,
    copied_until: Option<Instant>,
}

impl FortnitePingApp {
    #[must_use]
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_theme(&cc.egui_ctx);
        let mut app = Self {
            filter: RegionFilter::All,
            sort_mode: SortMode::BestPing,
            preset: TestPreset::Quick,
            results: vec![ServerResult::default(); LOCATIONS.len()],
            coordinator: PingCoordinator::new(),
            active_run_label: String::new(),
            copied_until: None,
        };
        // Auto-start a quick pass on launch so users see live results with zero clicks.
        app.start_filtered_test();
        app
    }

    fn start_filtered_test(&mut self) {
        let indices = indices_for_filter(self.filter);
        let label = self.filter.label().to_owned();
        self.start_indices(&indices, label);
    }

    fn start_single_test(&mut self, index: usize) {
        let label = LOCATIONS
            .get(index)
            .map_or_else(|| "server".to_owned(), |l| l.name.to_owned());
        self.start_indices(&[index], label);
    }

    fn start_indices(&mut self, indices: &[usize], label: String) {
        if indices.is_empty() {
            return;
        }
        let probes = self.preset.probes();
        // Any previously active rows outside the new target set must wind down cleanly
        // so they are never stranded in Resolving/Testing when `active_run_id` advances.
        for (idx, res) in self.results.iter_mut().enumerate() {
            if indices.contains(&idx) {
                res.reset_for_test(probes);
            } else if res.state.is_active() {
                res.state = if res.samples.is_empty() {
                    ServerState::Idle
                } else {
                    ServerState::Stopped
                };
            }
        }
        self.active_run_label = label;
        let _ = self.coordinator.start_run(indices, probes);
    }

    fn stop_test(&mut self) {
        self.coordinator.request_stop();
    }

    fn clear_results(&mut self) {
        if self.coordinator.is_running() {
            return;
        }
        self.results = vec![ServerResult::default(); LOCATIONS.len()];
        self.copied_until = None;
    }

    fn poll_worker_events(&mut self) {
        let results = &mut self.results;
        self.coordinator.drain_events(|event| match event {
            WorkerEvent::Resolved { index, ip, .. } => {
                if let Some(res) = results.get_mut(index) {
                    res.resolved_ip = Some(ip);
                    res.state = ServerState::Testing;
                }
            }
            WorkerEvent::Probe { index, sample, .. } => {
                if let Some(res) = results.get_mut(index) {
                    if !matches!(res.state, ServerState::Failed(_)) {
                        res.state = ServerState::Testing;
                    }
                    res.push_sample(sample);
                }
            }
            WorkerEvent::Failed { index, message, .. } => {
                if let Some(res) = results.get_mut(index) {
                    res.state = ServerState::Failed(message);
                }
            }
            WorkerEvent::Finished { index, stopped, .. } => {
                if let Some(res) = results.get_mut(index)
                    && !matches!(res.state, ServerState::Failed(_))
                {
                    res.state = if stopped {
                        ServerState::Stopped
                    } else {
                        ServerState::Complete
                    };
                }
            }
        });
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let any_widget_focused = ctx.memory(|m| m.focused().is_some());
        ctx.input(|input| {
            if input.key_pressed(Key::Escape) && self.coordinator.is_running() {
                self.stop_test();
            } else if !any_widget_focused && input.key_pressed(Key::Space) {
                if self.coordinator.is_running() {
                    self.stop_test();
                } else {
                    self.start_filtered_test();
                }
            } else if input.key_pressed(Key::S) {
                self.sort_mode = self.sort_mode.toggle();
            } else if input.key_pressed(Key::Q) {
                self.preset = self.preset.toggle();
            } else {
                let digit_keys = [
                    Key::Num1,
                    Key::Num2,
                    Key::Num3,
                    Key::Num4,
                    Key::Num5,
                    Key::Num6,
                    Key::Num7,
                ];
                for (key, filter) in digit_keys.into_iter().zip(FILTER_TABS) {
                    if input.key_pressed(key) {
                        self.filter = filter;
                        break;
                    }
                }
            }
        });
    }

    fn has_any_results(&self) -> bool {
        self.results.iter().any(|r| !r.samples.is_empty())
    }

    fn has_results_in_filter(&self) -> bool {
        indices_for_filter(self.filter).into_iter().any(|idx| {
            self.results
                .get(idx)
                .is_some_and(|r| !r.samples.is_empty())
        })
    }

    fn has_attempted_in_filter(&self) -> bool {
        indices_for_filter(self.filter).into_iter().any(|idx| {
            self.results
                .get(idx)
                .is_some_and(|r| !matches!(r.state, ServerState::Idle))
        })
    }

    fn render_header(&mut self, ui: &mut egui::Ui, time_secs: f64) {
        let now = Instant::now();
        if self.copied_until.is_some_and(|until| now >= until) {
            self.copied_until = None;
        }
        let is_running = self.coordinator.is_running();

        ui.horizontal(|ui| {
            let (emblem_rect, _) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::hover());
            assets::paint_brand_emblem(ui.painter(), emblem_rect, is_running, time_secs);
            ui.add_space(theme::SPACE_SM);

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    RichText::new("FORTNITE PING")
                        .font(FontId::proportional(20.0))
                        .strong()
                        .color(theme::INK_PRIMARY),
                );
                ui.label(
                    RichText::new("Find your lowest-latency Fortnite matchmaking region")
                        .font(FontId::proportional(12.5))
                        .color(theme::INK_SECONDARY),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Windows Native badge
                egui::Frame::new()
                    .fill(theme::BG_SURFACE)
                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .corner_radius(theme::RADIUS_SM)
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            let dot_color = if is_running {
                                theme::ACCENT
                            } else {
                                theme::GOOD
                            };
                            ui.label(RichText::new("●").color(dot_color).size(10.0));
                            ui.label(
                                RichText::new("Windows Native")
                                    .color(theme::INK_SECONDARY)
                                    .size(12.0),
                            );
                        });
                    })
                    .response
                    .on_hover_text("Direct Windows ICMP echo — no command window");

                if self.has_any_results() {
                    // Copy report button
                    let is_copied = self.copied_until.is_some();
                    let label = if is_copied {
                        "✓ Copied"
                    } else {
                        "Copy Report"
                    };
                    let copy_btn = egui::Button::new(
                        RichText::new(label)
                            .color(if is_copied {
                                theme::GOOD
                            } else {
                                theme::INK_PRIMARY
                            })
                            .size(12.5),
                    )
                    .fill(theme::BG_SURFACE)
                    .stroke(Stroke::new(
                        1.0,
                        if is_copied {
                            theme::GOOD.gamma_multiply(0.6)
                        } else {
                            theme::BORDER_SUBTLE
                        },
                    ))
                    .min_size(Vec2::new(94.0, 28.0));

                    if ui
                        .add(copy_btn)
                        .on_hover_text("Copy formatted ping summary to clipboard")
                        .clicked()
                    {
                        let report = format_summary_report(&self.results, self.filter);
                        ui.ctx().copy_text(report);
                        self.copied_until = Some(Instant::now() + Duration::from_secs(2));
                    }

                    // Clear results button when idle
                    if !is_running {
                        let clear_btn = egui::Button::new(
                            RichText::new("Clear")
                                .color(theme::INK_SECONDARY)
                                .size(12.5),
                        )
                        .fill(theme::BG_SURFACE)
                        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                        .min_size(Vec2::new(58.0, 28.0));

                        if ui
                            .add(clear_btn)
                            .on_hover_text("Reset all ping results")
                            .clicked()
                        {
                            self.clear_results();
                        }
                    }
                }
            });
        });
    }

    fn render_hero_banner(&mut self, ui: &mut egui::Ui, best_idx: Option<usize>) {
        let is_running = self.coordinator.is_running();
        let is_stopping = self.coordinator.is_stopping();
        let (done_probes, total_probes) = self.coordinator.probe_progress();
        let all_failed_in_view =
            best_idx.is_none() && !is_running && self.has_attempted_in_filter();

        let frame_stroke = if best_idx.is_some() {
            Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.45))
        } else if all_failed_in_view {
            Stroke::new(1.0, theme::POOR.gamma_multiply(0.45))
        } else {
            Stroke::new(1.0, theme::BORDER_SUBTLE)
        };

        let show_full_meta = ui.available_width() >= 760.0;

        egui::Frame::new()
            .fill(theme::BG_SURFACE)
            .stroke(frame_stroke)
            .corner_radius(theme::RADIUS_LG)
            .inner_margin(Margin::symmetric(18, 14))
            .show(ui, |ui| {
                ui.set_min_height(64.0);
                ui.horizontal(|ui| {
                    // Left: Best Fortnite region recommendation, active status, error recovery, or ready state
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        if let Some(idx) = best_idx
                            && let Some(loc) = LOCATIONS.get(idx)
                            && let Some(res) = self.results.get(idx)
                        {
                            let m = res.metrics();
                            let avg_ms = m.avg_ms.unwrap_or(0.0);
                            let q_color = m.quality.map_or(theme::ACCENT, theme::quality_color);

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                ui.label(
                                    RichText::new(format!(
                                        "★ BEST MATCH  ·  Set Fortnite to {}",
                                        loc.fortnite_region
                                    ))
                                    .font(FontId::proportional(11.5))
                                    .strong()
                                    .color(theme::ACCENT),
                                );
                                if let Some(q) = m.quality {
                                    egui::Frame::new()
                                        .fill(q_color.gamma_multiply(0.16))
                                        .stroke(Stroke::new(1.0, q_color.gamma_multiply(0.45)))
                                        .corner_radius(4.0)
                                        .inner_margin(Margin::symmetric(6, 1))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(q.label())
                                                    .font(FontId::proportional(10.0))
                                                    .strong()
                                                    .color(q_color),
                                            );
                                        });
                                }
                            });

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                ui.label(
                                    RichText::new(format!("{} ({})", loc.name, loc.code))
                                        .font(FontId::proportional(20.0))
                                        .strong()
                                        .color(theme::INK_PRIMARY),
                                );
                                ui.label(
                                    RichText::new(format!("{avg_ms:.0} ms"))
                                        .font(FontId::monospace(20.0))
                                        .strong()
                                        .color(q_color),
                                );
                                if let Some(q) = m.quality
                                    && show_full_meta
                                {
                                    ui.label(
                                        RichText::new(q.summary())
                                            .font(FontId::proportional(12.5))
                                            .color(theme::INK_SECONDARY),
                                    );
                                }
                                if show_full_meta {
                                    let jitter_str = m
                                        .jitter_ms
                                        .map_or_else(|| "—".to_owned(), |j| format!("±{j:.0} ms"));
                                    ui.label(
                                        RichText::new(format!(
                                            "·  Jitter {jitter_str}  ·  Loss {:.0}%",
                                            m.loss_pct
                                        ))
                                        .font(FontId::proportional(12.0))
                                        .color(theme::INK_DIM),
                                    );
                                }
                            });
                        } else if is_running {
                            ui.label(
                                RichText::new(if is_stopping {
                                    "STOPPING PROBES…"
                                } else {
                                    "MEASURING LATENCY…"
                                })
                                .font(FontId::proportional(11.0))
                                .strong()
                                .color(theme::ACCENT),
                            );
                            let scope = if self.active_run_label.is_empty() {
                                self.filter.label()
                            } else {
                                self.active_run_label.as_str()
                            };
                            let probes = self.coordinator.probes_per_location();
                            ui.label(
                                RichText::new(format!(
                                    "Testing {scope} ({probes} probes per server)"
                                ))
                                .font(FontId::proportional(14.5))
                                .color(theme::INK_PRIMARY),
                            );
                        } else if all_failed_in_view {
                            ui.label(
                                RichText::new("NO REPLIES RECEIVED")
                                    .font(FontId::proportional(11.0))
                                    .strong()
                                    .color(theme::POOR),
                            );
                            ui.label(
                                RichText::new(
                                    "Check your internet connection or Windows Firewall ICMP rules, then retry.",
                                )
                                .font(FontId::proportional(13.5))
                                .color(theme::INK_PRIMARY),
                            );
                        } else {
                            ui.label(
                                RichText::new("READY TO TEST")
                                    .font(FontId::proportional(11.0))
                                    .strong()
                                    .color(theme::INK_DIM),
                            );
                            ui.label(
                                RichText::new(
                                    "Test all servers at once, pick a region tab below, or click any row to re-ping.",
                                )
                                .font(FontId::proportional(13.5))
                                .color(theme::INK_PRIMARY),
                            );
                        }
                    });

                    // Right: Primary CTA (Ping / Test Again / Stop) + smooth probe progress
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if is_running {
                            let stop_label = if is_stopping { "Stopping…" } else { "■  Stop" };
                            let stop_btn = egui::Button::new(
                                RichText::new(stop_label)
                                    .font(FontId::proportional(14.0))
                                    .strong()
                                    .color(theme::INK_PRIMARY),
                            )
                            .fill(theme::DANGER_BG)
                            .stroke(Stroke::new(1.0, theme::POOR.gamma_multiply(0.5)))
                            .corner_radius(theme::RADIUS_MD)
                            .min_size(Vec2::new(104.0, 40.0));

                            if ui.add_enabled(!is_stopping, stop_btn).clicked() {
                                self.stop_test();
                            }

                            ui.add_space(theme::SPACE_SM);
                            let frac = if total_probes == 0 {
                                0.0
                            } else {
                                done_probes as f32 / total_probes as f32
                            };
                            ui.add(
                                egui::ProgressBar::new(frac)
                                    .desired_width(126.0)
                                    .desired_height(20.0)
                                    .fill(theme::ACCENT_SOFT)
                                    .text(
                                        RichText::new(format!("{done_probes}/{total_probes} pings"))
                                            .font(FontId::monospace(11.5))
                                            .color(theme::INK_PRIMARY),
                                    ),
                            );
                        } else {
                            let count = count_for_filter(self.filter);
                            let has_results = self.has_results_in_filter();
                            let cta_text = match (self.filter, has_results) {
                                (RegionFilter::All, true) => "▶  Test Again".to_owned(),
                                (RegionFilter::All, false) => format!("▶  Ping All ({count})"),
                                (RegionFilter::Only(r), true) => {
                                    format!("▶  Test {}", r.label())
                                }
                                (RegionFilter::Only(r), false) => {
                                    format!("▶  Ping {} ({count})", r.label())
                                }
                            };
                            let cta = egui::Button::new(
                                RichText::new(cta_text)
                                    .font(FontId::proportional(14.0))
                                    .strong()
                                    .color(theme::ACCENT_INK),
                            )
                            .fill(theme::ACCENT)
                            .stroke(Stroke::NONE)
                            .corner_radius(theme::RADIUS_MD)
                            .min_size(Vec2::new(152.0, 40.0));

                            if ui.add(cta).clicked() {
                                self.start_filtered_test();
                            }
                        }
                    });
                });
            });
    }

    fn render_filter_and_sort_bar(&mut self, ui: &mut egui::Ui) {
        let avail_w = ui.available_width();
        let wide_tabs = avail_w >= 860.0;
        let wide_sort = avail_w >= 720.0;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;

            for filter in FILTER_TABS {
                let active = self.filter == filter;
                let count = count_for_filter(filter);
                let label = if wide_tabs {
                    filter.tab_label_wide()
                } else {
                    filter.tab_label()
                };
                let text = format!("{label} {count}");

                let (fill, stroke, text_color) = if active {
                    (
                        theme::ACCENT_SOFT,
                        Stroke::new(1.0, theme::ACCENT),
                        theme::ACCENT,
                    )
                } else {
                    (
                        theme::BG_SURFACE,
                        Stroke::new(1.0, theme::BORDER_SUBTLE),
                        theme::INK_SECONDARY,
                    )
                };

                let pill = egui::Button::new(
                    RichText::new(text)
                        .font(FontId::proportional(12.0))
                        .strong()
                        .color(text_color),
                )
                .fill(fill)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(8))
                .min_size(Vec2::new(0.0, 30.0));

                if ui
                    .add(pill)
                    .on_hover_text(format!("Show {}", filter.label()))
                    .clicked()
                {
                    self.filter = filter;
                }
            }

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;

                let sort_label = if wide_sort {
                    format!("⇅  Sort: {}", self.sort_mode.label())
                } else {
                    format!("⇅  {}", self.sort_mode.label())
                };
                let sort_btn = egui::Button::new(
                    RichText::new(sort_label)
                        .font(FontId::proportional(12.0))
                        .color(theme::INK_PRIMARY),
                )
                .fill(theme::BG_SURFACE)
                .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                .corner_radius(CornerRadius::same(8))
                .min_size(Vec2::new(if wide_sort { 122.0 } else { 92.0 }, 30.0));

                if ui
                    .add(sort_btn)
                    .on_hover_text("Toggle between Best Ping and Region order (S)")
                    .clicked()
                {
                    self.sort_mode = self.sort_mode.toggle();
                }

                // Segmented speed preset toggle (Quick 5 pings vs Full 10 pings)
                egui::Frame::new()
                    .fill(theme::BG_SURFACE)
                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::same(2))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 2.0;
                            for preset in [TestPreset::Quick, TestPreset::Full] {
                                let selected = self.preset == preset;
                                let btn = egui::Button::new(
                                    RichText::new(preset.short_label())
                                        .font(FontId::proportional(11.5))
                                        .strong()
                                        .color(if selected {
                                            theme::ACCENT
                                        } else {
                                            theme::INK_SECONDARY
                                        }),
                                )
                                .fill(if selected {
                                    theme::ACCENT_SOFT
                                } else {
                                    egui::Color32::TRANSPARENT
                                })
                                .stroke(Stroke::NONE)
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(50.0, 24.0));

                                if ui
                                    .add(btn)
                                    .on_hover_text(
                                        "Quick (5 pings, ~3s) vs Full (10 pings, ~5s) — shortcut Q",
                                    )
                                    .clicked()
                                {
                                    self.preset = preset;
                                }
                            }
                        });
                    });
            });
        });
    }

    fn render_table_header(ui: &mut egui::Ui, show_sparkline: bool) {
        ui.horizontal(|ui| {
            ui.add_space(12.0);
            ui.label(
                RichText::new("SERVER")
                    .font(FontId::proportional(11.0))
                    .strong()
                    .color(theme::INK_DIM),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Match ScrollArea scrollbar gutter + row inner horizontal margin
                ui.add_space(20.0);
                fixed_header_cell(ui, COL_ACTION_W, "ACTION", None);
                fixed_header_cell(
                    ui,
                    COL_LOSS_W,
                    "LOSS",
                    Some("Percentage of probes that timed out"),
                );
                fixed_header_cell(
                    ui,
                    COL_RANGE_W,
                    "MIN–MAX · JITTER",
                    Some("Lowest–highest reply in ms, and ±jitter (lower is steadier)"),
                );
                fixed_header_cell(ui, COL_AVG_W, "AVG PING", None);
                if show_sparkline {
                    fixed_header_cell(ui, COL_SPARK_W, "LIVE GRAPH", None);
                }
            });
        });
    }

    /// Renders one server row without cloning `ServerResult`. Returns `true` if the user triggered a single-server ping.
    fn render_server_row(
        ui: &mut egui::Ui,
        index: usize,
        result: &ServerResult,
        fallback_probes: u8,
        is_best: bool,
        show_sparkline: bool,
        time_secs: f64,
    ) -> bool {
        let Some(location) = LOCATIONS.get(index).copied() else {
            return false;
        };
        let metrics = result.metrics();
        let row_active = result.state.is_active();
        let target_probes = result.effective_target_probes(fallback_probes);
        let accent_color = metrics.quality.map_or(theme::ACCENT, theme::quality_color);
        let mut ping_clicked = false;
        let mut spark_rect_opt: Option<egui::Rect> = None;

        let row_id = ui.make_persistent_id(("server_row", index));
        let prev_hovered = ui.ctx().data(|d| d.get_temp::<bool>(row_id).unwrap_or(false));

        let bg_fill = if is_best {
            theme::BG_ROW_BEST
        } else if prev_hovered {
            theme::BG_ROW_HOVER
        } else {
            theme::BG_ROW
        };
        let border_stroke = if is_best {
            Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.55))
        } else if row_active {
            Stroke::new(1.0, theme::ACCENT.gamma_multiply(0.35))
        } else if prev_hovered {
            Stroke::new(1.0, theme::BORDER_STRONG)
        } else {
            Stroke::new(1.0, theme::BORDER_SUBTLE)
        };

        let frame_resp = egui::Frame::new()
            .fill(bg_fill)
            .stroke(border_stroke)
            .corner_radius(theme::RADIUS_MD)
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.set_min_height(36.0);
                let total_w = ui.available_width();
                let right_w = COL_ACTION_W
                    + COL_LOSS_W
                    + COL_RANGE_W
                    + COL_AVG_W
                    + if show_sparkline { COL_SPARK_W + 8.0 } else { 0.0 }
                    + 32.0;
                let left_max_w = (total_w - right_w).max(160.0);

                ui.horizontal(|ui| {
                    // 4-bar signal meter
                    let (bars_rect, _) =
                        ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::hover());
                    assets::paint_signal_bars(
                        ui.painter(),
                        bars_rect,
                        metrics.quality,
                        row_active,
                        time_secs,
                    );
                    ui.add_space(theme::SPACE_SM);

                    // Server identity (bounded width so long hostnames truncate cleanly)
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_max_w - 30.0, 36.0),
                        Layout::top_down(Align::LEFT),
                        |ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(location.name)
                                            .font(FontId::proportional(14.0))
                                            .strong()
                                            .color(theme::INK_PRIMARY),
                                    )
                                    .truncate(),
                                );
                                egui::Frame::new()
                                    .fill(theme::BG_PILL)
                                    .corner_radius(4.0)
                                    .inner_margin(Margin::symmetric(5, 1))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(location.code)
                                                .font(FontId::monospace(10.0))
                                                .color(theme::INK_SECONDARY),
                                        );
                                    });
                                if is_best {
                                    ui.label(
                                        RichText::new("★ BEST")
                                            .font(FontId::proportional(10.5))
                                            .strong()
                                            .color(theme::ACCENT),
                                    );
                                }
                            });
                            let subtitle = match &result.resolved_ip {
                                Some(ip) => format!("{}  ·  {ip}", location.host),
                                None => location.host.to_owned(),
                            };
                            ui.add(
                                egui::Label::new(
                                    RichText::new(subtitle)
                                        .font(FontId::proportional(11.5))
                                        .color(theme::INK_DIM),
                                )
                                .truncate(),
                            );
                        },
                    );

                    // Right-aligned tabular telemetry columns
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Action column
                        ui.allocate_ui_with_layout(
                            Vec2::new(COL_ACTION_W, 32.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if row_active {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 6.0;
                                        let (ring_rect, _) = ui.allocate_exact_size(
                                            Vec2::new(20.0, 20.0),
                                            Sense::hover(),
                                        );
                                        let progress = f32::from(result.sent_count())
                                            / f32::from(target_probes);
                                        assets::paint_progress_ring(
                                            ui.painter(),
                                            ring_rect.center(),
                                            8.0,
                                            progress,
                                            theme::ACCENT,
                                        );
                                        ui.label(
                                            RichText::new(format!(
                                                "{}/{}",
                                                result.sent_count(),
                                                target_probes
                                            ))
                                            .font(FontId::monospace(11.5))
                                            .color(theme::ACCENT),
                                        );
                                    });
                                } else {
                                    let ping_btn = egui::Button::new(
                                        RichText::new("Ping")
                                            .font(FontId::proportional(12.0))
                                            .color(theme::INK_PRIMARY),
                                    )
                                    .fill(theme::BG_PILL)
                                    .stroke(Stroke::new(1.0, theme::BORDER_STRONG))
                                    .corner_radius(theme::RADIUS_SM)
                                    .min_size(Vec2::new(62.0, 28.0));

                                    if ui
                                        .add(ping_btn)
                                        .on_hover_text(format!("Ping only {}", location.name))
                                        .clicked()
                                    {
                                        ping_clicked = true;
                                    }
                                }
                            },
                        );

                        // Packet loss column
                        ui.allocate_ui_with_layout(
                            Vec2::new(COL_LOSS_W, 32.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if metrics.sent > 0 {
                                    let loss_color = if metrics.lost == 0 {
                                        theme::INK_SECONDARY
                                    } else if metrics.loss_pct < 20.0 {
                                        theme::FAIR
                                    } else {
                                        theme::POOR
                                    };
                                    ui.label(
                                        RichText::new(format!("{:.0}%", metrics.loss_pct))
                                            .font(FontId::monospace(12.5))
                                            .color(loss_color),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("—")
                                            .font(FontId::monospace(12.5))
                                            .color(theme::INK_DIM),
                                    );
                                }
                            },
                        );

                        // Min-Max & Jitter column
                        ui.allocate_ui_with_layout(
                            Vec2::new(COL_RANGE_W, 32.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if let (Some(min_ms), Some(max_ms)) =
                                    (metrics.min_ms, metrics.max_ms)
                                {
                                    let jitter = metrics.jitter_ms.map_or_else(
                                        || "—".to_owned(),
                                        |j| format!("±{j:.0}"),
                                    );
                                    ui.label(
                                        RichText::new(format!("{min_ms}–{max_ms} · {jitter}"))
                                            .font(FontId::monospace(12.0))
                                            .color(theme::INK_SECONDARY),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new("—")
                                            .font(FontId::monospace(12.0))
                                            .color(theme::INK_DIM),
                                    );
                                }
                            },
                        );

                        // Avg Ping column
                        ui.allocate_ui_with_layout(
                            Vec2::new(COL_AVG_W, 32.0),
                            Layout::right_to_left(Align::Center),
                            |ui| match &result.state {
                                ServerState::Failed(err) => {
                                    ui.label(
                                        RichText::new("Error")
                                            .font(FontId::proportional(12.5))
                                            .strong()
                                            .color(theme::POOR),
                                    )
                                    .on_hover_text(err);
                                }
                                ServerState::Resolving => {
                                    ui.label(
                                        RichText::new("Connecting…")
                                            .font(FontId::proportional(12.0))
                                            .color(theme::FAIR),
                                    );
                                }
                                _ => {
                                    if let Some(avg) = metrics.avg_ms {
                                        ui.label(
                                            RichText::new(format!("{avg:.0} ms"))
                                                .font(FontId::monospace(15.0))
                                                .strong()
                                                .color(accent_color),
                                        );
                                    } else if metrics.sent > 0 {
                                        ui.label(
                                            RichText::new("Timeout")
                                                .font(FontId::proportional(12.0))
                                                .color(theme::POOR),
                                        );
                                    } else {
                                        ui.label(
                                            RichText::new("—")
                                                .font(FontId::monospace(15.0))
                                                .color(theme::INK_DIM),
                                        );
                                    }
                                }
                            },
                        );

                        // Sparkline column
                        if show_sparkline {
                            let sense = if row_active {
                                Sense::hover()
                            } else {
                                Sense::click()
                            };
                            let (spark_rect, spark_resp) =
                                ui.allocate_exact_size(Vec2::new(COL_SPARK_W, 28.0), sense);
                            spark_rect_opt = Some(spark_rect);
                            assets::paint_sparkline(
                                ui.painter(),
                                spark_rect,
                                &result.samples,
                                target_probes,
                                accent_color,
                            );
                            if !row_active && spark_resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if !row_active && spark_resp.clicked() {
                                ping_clicked = true;
                            }
                            if !result.samples.is_empty() {
                                spark_resp.on_hover_ui(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{} — {} of {} probes",
                                            location.name,
                                            result.sent_count(),
                                            target_probes
                                        ))
                                        .strong()
                                        .color(theme::INK_PRIMARY),
                                    );
                                    if let Some(avg) = metrics.avg_ms {
                                        ui.label(format!(
                                            "Avg: {avg:.1} ms  |  Min: {} ms  |  Max: {} ms",
                                            metrics.min_ms.unwrap_or(0),
                                            metrics.max_ms.unwrap_or(0)
                                        ));
                                    }
                                    ui.label(format!("Packet loss: {:.0}%", metrics.loss_pct));
                                    if !row_active {
                                        ui.label(
                                            RichText::new("Click to re-ping")
                                                .small()
                                                .color(theme::ACCENT),
                                        );
                                    }
                                });
                            }
                        }
                    });
                });
            });

        // Allow clicking the idle row card (left of the sparkline/telemetry or action button) to re-ping
        // without overlapping the sparkline tooltip or the Ping button.
        let rect = frame_resp.response.rect;
        let right_edge = spark_rect_opt.map_or_else(
            || (rect.right() - COL_ACTION_W - 14.0).max(rect.left()),
            |sr| (sr.left() - 6.0).max(rect.left()),
        );
        let card_click_rect =
            egui::Rect::from_min_max(rect.min, egui::pos2(right_edge, rect.bottom()));
        if !row_active {
            let card_resp = ui.interact(card_click_rect, row_id.with("card_click"), Sense::click());
            if card_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if card_resp.clicked() {
                ping_clicked = true;
            }
            card_resp.on_hover_text(format!(
                "Click to re-ping {} (Fortnite region: {})",
                location.name, location.fortnite_region
            ));
        }

        let hovered_now = ui.rect_contains_pointer(rect);
        ui.ctx().data_mut(|d| d.insert_temp(row_id, hovered_now));

        // Subtle left accent bar for the #1 best server
        if is_best {
            let bar = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 1.0, rect.top() + 6.0),
                egui::pos2(rect.left() + 4.0, rect.bottom() - 6.0),
            );
            ui.painter().rect_filled(bar, 2.0, theme::ACCENT);
        }

        ui.add_space(6.0);
        ping_clicked
    }

    fn render_footer(ui: &mut egui::Ui) {
        let show_disclaimer = ui.available_width() >= 760.0;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Space: Ping / Stop  ·  1–7: Regions  ·  Q: 5/10 pings  ·  S: Sort")
                    .font(FontId::proportional(11.5))
                    .color(theme::INK_DIM),
            );
            if show_disclaimer {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new("ICMP latency can differ from in-match game server routes.")
                            .font(FontId::proportional(11.5))
                            .color(theme::INK_DIM),
                    );
                });
            }
        });
    }
}

fn fixed_header_cell(ui: &mut egui::Ui, width: f32, label: &str, tooltip: Option<&str>) {
    ui.allocate_ui_with_layout(
        Vec2::new(width, 18.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            let resp = ui.label(
                RichText::new(label)
                    .font(FontId::proportional(10.5))
                    .strong()
                    .color(theme::INK_DIM),
            );
            if let Some(tip) = tooltip {
                resp.on_hover_text(tip);
            }
        },
    );
}

impl eframe::App for FortnitePingApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.poll_worker_events();
        self.handle_shortcuts(ui.ctx());

        let time_secs = ui.input(|i| i.time);
        if self.coordinator.is_running() {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        } else if let Some(until) = self.copied_until {
            let remaining = until.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                self.copied_until = None;
            } else {
                ui.ctx().request_repaint_after(remaining);
            }
        }

        let best_idx = find_best_server(&self.results, self.filter);
        let rows = visible_indices(&self.results, self.filter, self.sort_mode);
        let fallback_probes = self.preset.probes();
        let mut single_ping_target: Option<usize> = None;

        egui::Frame::new()
            .fill(theme::BG_BASE)
            .inner_margin(Margin::same(20))
            .show(ui, |ui| {
                self.render_header(ui, time_secs);
                ui.add_space(theme::SPACE_LG);

                self.render_hero_banner(ui, best_idx);
                ui.add_space(theme::SPACE_MD);

                self.render_filter_and_sort_bar(ui);
                ui.add_space(theme::SPACE_MD);

                let show_sparkline = ui.available_width() >= SPARKLINE_MIN_WIDTH;
                Self::render_table_header(ui, show_sparkline);
                ui.add_space(theme::SPACE_XS);

                let footer_reserve = 26.0;
                let scroll_height = (ui.available_height() - footer_reserve).max(160.0);
                egui::ScrollArea::vertical()
                    .max_height(scroll_height)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for idx in rows {
                            if let Some(res) = self.results.get(idx)
                                && Self::render_server_row(
                                    ui,
                                    idx,
                                    res,
                                    fallback_probes,
                                    best_idx == Some(idx),
                                    show_sparkline,
                                    time_secs,
                                )
                            {
                                single_ping_target = Some(idx);
                            }
                        }
                    });

                ui.add_space(theme::SPACE_SM);
                Self::render_footer(ui);
            });

        if let Some(idx) = single_ping_target {
            self.start_single_test(idx);
        }
    }
}
