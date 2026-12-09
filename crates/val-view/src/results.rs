//! Run history and in-app comparison graphs for sound tests.
//!
//! Every successful Apply (auto-record) or batch step stores the GPU listener capture
//! of that configuration as a `RunRecord`. Runs are overlaid in one graph, so both
//! hand-edited iterations and preset batches can be compared.

use std::collections::{BTreeSet, VecDeque};

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2};
use val_core::config::AppConfig;

use crate::i18n::tr;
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
    /// Export only runs whose checkbox is on (otherwise every stored run).
    pub export_visible_only: bool,
    pub export_status: String,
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
            export_visible_only: true,
            export_status: String::new(),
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
    egui::Window::new(tr("Results · sound test comparison"))
        .id(egui::Id::new("results_window"))
        .open(&mut open)
        .default_size([560.0, 640.0])
        .resizable(true)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    egui::ComboBox::from_id_source("results_metric")
                        .selected_text(tr(state.metric.label()))
                        .show_ui(ui, |ui| {
                            for metric in Metric::ALL {
                                ui.selectable_value(&mut state.metric, metric, tr(metric.label()));
                            }
                        });
                    ui.checkbox(&mut state.log_x, tr("Log frequency"));
                    ui.checkbox(&mut state.auto_record, tr("Record every Apply"));
                });
                ui.horizontal(|ui| {
                    if ui.button(tr("Record current")).clicked() {
                        state.record_current_requested = true;
                    }
                    if ui.button(tr("Clear all")).clicked() {
                        state.log.runs.clear();
                    }
                    ui.small(format!("{} {} {}", state.log.runs.len(), tr("run(s), max"), MAX_RUNS));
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
                        ui.small(format!("{} {} · {} {:.3}%", run.points.len(), tr("pt"), tr("mean"), mean));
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
                egui::CollapsingHeader::new(tr("Export"))
                    .default_open(true)
                    .show(ui, |ui| {
                        ui.checkbox(&mut state.export_visible_only, tr("Visible runs only"));
                        let mut requested: Vec<ExportKind> = Vec::new();
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(tr("CSV (long)")).on_hover_text(tr("One row per run and emitter, all metrics")).clicked() {
                                requested.push(ExportKind::CsvLong);
                            }
                            if ui.button(tr("CSV (wide)")).on_hover_text(tr("Frequency rows x run columns, current metric")).clicked() {
                                requested.push(ExportKind::CsvWide);
                            }
                            if ui.button("JSON").clicked() {
                                requested.push(ExportKind::Json);
                            }
                            if ui.button(tr("SVG graph")).clicked() {
                                requested.push(ExportKind::Svg);
                            }
                            if ui.button(tr("All")).clicked() {
                                requested.extend([ExportKind::CsvLong, ExportKind::CsvWide, ExportKind::Json, ExportKind::Svg]);
                            }
                        });
                        if !requested.is_empty() {
                            let mut written = Vec::new();
                            let mut failure = None;
                            for kind in requested {
                                match export(state, kind) {
                                    Ok(path) => written.push(path.display().to_string()),
                                    Err(error) => {
                                        failure = Some(error);
                                        break;
                                    }
                                }
                            }
                            state.export_status = match failure {
                                Some(error) => format!("{} {error}", tr("Export failed:")),
                                None => format!("{} {}", tr("Wrote"), written.join(", ")),
                            };
                        }
                        if !state.export_status.is_empty() {
                            ui.small(state.export_status.as_str());
                        }
                    });

                ui.add_space(8.0);
                egui::CollapsingHeader::new(tr("Batch run across presets"))
                    .default_open(true)
                    .show(ui, |ui| {
                        if presets.is_empty() {
                            ui.small(tr("No presets found in configs/."));
                        }
                        ui.horizontal(|ui| {
                            if ui.small_button(tr("All")).clicked() {
                                state.batch_selection = presets.iter().cloned().collect();
                            }
                            if ui.small_button(tr("None")).clicked() {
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
                            if ui.add_enabled(can_run, egui::Button::new(format!("{} ({selected})", tr("Run batch")))).clicked() {
                                state.run_batch_requested = true;
                            }
                            if state.batch_active {
                                let done = state.batch_total.saturating_sub(state.batch_queue.len());
                                ui.label(format!("{} {done}/{}", tr("Running"), state.batch_total));
                                if ui.button(tr("Cancel")).clicked() {
                                    state.cancel_requested = true;
                                }
                            }
                        });
                        for error in &state.batch_errors {
                            ui.colored_label(Color32::from_rgb(235, 120, 95), error.as_str());
                        }
                        ui.small(tr("Each preset is loaded, rebuilt and recorded in turn. The last preset stays loaded; unsaved draft edits are replaced."));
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
            tr("No data yet: Apply a configuration or run a batch"),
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
    painter.text(rect.left_top() + Vec2::new(6.0, 3.0), Align2::LEFT_TOP, tr(metric.label()), FontId::proportional(11.0), text_col);
    painter.text(rect.right_bottom() - Vec2::new(6.0, 3.0), Align2::RIGHT_BOTTOM, tr("Hz"), FontId::proportional(11.0), text_col);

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
                    nearest = Some((d, format!("{} · {} · {:.0} {} · {:.4}", run.label, run.points[idx].emitter, f, tr("Hz"), v)));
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

// ---------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------

pub const EXPORT_DIR: &str = "exports";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportKind {
    CsvLong,
    CsvWide,
    Json,
    Svg,
}

impl ExportKind {
    pub fn extension(self) -> &'static str {
        match self {
            ExportKind::CsvLong => "csv",
            ExportKind::CsvWide => "csv",
            ExportKind::Json => "json",
            ExportKind::Svg => "svg",
        }
    }

    fn suffix(self) -> &'static str {
        match self {
            ExportKind::CsvLong => "long",
            ExportKind::CsvWide => "wide",
            ExportKind::Json => "runs",
            ExportKind::Svg => "graph",
        }
    }
}

fn selected_runs(log: &RunLog, visible_only: bool) -> Vec<&RunRecord> {
    log.runs.iter().filter(|run| !visible_only || run.visible).collect()
}

fn csv_field(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// One row per run and emitter, all metrics included.
pub fn to_csv_long(runs: &[&RunRecord]) -> String {
    let mut out = String::from(
        "run_id,label,preset,detail,emitter,frequency_hz,emitted_power,received_power,lost_power,transmission_percent,insertion_loss_db\n",
    );
    for run in runs {
        for p in &run.points {
            let loss = p.insertion_loss_db().map(|v| format!("{v:.6}")).unwrap_or_default();
            out.push_str(&format!(
                "{},{},{},{},{},{:.3},{:.9},{:.9},{:.9},{:.6},{}\n",
                run.id,
                csv_field(&run.label),
                csv_field(run.preset.as_deref().unwrap_or("")),
                csv_field(&run.detail),
                csv_field(&p.emitter),
                p.frequency_hz,
                p.emitted,
                p.received,
                (p.emitted - p.received).max(0.0),
                p.transmission_percent(),
                loss,
            ));
        }
    }
    out
}

/// One row per frequency, one column per run, for a single metric (ready for spreadsheet charts).
pub fn to_csv_wide(runs: &[&RunRecord], metric: Metric) -> String {
    use std::collections::BTreeMap;
    let mut rows: BTreeMap<i64, Vec<Option<f32>>> = BTreeMap::new();
    for (column, run) in runs.iter().enumerate() {
        for (f, v, _) in series(run, metric) {
            let row = rows.entry((f * 1000.0).round() as i64).or_insert_with(|| vec![None; runs.len()]);
            row[column] = Some(v);
        }
    }
    let mut out = String::from("frequency_hz");
    for run in runs {
        out.push(',');
        out.push_str(&csv_field(&format!("{} [{}]", run.label, metric.label())));
    }
    out.push('\n');
    for (key, values) in rows {
        out.push_str(&format!("{:.3}", key as f64 / 1000.0));
        for v in values {
            out.push(',');
            if let Some(v) = v {
                out.push_str(&format!("{v:.9}"));
            }
        }
        out.push('\n');
    }
    out
}

fn json_string(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn json_number(value: Option<f32>) -> String {
    match value {
        Some(v) if v.is_finite() => format!("{v}"),
        _ => "null".into(),
    }
}

pub fn to_json(runs: &[&RunRecord], exported_unix: u64) -> String {
    let mut out = format!("{{\n  \"exported_unix\": {exported_unix},\n  \"runs\": [\n");
    for (i, run) in runs.iter().enumerate() {
        out.push_str(&format!(
            "    {{\n      \"id\": {},\n      \"label\": {},\n      \"preset\": {},\n      \"detail\": {},\n      \"points\": [\n",
            run.id,
            json_string(&run.label),
            run.preset.as_deref().map(json_string).unwrap_or_else(|| "null".into()),
            json_string(&run.detail),
        ));
        for (j, p) in run.points.iter().enumerate() {
            out.push_str(&format!(
                "        {{\"emitter\": {}, \"frequency_hz\": {}, \"emitted_power\": {}, \"received_power\": {}, \"transmission_percent\": {}, \"insertion_loss_db\": {}}}{}\n",
                json_string(&p.emitter),
                json_number(Some(p.frequency_hz)),
                json_number(Some(p.emitted)),
                json_number(Some(p.received)),
                json_number(Some(p.transmission_percent())),
                json_number(p.insertion_loss_db()),
                if j + 1 < run.points.len() { "," } else { "" },
            ));
        }
        out.push_str(&format!("      ]\n    }}{}\n", if i + 1 < runs.len() { "," } else { "" }));
    }
    out.push_str("  ]\n}\n");
    out
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// Standalone SVG of the comparison graph (white background, legend below) for reports.
pub fn to_svg(runs: &[&RunRecord], metric: Metric, log_x: bool) -> String {
    let data: Vec<(&RunRecord, Vec<(f32, f32, usize)>)> =
        runs.iter().map(|run| (*run, series(run, metric))).filter(|(_, s)| !s.is_empty()).collect();
    let (w, h) = (760.0f32, 400.0f32);
    let legend_h = 20.0 * data.len() as f32 + 12.0;
    let (left, top, right, bottom) = (70.0f32, 34.0f32, 20.0f32, 44.0f32);
    let pw = w - left - right;
    let ph = h - top - bottom;
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{}\" viewBox=\"0 0 {w} {}\" font-family=\"sans-serif\" font-size=\"12\">\n<rect width=\"100%\" height=\"100%\" fill=\"#ffffff\"/>\n",
        h + legend_h,
        h + legend_h
    );
    svg.push_str(&format!("<text x=\"{left}\" y=\"20\" font-size=\"14\" fill=\"#222\">{}</text>\n", xml_escape(metric.label())));
    if data.is_empty() {
        svg.push_str("<text x=\"80\" y=\"120\" fill=\"#666\">No data</text>\n</svg>\n");
        return svg;
    }
    let (mut fmin, mut fmax, mut ymin, mut ymax) = (f32::MAX, f32::MIN, 0.0f32, f32::MIN);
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
    let (x0, x1) = if log_x { (fmin.ln(), fmax.ln()) } else { (fmin, fmax) };
    let pad = (x1 - x0) * 0.04;
    let (x0, x1) = (x0 - pad, x1 + pad);
    let px = |f: f32| -> f32 {
        let fx = if log_x { f.max(1.0).ln() } else { f };
        left + (fx - x0) / (x1 - x0) * pw
    };
    let py = |v: f32| -> f32 { top + ph - (v - ymin) / (ymax - ymin) * ph };

    for i in 0..=4 {
        let v = ymin + (ymax - ymin) * i as f32 / 4.0;
        let y = py(v);
        svg.push_str(&format!(
            "<line x1=\"{left}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"#dddddd\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#444\">{v:.2}</text>\n",
            left + pw,
            left - 6.0,
            y + 4.0
        ));
    }
    let candidates = [50.0f32, 100.0, 200.0, 500.0, 1e3, 2e3, 5e3, 1e4, 2e4, 5e4, 1e5, 2e5];
    let mut ticks: Vec<f32> = candidates.iter().copied().filter(|t| *t >= fmin && *t <= fmax).collect();
    if ticks.len() < 2 {
        ticks = vec![fmin, fmax];
    }
    for f in ticks {
        let x = px(f);
        svg.push_str(&format!(
            "<line x1=\"{x:.1}\" y1=\"{top}\" x2=\"{x:.1}\" y2=\"{:.1}\" stroke=\"#eeeeee\"/>\n<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"#444\">{}</text>\n",
            top + ph,
            top + ph + 16.0,
            freq_label(f)
        ));
    }
    svg.push_str(&format!(
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"end\" fill=\"#444\">Hz</text>\n<rect x=\"{left}\" y=\"{top}\" width=\"{pw}\" height=\"{ph}\" fill=\"none\" stroke=\"#888\"/>\n",
        left + pw,
        top + ph + 34.0
    ));
    for (n, (run, s)) in data.iter().enumerate() {
        let c = color_for(run.id);
        let hex = format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
        let pts: Vec<String> = s.iter().map(|&(f, v, _)| format!("{:.1},{:.1}", px(f), py(v))).collect();
        if pts.len() > 1 {
            svg.push_str(&format!("<polyline points=\"{}\" fill=\"none\" stroke=\"{hex}\" stroke-width=\"2\"/>\n", pts.join(" ")));
        }
        for &(f, v, _) in s {
            svg.push_str(&format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" fill=\"{hex}\"/>\n", px(f), py(v)));
        }
        let ly = h + 8.0 + 20.0 * n as f32;
        svg.push_str(&format!(
            "<rect x=\"{left}\" y=\"{:.1}\" width=\"12\" height=\"12\" fill=\"{hex}\"/>\n<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#222\">{} - {}</text>\n",
            ly,
            left + 20.0,
            ly + 10.5,
            xml_escape(&run.label),
            xml_escape(&run.detail)
        ));
    }
    svg.push_str("</svg>\n");
    svg
}

/// Write one export into `exports/`; returns the file path.
pub fn export(state: &ResultsState, kind: ExportKind) -> Result<std::path::PathBuf, String> {
    let runs = selected_runs(&state.log, state.export_visible_only);
    if runs.is_empty() {
        return Err("no runs to export".into());
    }
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let content = match kind {
        ExportKind::CsvLong => to_csv_long(&runs),
        ExportKind::CsvWide => to_csv_wide(&runs, state.metric),
        ExportKind::Json => to_json(&runs, unix),
        ExportKind::Svg => to_svg(&runs, state.metric, state.log_x),
    };
    std::fs::create_dir_all(EXPORT_DIR).map_err(|e| format!("cannot create {EXPORT_DIR}/: {e}"))?;
    let path = std::path::Path::new(EXPORT_DIR).join(format!("val-results-{unix}-{}.{}", kind.suffix(), kind.extension()));
    std::fs::write(&path, content).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(path)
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

    #[test]
    fn exports_are_well_formed() {
        let run = RunRecord {
            id: 7, label: "a \"b\"".into(), preset: Some("p".into()), detail: "d".into(), visible: true,
            points: vec![point(1000.0, 1.0, 0.5), point(2000.0, 1.0, 0.0)],
        };
        let other = RunRecord { id: 8, label: "o".into(), preset: None, detail: String::new(), visible: true, points: vec![point(2000.0, 1.0, 0.25)] };
        let runs = vec![&run, &other];
        let long = to_csv_long(&runs);
        assert_eq!(long.lines().count(), 1 + 3);
        assert!(long.contains("\"a \"\"b\"\"\""));
        let wide = to_csv_wide(&runs, Metric::TransmissionPercent);
        let rows: Vec<&str> = wide.lines().collect();
        assert_eq!(rows.len(), 3);
        assert!(rows[1].starts_with("1000.000,50.0") && rows[1].ends_with(','));
        let json = to_json(&runs, 1);
        assert!(json.contains("\"insertion_loss_db\": null"));
        assert!(json.contains("\"label\": \"a \\\"b\\\"\""));
        let svg = to_svg(&runs, Metric::TransmissionPercent, true);
        assert!(svg.starts_with("<svg") && svg.trim_end().ends_with("</svg>"));
        assert_eq!(svg.matches("<polyline").count(), 1);
    }
}
