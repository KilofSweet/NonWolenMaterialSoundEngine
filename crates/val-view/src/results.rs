//! Run history and in-app comparison graphs for sound tests.
//!
//! Every successful Apply (auto-record) or batch step stores the GPU listener capture
//! of that configuration as a `RunRecord`. Runs are overlaid in one graph, so both
//! hand-edited iterations and preset batches can be compared.

use std::collections::{BTreeSet, VecDeque};

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use val_core::config::AppConfig;

use crate::renderer::EmitterListenerResult;

/// Oldest runs are dropped beyond this many.
pub const MAX_RUNS: usize = 48;

#[derive(Clone, Debug)]
pub struct RunPoint {
    pub emitter: String,
    pub frequency_hz: f32,
    pub emitted: f32,
    pub received: f32,
}

impl RunPoint {
    pub fn from_listener(result: &EmitterListenerResult) -> Self {
        Self {
            emitter: result.name.clone(),
            frequency_hz: result.frequency_hz,
            emitted: result.emitted_power,
            received: result.received_power,
        }
    }

    pub fn transmission_percent(&self) -> f32 {
        if self.emitted > 0.0 { self.received / self.emitted * 100.0 } else { 0.0 }
    }

    /// Insertion loss in dB; `None` when nothing reached the listener (infinite loss).
    pub fn insertion_loss_db(&self) -> Option<f32> {
        if self.emitted > 0.0 && self.received > 0.0 {
            Some(-10.0 * (self.received / self.emitted).log10())
        } else {
            None
        }
    }
}

#[derive(Clone, Debug)]
pub struct RunRecord {
    pub id: u64,
    pub label: String,
    pub preset: Option<String>,
    /// One-line summary of the material stack and solver settings.
    pub detail: String,
    pub points: Vec<RunPoint>,
    pub visible: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    TransmissionPercent,
    InsertionLossDb,
    ReceivedPower,
}

impl Metric {
    pub const ALL: [Metric; 3] = [Metric::TransmissionPercent, Metric::InsertionLossDb, Metric::ReceivedPower];

    pub fn label(self) -> &'static str {
        match self {
            Metric::TransmissionPercent => "Transmission (%)",
            Metric::InsertionLossDb => "Insertion loss (dB)",
            Metric::ReceivedPower => "Received power (rel.)",
        }
    }

    pub fn value(self, point: &RunPoint) -> Option<f32> {
        let value = match self {
            Metric::TransmissionPercent => Some(point.transmission_percent()),
            Metric::InsertionLossDb => point.insertion_loss_db(),
            Metric::ReceivedPower => Some(point.received),
        };
        value.filter(|v| v.is_finite())
    }
}

/// (frequency_hz, value, index into `run.points`) sorted by frequency; non-finite values are skipped.
pub fn series(run: &RunRecord, metric: Metric) -> Vec<(f32, f32, usize)> {
    let mut out: Vec<(f32, f32, usize)> = run
        .points
        .iter()
        .enumerate()
        .filter_map(|(index, point)| metric.value(point).map(|v| (point.frequency_hz, v, index)))
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

/// Short material/solver summary used to tell runs apart.
pub fn describe(config: &AppConfig) -> String {
    let materials = config
        .materials
        .iter()
        .map(|m| {
            format!(
                "{} {:.0}mm abs{:.0} scat{:.0}",
                m.name,
                m.bounds_max_mm[0] - m.bounds_min_mm[0],
                m.sigma_a_m_inv,
                m.sigma_s_m_inv
            )
        })
        .collect::<Vec<_>>()
        .join(" | ");
    format!(
        "{materials} · {} emitter(s) · {} packets · {:.1}mm voxel",
        config.emitters.len(),
        config.simulation.ray_count,
        config.world.voxel_size_mm
    )
}

#[derive(Default)]
pub struct RunLog {
    pub runs: Vec<RunRecord>,
    next_id: u64,
}

impl RunLog {
    pub fn peek_next_id(&self) -> u64 {
        self.next_id + 1
    }

    pub fn record(&mut self, label: Option<String>, preset: Option<String>, detail: String, points: Vec<RunPoint>) -> u64 {
        self.next_id += 1;
        let id = self.next_id;
        let label = label.unwrap_or_else(|| format!("#{id} {}", preset.as_deref().unwrap_or("draft")));
        self.runs.push(RunRecord { id, label, preset, detail, points, visible: true });
        while self.runs.len() > MAX_RUNS {
            self.runs.remove(0);
        }
        id
    }
}

pub struct ResultsState {
    pub open: bool,
    pub metric: Metric,
    pub log_x: bool,
    /// Record the listener capture of every successful Apply.
    pub auto_record: bool,
    pub log: RunLog,
    /// `format!("{:?}")` of the config as loaded from the active preset; differs once edited.
    pub preset_baseline: Option<String>,
    pub record_current_requested: bool,
    pub batch_selection: BTreeSet<String>,
    pub batch_queue: VecDeque<String>,
    pub batch_total: usize,
    pub batch_active: bool,
    pub batch_errors: Vec<String>,
    pub run_batch_requested: bool,
    pub cancel_requested: bool,
}

impl Default for ResultsState {
    fn default() -> Self {
        Self {
            open: false,
            metric: Metric::TransmissionPercent,
            log_x: true,
            auto_record: true,
            log: RunLog::default(),
            preset_baseline: None,
            record_current_requested: false,
            batch_selection: BTreeSet::new(),
            batch_queue: VecDeque::new(),
            batch_total: 0,
            batch_active: false,
            batch_errors: Vec::new(),
            run_batch_requested: false,
            cancel_requested: false,
        }
    }
}

impl ResultsState {
    /// Store a run. `edited` marks hand-modified presets with a trailing `*`.
    pub fn record(&mut self, preset: Option<String>, edited: bool, config: &AppConfig, results: &[EmitterListenerResult]) {
        let points: Vec<RunPoint> = results.iter().map(RunPoint::from_listener).collect();
        let id_hint = self.log.peek_next_id();
        let name = preset.clone().unwrap_or_else(|| "draft".into());
        let label = format!("#{id_hint} {name}{}", if edited { "*" } else { "" });
        self.log.record(Some(label), preset, describe(config), points);
    }
}

const PALETTE: [Color32; 8] = [
    Color32::from_rgb(255, 170, 60),
    Color32::from_rgb(80, 200, 240),
    Color32::from_rgb(130, 220, 110),
    Color32::from_rgb(240, 100, 150),
    Color32::from_rgb(190, 140, 255),
    Color32::from_rgb(240, 230, 90),
    Color32::from_rgb(90, 160, 255),
    Color32::from_rgb(255, 130, 100),
];

fn color_for(id: u64) -> Color32 {
    PALETTE[(id as usize) % PALETTE.len()]
}

fn freq_label(f: f32) -> String {
    if f >= 1000.0 {
        let k = f / 1000.0;
        if (k - k.round()).abs() < 0.05 { format!("{}k", k.round() as i32) } else { format!("{k:.1}k") }
    } else {
        format!("{f:.0}")
    }
}

pub fn draw_window(ctx: &egui::Context, state: &mut ResultsState, presets: &[String]) {
    let mut open = state.open;
    egui::Window::new("Results · sound test comparison")
        .open(&mut open)
        .default_size([560.0, 640.0])
        .resizable(true)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_source("results_metric")
                        .selected_text(state.metric.label())
                        .show_ui(ui, |ui| {
                            for metric in Metric::ALL {
                                ui.selectable_value(&mut state.metric, metric, metric.label());
                            }
                        });
                    ui.checkbox(&mut state.log_x, "Log frequency");
                    ui.checkbox(&mut state.auto_record, "Record every Apply");
                });
                ui.horizontal(|ui| {
                    if ui.button("Record current").clicked() {
                        state.record_current_requested = true;
                    }
                    if ui.button("Clear all").clicked() {
                        state.log.runs.clear();
                    }
                    ui.small(format!("{} run(s), max {}", state.log.runs.len(), MAX_RUNS));
                });
                plot(ui, state);
                ui.add_space(6.0);

                let mut remove: Option<usize> = None;
                for (index, run) in state.log.runs.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut run.visible, "");
                        let (swatch, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
                        ui.painter().rect_filled(swatch, 2.0, color_for(run.id));
                        ui.add(egui::TextEdit::singleline(&mut run.label).desired_width(150.0));
                        let mean = if run.points.is_empty() {
                            0.0
                        } else {
                            run.points.iter().map(|p| p.transmission_percent()).sum::<f32>() / run.points.len() as f32
                        };
                        ui.small(format!("{} pt · mean {:.3}%", run.points.len(), mean));
                        if ui.small_button("x").clicked() {
                            remove = Some(index);
                        }
                    });
                    ui.small(run.detail.as_str());
                }
                if let Some(index) = remove {
                    state.log.runs.remove(index);
                }

                ui.add_space(8.0);
                egui::CollapsingHeader::new("Batch run across presets")
                    .default_open(true)
                    .show(ui, |ui| {
                        if presets.is_empty() {
                            ui.small("No presets found in configs/.");
                        }
                        ui.horizontal(|ui| {
                            if ui.small_button("All").clicked() {
                                state.batch_selection = presets.iter().cloned().collect();
                            }
                            if ui.small_button("None").clicked() {
                                state.batch_selection.clear();
                            }
                        });
                        for name in presets {
                            let mut on = state.batch_selection.contains(name);
                            if ui.checkbox(&mut on, name).changed() {
                                if on {
                                    state.batch_selection.insert(name.clone());
                                } else {
                                    state.batch_selection.remove(name);
                                }
                            }
                        }
                        let selected = presets.iter().filter(|n| state.batch_selection.contains(*n)).count();
                        ui.horizontal(|ui| {
                            let can_run = selected > 0 && !state.batch_active;
                            if ui.add_enabled(can_run, egui::Button::new(format!("Run batch ({selected})"))).clicked() {
                                state.run_batch_requested = true;
                            }
                            if state.batch_active {
                                let done = state.batch_total.saturating_sub(state.batch_queue.len());
                                ui.label(format!("Running {done}/{}", state.batch_total));
                                if ui.button("Cancel").clicked() {
                                    state.cancel_requested = true;
                                }
                            }
                        });
                        for error in &state.batch_errors {
                            ui.colored_label(Color32::from_rgb(235, 120, 95), error.as_str());
                        }
                        ui.small("Each preset is loaded, rebuilt and recorded in turn. The last preset stays loaded; unsaved draft edits are replaced.");
                    });
            });
        });
    state.open = open;
}

fn plot(ui: &mut egui::Ui, state: &ResultsState) {
    let size = Vec2::new(ui.available_width().max(260.0), 280.0);
    let (response, painter) = ui.allocate_painter(size, Sense::hover());
    let rect = response.rect;
    painter.rect_filled(rect, 4.0, Color32::from_black_alpha(150));

    let metric = state.metric;
    let data: Vec<(&RunRecord, Vec<(f32, f32, usize)>)> = state
        .log
        .runs
        .iter()
        .filter(|run| run.visible)
        .map(|run| (run, series(run, metric)))
        .filter(|(_, s)| !s.is_empty())
        .collect();
    if data.is_empty() {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "No data yet: Apply a configuration or run a batch",
            FontId::proportional(13.0),
            Color32::GRAY,
        );
        return;
    }

    let plot_rect = Rect::from_min_max(rect.min + Vec2::new(54.0, 18.0), rect.max - Vec2::new(14.0, 28.0));
    let mut fmin = f32::MAX;
    let mut fmax = f32::MIN;
    let mut ymin = 0.0f32;
    let mut ymax = f32::MIN;
    for (_, s) in &data {
        for &(f, v, _) in s {
            fmin = fmin.min(f.max(1.0));
            fmax = fmax.max(f.max(1.0));
            ymin = ymin.min(v);
            ymax = ymax.max(v);
        }
    }
    if fmax / fmin < 1.001 {
        fmin *= 0.8;
        fmax *= 1.25;
    }
    if ymax <= ymin {
        ymax = ymin + 1.0;
    }
    ymax = ymin + (ymax - ymin) * 1.1;

    let log_x = state.log_x;
    let (x0, x1) = if log_x { (fmin.ln(), fmax.ln()) } else { (fmin, fmax) };
    let pad = (x1 - x0) * 0.04;
    let (x0, x1) = (x0 - pad, x1 + pad);
    let to_px = |f: f32, v: f32| -> Pos2 {
        let fx = if log_x { f.max(1.0).ln() } else { f };
        Pos2::new(
            plot_rect.left() + (fx - x0) / (x1 - x0) * plot_rect.width(),
            plot_rect.bottom() - (v - ymin) / (ymax - ymin) * plot_rect.height(),
        )
    };

    let grid = Stroke::new(1.0, Color32::from_white_alpha(22));
    let text_col = Color32::from_gray(170);
    for i in 0..=4 {
        let v = ymin + (ymax - ymin) * i as f32 / 4.0;
        let y = to_px(fmin, v).y;
        painter.line_segment([Pos2::new(plot_rect.left(), y), Pos2::new(plot_rect.right(), y)], grid);
        painter.text(Pos2::new(plot_rect.left() - 4.0, y), Align2::RIGHT_CENTER, format!("{v:.2}"), FontId::monospace(10.0), text_col);
    }
    let candidates = [50.0f32, 100.0, 200.0, 500.0, 1e3, 2e3, 5e3, 1e4, 2e4, 5e4, 1e5, 2e5];
    let mut ticks: Vec<f32> = candidates.iter().copied().filter(|t| *t >= fmin && *t <= fmax).collect();
    if ticks.len() < 2 {
        ticks = vec![fmin, fmax];
    }
    for f in ticks {
        let x = to_px(f, ymin).x;
        painter.line_segment([Pos2::new(x, plot_rect.top()), Pos2::new(x, plot_rect.bottom())], grid);
        painter.text(Pos2::new(x, plot_rect.bottom() + 4.0), Align2::CENTER_TOP, freq_label(f), FontId::monospace(10.0), text_col);
    }
    painter.text(rect.left_top() + Vec2::new(6.0, 3.0), Align2::LEFT_TOP, metric.label(), FontId::proportional(11.0), text_col);
    painter.text(rect.right_bottom() - Vec2::new(6.0, 3.0), Align2::RIGHT_BOTTOM, "Hz", FontId::proportional(11.0), text_col);

    let mut nearest: Option<(f32, String)> = None;
    let hover = response.hover_pos();
    for (run, s) in &data {
        let color = color_for(run.id);
        let pts: Vec<Pos2> = s.iter().map(|&(f, v, _)| to_px(f, v)).collect();
        for pair in pts.windows(2) {
            painter.line_segment([pair[0], pair[1]], Stroke::new(1.8, color));
        }
        for (pos, &(f, v, idx)) in pts.iter().zip(s.iter()) {
            painter.circle_filled(*pos, if pts.len() == 1 { 5.0 } else { 3.5 }, color);
            if let Some(h) = hover {
                let d = h.distance(*pos);
                if d < 14.0 && nearest.as_ref().map_or(true, |(best, _)| d < *best) {
                    nearest = Some((d, format!("{} · {} · {:.0} Hz · {:.4}", run.label, run.points[idx].emitter, f, v)));
                }
            }
        }
    }
    if let (Some((_, text)), Some(h)) = (nearest, hover) {
        let galley_pos = Pos2::new((h.x + 10.0).min(rect.right() - 230.0).max(rect.left()), (h.y - 22.0).max(rect.top()));
        let bg = Rect::from_min_size(galley_pos, Vec2::new(text.len() as f32 * 6.2 + 8.0, 18.0));
        painter.rect_filled(bg, 3.0, Color32::from_black_alpha(220));
        painter.text(bg.left_center() + Vec2::new(4.0, 0.0), Align2::LEFT_CENTER, text, FontId::proportional(11.0), Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(f: f32, emitted: f32, received: f32) -> RunPoint {
        RunPoint { emitter: format!("e{f}"), frequency_hz: f, emitted, received }
    }

    #[test]
    fn series_is_sorted_by_frequency_and_skips_infinite_loss() {
        let run = RunRecord {
            id: 1, label: "x".into(), preset: None, detail: String::new(), visible: true,
            points: vec![point(8000.0, 1.0, 0.1), point(1000.0, 1.0, 0.5), point(4000.0, 1.0, 0.0)],
        };
        let s = series(&run, Metric::TransmissionPercent);
        assert_eq!(s.iter().map(|p| p.0).collect::<Vec<_>>(), vec![1000.0, 4000.0, 8000.0]);
        assert!((s[0].1 - 50.0).abs() < 1e-4);
        let loss = series(&run, Metric::InsertionLossDb);
        assert_eq!(loss.len(), 2);
        assert!((loss[0].1 - 3.0103).abs() < 1e-3);
    }

    #[test]
    fn log_caps_history_and_labels_runs() {
        let mut log = RunLog::default();
        for _ in 0..(MAX_RUNS + 5) {
            log.record(None, Some("p".into()), String::new(), vec![]);
        }
        assert_eq!(log.runs.len(), MAX_RUNS);
        assert_eq!(log.runs.last().unwrap().id as usize, MAX_RUNS + 5);
        assert!(log.runs.last().unwrap().label.contains(" p"));
    }

    #[test]
    fn describe_reports_thickness_and_emitters() {
        let text = describe(&AppConfig::default());
        assert!(text.contains("warm-felt 48mm"));
        assert!(text.contains("1 emitter(s)"));
    }
}
