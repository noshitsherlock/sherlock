use eframe::egui::{self, Color32, RichText, Stroke};
use noshitsherlock::bulk::StopPlan;
use noshitsherlock::inventory::{Inventory, Purpose, Runtime};
use noshitsherlock::{Entry, Scope, Snapshot};
use std::collections::BTreeSet;
use std::{
    num::NonZeroU16,
    path::Path,
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    time::{Duration, Instant},
};

mod preferences;
use preferences::Filters;

pub fn run() -> eframe::Result {
    let mut size = [1120.0, 740.0];
    // Development-only capture controls; release builds always use the normal viewport.
    if cfg!(debug_assertions)
        && let Ok(value) = std::env::var("SHERLOCK_UI_TEST_SIZE")
        && let Some((w, h)) = value.split_once('x')
        && let (Ok(w), Ok(h)) = (w.parse::<f32>(), h.parse::<f32>())
    {
        size = [w.clamp(820.0, 1800.0), h.clamp(520.0, 1200.0)];
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(size)
            .with_min_inner_size([820.0, 520.0])
            .with_app_id("local.noshitsherlock"),
        ..Default::default()
    };
    eframe::run_native(
        "NoShitSherlock",
        options,
        Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))),
    )
}
#[derive(Clone, Copy)]
struct Palette {
    background: Color32,
    panel: Color32,
    raised: Color32,
    line: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    selected: Color32,
    danger: Color32,
    danger_bg: Color32,
    green: Color32,
    green_bg: Color32,
}
impl Palette {
    fn new(dark: bool) -> Self {
        let c = Color32::from_rgb;
        if dark {
            Self {
                background: c(20, 24, 30),
                panel: c(25, 30, 37),
                raised: c(33, 40, 49),
                line: c(45, 54, 65),
                text: c(231, 236, 243),
                muted: c(157, 170, 187),
                accent: c(143, 190, 245),
                selected: c(35, 54, 75),
                danger: c(246, 169, 173),
                danger_bg: c(69, 39, 46),
                green: c(137, 208, 170),
                green_bg: c(27, 49, 42),
            }
        } else {
            Self {
                background: c(249, 250, 252),
                panel: c(240, 243, 247),
                raised: c(231, 236, 243),
                line: c(213, 221, 231),
                text: c(30, 41, 55),
                muted: c(85, 101, 121),
                accent: c(33, 91, 159),
                selected: c(221, 234, 250),
                danger: c(156, 42, 57),
                danger_bg: c(252, 227, 230),
                green: c(36, 113, 76),
                green_bg: c(231, 245, 236),
            }
        }
    }
}
fn setup(ctx: &egui::Context) -> Palette {
    let mut dark = ctx.style().visuals.dark_mode;
    if cfg!(debug_assertions)
        && let Ok(theme) = std::env::var("SHERLOCK_UI_TEST_THEME")
    {
        dark = theme != "light";
    }
    let p = Palette::new(dark);
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(data) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        fonts.font_data.insert(
            "platform-ui".into(),
            egui::FontData::from_owned(data).into(),
        );
        fonts
            .families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "platform-ui".into());
        ctx.set_fonts(fonts);
    }
    let mut style = (*ctx.style()).clone();
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(22.0));
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
    style
        .text_styles
        .insert(egui::TextStyle::Monospace, egui::FontId::monospace(12.0));
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    style.spacing.interact_size.y = 30.0;
    style.animation_time = 0.0;
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.muted);
    v.panel_fill = p.background;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.background;
    v.faint_bg_color = p.raised;
    v.code_bg_color = p.background;
    v.hyperlink_color = p.accent;
    v.window_stroke = Stroke::new(1.0_f32, p.line);
    v.window_corner_radius = 12.into();
    v.selection.bg_fill = p.selected;
    v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    for state in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        state.corner_radius = 6.into();
        state.expansion = 0.0;
        state.fg_stroke = Stroke::new(1.0_f32, p.text);
        state.bg_stroke = Stroke::new(1.0_f32, p.line);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.line);
    v.widgets.inactive.bg_fill = p.panel;
    v.widgets.inactive.weak_bg_fill = p.panel;
    v.widgets.hovered.bg_fill = p.raised;
    v.widgets.hovered.weak_bg_fill = p.raised;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.muted);
    v.widgets.active.bg_fill = p.selected;
    v.widgets.active.weak_bg_fill = p.selected;
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    v.widgets.open.bg_fill = p.selected;
    v.widgets.open.weak_bg_fill = p.selected;
    style.visuals = v;
    ctx.set_style(style);
    p
}
enum Message {
    Snapshot(Snapshot),
    BulkStopped(Result<String, String>),
    Stopped(Result<noshitsherlock::StopResult, String>),
}

const PORT_INPUT_ID: &str = "exact_port_filter";
const PORT_GUIDANCE: &str = "Enter a whole port number from 1 through 65535.";
const COPY_FEEDBACK_DURATION: Duration = Duration::from_secs(2);
const COPY_PID_WIDTH: f32 = 72.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PortFilter {
    Inactive,
    Exact(NonZeroU16),
    Invalid,
}

impl PortFilter {
    fn parse(input: &str) -> Self {
        let input = input.trim();
        if input.is_empty() {
            Self::Inactive
        } else if input.bytes().all(|byte| byte.is_ascii_digit())
            && let Ok(port) = input.parse()
        {
            Self::Exact(port)
        } else {
            Self::Invalid
        }
    }

    fn matches(self, entry: &Entry) -> bool {
        match self {
            Self::Inactive => true,
            Self::Exact(port) => entry
                .listeners
                .iter()
                .any(|listener| listener.port == port.get()),
            Self::Invalid => false,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PidCopyRow {
    service_root: Option<(u32, u64)>,
    process: (u32, u64),
}

struct App {
    preference_path: Option<std::path::PathBuf>,
    snapshot: Option<Arc<Snapshot>>,
    inventory: Option<Arc<Inventory>>,
    grouped: bool,
    runtime: Option<Runtime>,
    purpose: Option<Purpose>,
    selected_services: BTreeSet<String>,
    bulk_pending: Option<StopPlan>,
    bulk_results: Option<String>,
    bulk_force: bool,
    query: String,
    port_input: String,
    scope: Scope,
    selected: Option<u32>,
    pending: Option<(Entry, bool)>,
    status: Option<(String, bool)>,
    busy: bool,
    stopping_pid: Option<u32>,
    auto_refresh: bool,
    last_scan: Instant,
    tx: Sender<Message>,
    rx: Receiver<Message>,
    palette: Palette,
    copied: Option<(String, Instant)>,
    copied_pid: Option<(PidCopyRow, Instant)>,
    full_command: bool,
    list_scroll: f32,
    search_active: bool,
    #[cfg(test)]
    probe: Probe,
}
impl App {
    fn new(ctx: &egui::Context) -> Self {
        let mut app = Self::session(ctx, preferences::path());
        app.refresh(ctx);
        app
    }
    fn session(ctx: &egui::Context, preference_path: Option<std::path::PathBuf>) -> Self {
        let filters = Filters::load(preference_path.as_deref());
        let palette = setup(ctx);
        let (tx, rx) = mpsc::channel();
        Self {
            preference_path,
            snapshot: None,
            inventory: None,
            grouped: true,
            runtime: filters.runtime,
            purpose: filters.purpose,
            selected_services: BTreeSet::new(),
            bulk_pending: None,
            bulk_results: None,
            bulk_force: false,
            query: if cfg!(debug_assertions) {
                std::env::var("SHERLOCK_UI_TEST_QUERY").unwrap_or_default()
            } else {
                String::new()
            },
            port_input: String::new(),
            scope: filters.scope,
            selected: None,
            pending: None,
            status: None,
            busy: false,
            stopping_pid: None,
            auto_refresh: true,
            last_scan: Instant::now(),
            tx,
            rx,
            palette,
            copied: None,
            copied_pid: None,
            full_command: false,
            list_scroll: 0.0,
            search_active: false,
            #[cfg(test)]
            probe: Probe::default(),
        }
    }
    fn refresh(&mut self, ctx: &egui::Context) {
        if self.busy {
            return;
        }
        self.busy = true;
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Message::Snapshot(noshitsherlock::scan()));
            ctx.request_repaint();
        });
    }
    fn stop(&mut self, entry: Entry, force: bool, ctx: &egui::Context) {
        self.busy = true;
        self.stopping_pid = Some(entry.pid());
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Message::Stopped(noshitsherlock::stop(
                &entry.identity,
                force,
            )));
            ctx.request_repaint();
        });
    }
    fn choose(&mut self, pid: u32) {
        if self.selected != Some(pid) {
            self.full_command = false;
            self.copied = None;
        }
        self.selected = Some(pid);
    }
    fn copy(&mut self, ctx: &egui::Context, key: &str, value: String) {
        ctx.copy_text(value);
        self.copied = Some((key.into(), Instant::now()));
    }
    fn was_copied(&self, key: &str) -> bool {
        self.copied
            .as_ref()
            .is_some_and(|(k, t)| k == key && t.elapsed() < COPY_FEEDBACK_DURATION)
    }
    fn copy_pid_button(&mut self, ui: &mut egui::Ui, entry: &Entry, service_root: Option<&Entry>) {
        let row = PidCopyRow {
            service_root: service_root.map(|root| (root.pid(), root.identity.started)),
            process: (entry.pid(), entry.identity.started),
        };
        let copied = if let Some((key, time)) = self.copied_pid
            && key == row
            && let Some(remaining) = COPY_FEEDBACK_DURATION.checked_sub(time.elapsed())
            && !remaining.is_zero()
        {
            ui.ctx().request_repaint_after(remaining);
            true
        } else {
            false
        };
        let response = ui.add_sized(
            [COPY_PID_WIDTH, 26.0],
            egui::Button::new(if copied { "Copied" } else { "Copy PID" }),
        );
        #[cfg(test)]
        self.probe.copy_pids.insert(
            (service_root.map(Entry::pid), entry.pid()),
            (response.rect, response.id),
        );
        if response.clicked() {
            ui.ctx().copy_text(entry.pid().to_string());
            self.copied_pid = Some((row, Instant::now()));
            ui.ctx().request_repaint();
        }
    }
    fn current_filters(&self) -> Filters {
        Filters {
            scope: self.scope,
            runtime: self.runtime,
            purpose: self.purpose,
        }
    }
    fn reset_filters(&mut self) {
        let defaults = Filters::default();
        self.scope = defaults.scope;
        self.runtime = defaults.runtime;
        self.purpose = defaults.purpose;
    }
    fn ui(&mut self, ctx: &egui::Context) {
        let before = self.current_filters();
        self.render(ctx);
        let after = self.current_filters();
        if after != before
            && let Some(path) = &self.preference_path
            && after.save(path).is_err()
        {
            self.status = Some(("Could not save filters".into(), true));
        }
    }
    fn render(&mut self, ctx: &egui::Context) {
        #[cfg(test)]
        {
            self.probe = Probe::default();
        }
        let mut initial_snapshot = false;
        while let Ok(message) = self.rx.try_recv() {
            self.busy = false;
            match message {
                Message::Snapshot(snapshot) => {
                    initial_snapshot |= self.snapshot.is_none();
                    let inventory = Inventory::build(&snapshot);
                    // Debug-only staging for native verification; this never sends signals.
                    if cfg!(debug_assertions)
                        && self.snapshot.is_none()
                        && !self.query.is_empty()
                        && let Ok(mode) = std::env::var("SHERLOCK_UI_TEST_SELECTION")
                    {
                        self.selected_services = inventory
                            .services
                            .iter()
                            .filter(|s| {
                                s.eligible
                                    && s.pids.iter().any(|id| {
                                        snapshot
                                            .processes
                                            .iter()
                                            .any(|p| p.pid() == *id && p.matches(&self.query, None))
                                    })
                            })
                            .map(|s| s.id.clone())
                            .collect();
                        if mode == "review" {
                            self.bulk_pending = StopPlan::services(
                                &snapshot,
                                &inventory,
                                &self.selected_services.iter().cloned().collect::<Vec<_>>(),
                            )
                            .ok();
                        }
                    }
                    self.inventory = Some(Arc::new(inventory));
                    self.snapshot = Some(Arc::new(snapshot));
                    self.last_scan = Instant::now();
                }
                Message::BulkStopped(result) => {
                    self.status = Some(match result {
                        Ok(s) => {
                            self.bulk_results = Some(s);
                            ("Stop completed. Review individual outcomes.".into(), false)
                        }
                        Err(e) => (e, true),
                    });
                    self.selected_services.clear();
                    self.refresh(ctx);
                }
                Message::Stopped(result) => {
                    self.stopping_pid = None;
                    self.status = Some(match result {
                        Ok(r) => (r.message, false),
                        Err(e) => (e, true),
                    });
                    self.refresh(ctx);
                }
            }
        }
        if self.auto_refresh
            && self.last_scan.elapsed() >= Duration::from_secs(3)
            && (self.pending.is_none()
                && self.bulk_pending.is_none()
                && self.bulk_results.is_none())
        {
            self.refresh(ctx);
        }
        ctx.request_repaint_after(Duration::from_millis(250));
        if (self.pending.is_none() && self.bulk_pending.is_none() && self.bulk_results.is_none())
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::R))
        {
            self.refresh(ctx);
        }
        // Own list navigation before TextEdit sees an arrow. egui can move focus at
        // begin-pass before a newly focused row has acquired its lock filter.
        let arrow_direction = if !egui::Popup::is_any_open(ctx)
            && !self.search_active
            && !ctx.memory(|m| m.has_focus(egui::Id::new(PORT_INPUT_ID)))
            && (self.pending.is_none()
                && self.bulk_pending.is_none()
                && self.bulk_results.is_none())
        {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)) {
                Some(true)
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)) {
                Some(false)
            } else {
                None
            }
        } else {
            None
        };
        let snapshot = self.snapshot.clone();
        let counts = snapshot
            .as_ref()
            .map(|s| noshitsherlock::summary_counts(s))
            .unwrap_or_default();
        let wide = ctx.content_rect().width() >= 1060.0;
        self.toolbar(ctx);
        self.footer(ctx);
        self.filters(ctx);
        if wide {
            self.navigation(ctx, &counts);
        }
        let port = PortFilter::parse(&self.port_input);
        let mut entries = snapshot
            .as_ref()
            .map(|s| ordered(s, self.scope, &self.query))
            .unwrap_or_default();
        entries.retain(|e| {
            port.matches(e)
                && self.inventory.as_ref().is_none_or(|inv| {
                    inv.classification(e.pid()).is_some_and(|c| {
                        self.runtime.is_none_or(|r| r == c.runtime)
                            && self.purpose.is_none_or(|p| c.purposes.contains(&p))
                    })
                })
        });

        let matching: BTreeSet<u32> = entries.iter().map(|e| e.pid()).collect();
        #[cfg(test)]
        {
            self.probe.matching = matching.iter().copied().collect();
        }
        if initial_snapshot {
            self.selected = entries.first().map(|entry| entry.pid());
            if port == PortFilter::Inactive
                && self.grouped
                && let Some(inv) = &self.inventory
                && let Some(service) = inv
                    .services
                    .iter()
                    .filter(|service| {
                        service.eligible
                            && service.pids.iter().any(|id| matching.contains(id))
                            && service.pids.iter().any(|id| {
                                inv.classification(*id)
                                    .is_some_and(|c| c.purposes.contains(&Purpose::Server))
                            })
                    })
                    .min_by_key(|service| (&service.project_id, service.root_pid))
            {
                self.selected = Some(service.root_pid);
            }
        }
        // Filtering never leaves an unrelated, hidden process in the inspector.
        let mut selected = snapshot.as_ref().and_then(|s| {
            s.processes
                .iter()
                .find(|entry| Some(entry.pid()) == self.selected)
        });
        let visible_in_inspector = selected.is_some_and(|entry| {
            matching.contains(&entry.pid())
                || (self.grouped
                    && self.inventory.as_ref().is_some_and(|inv| {
                        inv.services.iter().any(|service| {
                            service.pids.contains(&entry.pid())
                                && service.pids.iter().any(|id| matching.contains(id))
                        })
                    }))
        });
        if !visible_in_inspector {
            if selected.is_some() || port != PortFilter::Inactive {
                self.selected = None;
            }
            selected = None;
        }

        let mut keyboard_target = None;
        if let Some(down) = arrow_direction
            && !entries.is_empty()
        {
            let current = entries.iter().position(|p| Some(p.pid()) == self.selected);
            let next = match current {
                None => 0,
                Some(i) if down => (i + 1).min(entries.len() - 1),
                Some(i) => i.saturating_sub(1),
            };
            self.choose(entries[next].pid());
            selected = Some(entries[next]);
            self.search_active = false;
            keyboard_target = Some(next);
        }
        self.inspector(ctx, selected);
        if self.grouped && self.inventory.is_some() {
            self.grouped_list(
                ctx,
                &matching,
                port,
                keyboard_target.and_then(|i| entries.get(i).map(|e| e.pid())),
            );
        } else {
            self.process_list(ctx, &entries, &counts, !wide, keyboard_target);
        }
        self.confirmation(ctx);
        self.bulk_confirmation(ctx);
        if let Some(results) = self.bulk_results.clone() {
            let mut close = false;
            let modal = egui::Modal::new(egui::Id::new("bulk_results")).show(ctx, |ui| {
                ui.set_width(500.0);
                ui.heading("Stop outcomes");
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 160.0).max(100.0))
                    .show(ui, |ui| {
                        ui.add(egui::Label::new(results).wrap());
                    });
                close = ui.button("Done").clicked();
            });
            if close || modal.should_close() {
                self.bulk_results = None;
            }
        }
    }
    fn filters(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        let compact = ctx.content_rect().width() < 1060.0;
        egui::TopBottomPanel::top("inventory_filters")
            .frame(
                egui::Frame::new()
                    .fill(p.background)
                    .inner_margin(egui::Margin::symmetric(20, 9)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    egui::Frame::new()
                        .fill(p.raised)
                        .corner_radius(7)
                        .inner_margin(3)
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                ui.selectable_value(&mut self.grouped, true, "Projects");
                                ui.selectable_value(&mut self.grouped, false, "Processes");
                            });
                        });
                    ui.add_space(6.0);
                    if self.grouped && compact {
                        let _combo = egui::ComboBox::from_id_salt("compact_scope")
                            .width(112.0)
                            .selected_text(match self.scope {
                                Scope::Development => "Development",
                                Scope::Listeners => "Listening",
                                Scope::All => "All processes",
                            })
                            .show_ui(ui, |ui| {
                                let _choice = ui.selectable_value(
                                    &mut self.scope,
                                    Scope::Development,
                                    "Development",
                                );
                                #[cfg(test)]
                                {
                                    self.probe.buttons.insert("Development", _choice.rect);
                                }
                                let _choice = ui.selectable_value(
                                    &mut self.scope,
                                    Scope::Listeners,
                                    "Listening",
                                );
                                #[cfg(test)]
                                {
                                    self.probe.buttons.insert("Listening", _choice.rect);
                                }
                                let _choice = ui.selectable_value(
                                    &mut self.scope,
                                    Scope::All,
                                    "All processes",
                                );
                                #[cfg(test)]
                                {
                                    self.probe.buttons.insert("All processes", _choice.rect);
                                }
                            });
                        #[cfg(test)]
                        {
                            self.probe.buttons.insert("scope", _combo.response.rect);
                        }
                    }
                    let runtime = egui::ComboBox::from_id_salt("runtime_filter")
                        .selected_text(format!(
                            "Runtime: {}",
                            self.runtime.map_or("All", runtime_label)
                        ))
                        .width(132.0)
                        .show_ui(ui, |ui| {
                            let _choice =
                                ui.selectable_value(&mut self.runtime, None, "All runtimes");
                            #[cfg(test)]
                            {
                                self.probe.buttons.insert("All runtimes", _choice.rect);
                            }
                            for r in Runtime::ALL {
                                let _choice = ui.selectable_value(
                                    &mut self.runtime,
                                    Some(r),
                                    runtime_label(r),
                                );
                                #[cfg(test)]
                                {
                                    self.probe.buttons.insert(runtime_label(r), _choice.rect);
                                }
                            }
                        });
                    #[cfg(test)]
                    {
                        self.probe.runtime = Some(runtime.response.rect);
                    }
                    #[cfg(not(test))]
                    {
                        let _ = runtime;
                    }
                    let _combo = egui::ComboBox::from_id_salt("purpose_filter")
                        .selected_text(format!(
                            "Purpose: {}",
                            self.purpose.map_or("All", |p| p.label())
                        ))
                        .width(132.0)
                        .show_ui(ui, |ui| {
                            let _choice =
                                ui.selectable_value(&mut self.purpose, None, "All purposes");
                            #[cfg(test)]
                            {
                                self.probe.buttons.insert("All purposes", _choice.rect);
                            }
                            for p in Purpose::ALL {
                                let _choice =
                                    ui.selectable_value(&mut self.purpose, Some(p), p.label());
                                #[cfg(test)]
                                {
                                    self.probe.buttons.insert(p.label(), _choice.rect);
                                }
                            }
                        });
                    #[cfg(test)]
                    {
                        self.probe.buttons.insert("purpose", _combo.response.rect);
                    }
                    if self.current_filters() != Filters::default() && {
                        let reset = ui.small_button("Reset filters");
                        #[cfg(test)]
                        {
                            self.probe.buttons.insert("reset", reset.rect);
                        }
                        reset.clicked()
                    } {
                        self.reset_filters();
                    }
                    if compact {
                        ui.end_row();
                    }
                    ui.horizontal(|ui| {
                        let label = ui.label("Port");
                        let input = ui
                            .add(
                                egui::TextEdit::singleline(&mut self.port_input)
                                    .id(egui::Id::new(PORT_INPUT_ID))
                                    .desired_width(64.0),
                            )
                            .labelled_by(label.id);
                        let clear = ui.add_enabled(
                            !self.port_input.is_empty(),
                            egui::Button::new("Clear port").frame(false),
                        );
                        #[cfg(test)]
                        {
                            self.probe.port = Some(input.rect);
                            self.probe.clear_port = Some(clear.rect);
                        }
                        #[cfg(not(test))]
                        let _ = input;
                        if clear.clicked() {
                            self.port_input.clear();
                        }
                    });
                });
                if PortFilter::parse(&self.port_input) == PortFilter::Invalid {
                    ui.label(RichText::new(PORT_GUIDANCE).color(p.danger));
                }
            });
    }
    fn port_empty_state(&mut self, ui: &mut egui::Ui) -> bool {
        match PortFilter::parse(&self.port_input) {
            PortFilter::Inactive => false,
            PortFilter::Invalid => true,
            PortFilter::Exact(port) => {
                ui.label(format!("No matching TCP listeners on port {port}."));
                let clear = ui.button("Clear port");
                #[cfg(test)]
                {
                    self.probe.empty_clear_port = Some(clear.rect);
                }
                if clear.clicked() {
                    self.port_input.clear();
                }
                true
            }
        }
    }
    fn grouped_list(
        &mut self,
        ctx: &egui::Context,
        visible: &BTreeSet<u32>,
        port: PortFilter,
        keyboard_pid: Option<u32>,
    ) {
        let Some(inv) = self.inventory.clone() else {
            return;
        };
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        let p = self.palette;
        let mut projects: Vec<_> = inv
            .projects
            .iter()
            .filter(|project| project.pids.iter().any(|id| visible.contains(id)))
            .collect();
        projects.sort_by_key(|project| {
            (
                !inv.services.iter().any(|s| {
                    s.project_id == project.id
                        && s.eligible
                        && s.pids.iter().any(|id| {
                            visible.contains(id)
                                && inv
                                    .classification(*id)
                                    .is_some_and(|c| c.purposes.contains(&Purpose::Server))
                        })
                }),
                project.name.to_lowercase(),
            )
        });
        let service_count = inv
            .services
            .iter()
            .filter(|s| s.pids.iter().any(|id| visible.contains(id)))
            .count();
        egui::CentralPanel::default().frame(egui::Frame::new().fill(p.background).inner_margin(egui::Margin::symmetric(20, 18))).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Workspace");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} projects · {} services", projects.len(), service_count)).size(11.5).color(p.muted));
                });
            });
            ui.add_space(8.0);
            if !self.selected_services.is_empty() {
                egui::Frame::new().fill(p.selected).corner_radius(7).inner_margin(10).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("{} selected", self.selected_services.len())).strong());
                        let review = ui.add_enabled(!self.busy, egui::Button::new("Review stop…"));
                        #[cfg(test)] { self.probe.bulk_review = Some(review.rect); }
                        if review.clicked() {
                            let ids = self.selected_services.iter().cloned().collect::<Vec<_>>();
                            match StopPlan::services(&snapshot, &inv, &ids) {
                                Ok(plan) => { self.bulk_force = false; self.bulk_pending = Some(plan); }
                                Err(e) => self.status = Some((e, true)),
                            }
                        }
                        if ui.add(egui::Button::new("Clear selection").frame(false)).clicked() { self.selected_services.clear(); }
                    });
                });
                ui.add_space(8.0);
            }
            ui.separator();
            if visible.is_empty() {
                ui.add_space(28.0);
                ui.label(RichText::new("No matching processes").size(17.0).strong());
                if !self.port_empty_state(ui) {
                    ui.label("Try another runtime or purpose, or browse All processes.");
                    let reset=ui.button("Reset search and filters");
#[cfg(test)] { self.probe.buttons.insert("empty",reset.rect); }
if reset.clicked() { self.query.clear(); self.reset_filters(); }
                }
            }
            egui::ScrollArea::vertical().id_salt("project_scroll").auto_shrink([false, false]).show(ui, |ui| {
                for project in projects {
                    let mut services: Vec<_> = inv.services.iter().filter(|s| s.project_id == project.id && s.pids.iter().any(|id| visible.contains(id))).collect();
                    services.sort_by_key(|s| (!s.eligible, !s.pids.iter().any(|id| inv.classification(*id).is_some_and(|c| c.purposes.contains(&Purpose::Server))), s.root_pid));
                    let eligible: Vec<_> = services.iter().filter(|s| s.eligible && s.pids.iter().any(|id| inv.classification(*id).is_some_and(|c| c.purposes.contains(&Purpose::Server)))).collect();
                    ui.scope_builder(egui::UiBuilder::new().id(("project_widgets", &project.id)), |ui| {
                    ui.add_space(10.0);
                    let id = ui.make_persistent_id(("project", &project.id));
                    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, true);
                    if keyboard_pid.is_some_and(|pid| project.pids.contains(&pid)) { state.set_open(true); }
                    state.show_header(ui, |ui| {
                        let available = ui.available_width();
                        let action_width = if eligible.is_empty() { 0.0 } else { 98.0 };
                        let (rect, _) = ui.allocate_exact_size(egui::vec2((available - action_width - 8.0).max(40.0), 42.0), egui::Sense::hover());
                        draw_icon(ui.painter(), Icon::Folder, rect.min + egui::vec2(0.0, 4.0), 17.0, p.muted);
                        paint_text(ui, rect.min + egui::vec2(25.0, 1.0), rect.width() - 25.0, RichText::new(&project.name).size(15.0).strong().color(p.text));
                        let path = project.path.as_deref().map(compact_folder).unwrap_or_else(|| "Folder unavailable".into());
                        paint_text(ui, rect.min + egui::vec2(25.0, 25.0), rect.width() - 25.0, RichText::new(path).size(11.5).color(p.muted));
                        ui.interact(rect, id.with("path"), egui::Sense::hover()).on_hover_text(project.path.as_deref().unwrap_or("Folder unavailable"));
                        if !eligible.is_empty() {
                            let select = ui.add_sized([98.0, 28.0], egui::Button::new("Select servers").frame(false));
                            #[cfg(test)] { self.probe.project_select = Some(select.rect); }
                            if select.clicked() { self.selected_services.extend(eligible.iter().map(|s| s.id.clone())); }
                        }
                    }).body_unindented(|ui| {
                        ui.add_space(3.0);
                        for service in &services {
                            let Some(root) = snapshot.processes.iter().find(|e| e.pid() == service.root_pid) else { continue; };
                            ui.scope_builder(egui::UiBuilder::new().id(("service_widgets", root.pid(), root.identity.started)), |ui| {
                            let service_key = ui.make_persistent_id(("service", &service.id));
                            let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), service_key, false);
                            if keyboard_pid.is_some_and(|pid| service.pids.contains(&pid) && pid != root.pid()) { state.set_open(true); }

                            let header = state.show_header(ui, |ui| {
                                let mut checked = self.selected_services.contains(&service.id);
                                let check = ui.add_enabled(service.eligible, egui::Checkbox::without_text(&mut checked));
                                #[cfg(test)] { self.probe.service_checks.insert(root.pid(), check.rect); }
                                check.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, service.eligible, checked, format!("Select service {}, PID {}", root.name, root.pid())));
                                check.clone().on_hover_text(service.exclusion.as_deref().unwrap_or("Include this service in stop review"));
                                if check.changed() { if checked { self.selected_services.insert(service.id.clone()); } else { self.selected_services.remove(&service.id); } }
                                let can_copy = visible.contains(&root.pid()) && !root.listeners.is_empty();
                                let copy_space = if can_copy { COPY_PID_WIDTH + ui.spacing().item_spacing.x } else { 0.0 };
                                let response = ui.add_sized([ui.available_width() - copy_space, 50.0], egui::Button::new("").frame(false));
                                let selected = self.selected == Some(root.pid());
                                if selected || response.hovered() || response.has_focus() {
                                    ui.painter().rect_filled(response.rect, 7, if selected { p.selected } else { p.raised });
                                }
                                if response.has_focus() { ui.painter().rect_stroke(response.rect, 7, Stroke::new(1.0_f32, p.accent), egui::StrokeKind::Inside); }
                                let left = response.rect.left() + 12.0;
                                let ports: BTreeSet<u16> = snapshot.processes.iter().filter(|e| service.pids.contains(&e.pid())).flat_map(|e| e.listeners.iter().map(|l| l.port)).collect();
                                let port_label = if let PortFilter::Exact(number) = port {
                                    if port.matches(root) { format!("TCP {number}") } else { format!("Service TCP {number}") }
                                } else if ports.is_empty() { inv.classification(root.pid()).map(|c| if c.purposes.contains(&Purpose::Agent) { "Agent" } else if c.purposes.contains(&Purpose::Database) { "Database" } else if c.purposes.contains(&Purpose::Watcher) { "Watcher" } else { "Process" }).unwrap_or("Process").into() } else { format!("TCP {}", ports.iter().map(u16::to_string).collect::<Vec<_>>().join(", ")) };
                                let badge_galley = ui.painter().layout_no_wrap(port_label.clone(), egui::FontId::proportional(11.0), p.text);
                                let right_width = (badge_galley.size().x + 14.0).min(132.0);
                                let title = service.pids.iter().find_map(|id| inv.classification(*id).and_then(|c| c.framework.as_deref())).unwrap_or(&root.name);
                                paint_text(ui, egui::pos2(left, response.rect.top() + 6.0), response.rect.width() - right_width - 24.0, RichText::new(title).size(14.0).strong().color(p.text));
                                let runtime = inv.classification(root.pid()).map_or("Unknown", |c| runtime_label(c.runtime));
                                let context = if port != PortFilter::Inactive && !visible.contains(&root.pid()) { " · context" } else { "" };
                                let detail = format!("{runtime} · PID {} · {} {}{context}", root.pid(), service.pids.len(), if service.pids.len() == 1 { "process" } else { "processes" });
                                paint_text(ui, egui::pos2(left, response.rect.top() + 28.0), response.rect.width() - 24.0, RichText::new(detail).size(11.5).color(p.muted));
                                let label_rect = egui::Rect::from_min_size(egui::pos2(response.rect.right() - right_width - 8.0, response.rect.top() + 5.0), egui::vec2(right_width, 22.0));
                                ui.painter().rect_filled(label_rect, 5, if ports.is_empty() { p.raised } else { p.green_bg });
                                paint_text(ui, label_rect.min + egui::vec2(7.0, 3.0), label_rect.width() - 14.0, RichText::new(&port_label).size(11.0).color(if ports.is_empty() { p.muted } else { p.green }));
                                response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, format!("{}, PID {}, {runtime}, {port_label}, {}", title, root.pid(), root.folder())));
                                response.clone().on_hover_text(format!("{}\n{}", root.command_display(), service.exclusion.as_deref().unwrap_or("Expand to inspect related processes")));
                                #[cfg(test)] { self.probe.service_rows.insert(root.pid(), response.rect); self.probe.service_ids.insert(root.pid(), response.id); }
                                if keyboard_pid == Some(root.pid()) { response.request_focus(); response.scroll_to_me(Some(egui::Align::Center)); }
                                if response.clicked() { self.choose(root.pid()); }
                                if can_copy { self.copy_pid_button(ui, root, Some(root)); }
                            });
                            #[cfg(test)] {  }
                            let body = header.body_unindented(|ui| {
                                let mut members: Vec<_> = snapshot.processes.iter().filter(|e| service.pids.contains(&e.pid()) && e.pid() != root.pid()).collect();
                                members.sort_by_key(|e| process_path(&snapshot, &service.pids, root.pid(), e.pid()));
                                if members.is_empty() {
                                    ui.indent(service_key.with("single"), |ui| { ui.label(RichText::new("No child processes in this service").size(11.5).color(p.muted)); });
                                }
                                for entry in members {
                                    let depth = inv.depth(&snapshot, entry.pid()).min(8);
                                    ui.scope_builder(egui::UiBuilder::new().id(("member_widgets", &service.id, entry.pid(), entry.identity.started)), |ui| { ui.horizontal(|ui| {
                                        ui.add_space(42.0 + depth as f32 * 12.0);
                                        let c = inv.classification(entry.pid());
                                        let listener = match port {
                                            PortFilter::Exact(number) if port.matches(entry) => format!(" · TCP {number} listener"),
                                            _ => String::new(),
                                        };
                                        let context = if visible.contains(&entry.pid()) { "" } else { " · context" };
                                        let text = format!("{} · PID {} · {}{listener}{context}", entry.name, entry.pid(), c.map_or("Unknown", |c| runtime_label(c.runtime)));
                                        let can_copy = visible.contains(&entry.pid()) && !entry.listeners.is_empty();
                                        let copy_space = if can_copy { COPY_PID_WIDTH + ui.spacing().item_spacing.x } else { 0.0 };
                                        let button = egui::Button::selectable(self.selected == Some(entry.pid()), text);
                                        let response = ui.add_sized([ui.available_width() - copy_space, 30.0], if can_copy { button.truncate() } else { button });
                                        if keyboard_pid == Some(entry.pid()) { response.request_focus(); response.scroll_to_me(Some(egui::Align::Center)); }
                                        if response.clicked() { self.choose(entry.pid()); }
                                        #[cfg(test)] { self.probe.service_rows.insert(entry.pid(), response.rect); }
                                        if can_copy { self.copy_pid_button(ui, entry, Some(root)); }
                                    }); });
                                }
                                if let Some(reason) = &service.exclusion { ui.indent(service_key.with("reason"), |ui| { ui.add(egui::Label::new(RichText::new(reason).small().color(p.muted)).wrap()); }); }
                                ui.add_space(4.0);
                            });

                            #[cfg(test)] { self.probe.disclosures.insert(root.pid(), body.0.rect); }
                            #[cfg(not(test))] { let _ = body; }
                            ui.add_space(2.0);
                            });
                        }
                    });
                    ui.add_space(10.0);
                    ui.separator();
                    });
                }
            });
        });
    }
    fn bulk_confirmation(&mut self, ctx: &egui::Context) {
        let Some(plan) = self.bulk_pending.clone() else {
            return;
        };
        let mut confirm = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::new("bulk_stop_review")).show(ctx, |ui| {
            ui.set_width(500.0_f32.min(ctx.content_rect().width() - 64.0));
            ui.heading(format!("Stop {} {}?", plan.targets.len(), if plan.targets.len() == 1 { "process" } else { "processes" }));
            ui.label("SIGTERM asks each process to exit. Force stop is never automatic.");
            ui.checkbox(&mut self.bulk_force, "Force stop with SIGKILL (unsaved work may be lost)");
            egui::ScrollArea::vertical().max_height((ctx.content_rect().height() - 240.0).max(120.0)).show(ui, |ui| {
                for entry in &plan.targets {
                    ui.separator();
                    ui.label(RichText::new(format!("{} · PID {} · {}", entry.name, entry.pid(), entry.ports_display())).strong());
                    ui.add(egui::Label::new(entry.folder()).wrap());
                    ui.add(egui::Label::new(RichText::new(entry.command_display()).small()).wrap());
                }
                for reason in &plan.exclusions { ui.add(egui::Label::new(format!("Excluded: {reason}")).wrap()); }
            });
            ui.label(RichText::new("Identities and service membership are checked again before any signals. Changed plans must be reviewed again.").small());
            ui.horizontal(|ui| {
                let cancel_button = ui.button("Cancel");
                #[cfg(test)] { self.probe.bulk_cancel = Some(cancel_button.rect); }
                cancel = cancel_button.clicked();
                confirm = ui.add_enabled(!self.busy && !plan.targets.is_empty(), egui::Button::new(RichText::new(if self.bulk_force { "Force stop reviewed processes" } else { "Stop reviewed processes" }).color(self.palette.danger)).fill(self.palette.danger_bg)).clicked();
            });
        });
        if confirm {
            self.bulk_pending = None;
            self.busy = true;
            let tx = self.tx.clone();
            let ctx = ctx.clone();
            let force = self.bulk_force;
            std::thread::spawn(move || {
                let result = noshitsherlock::bulk::execute(&plan, force).map(|outcomes| {
                    // Keep every per-process outcome available in the status details.
                    outcomes
                        .iter()
                        .map(|o| format!("{} · PID {}\n{}\n", o.status, o.pid, o.message))
                        .collect::<Vec<_>>()
                        .join("\n")
                });
                let _ = tx.send(Message::BulkStopped(result));
                ctx.request_repaint();
            });
        } else if cancel || modal.should_close() {
            self.bulk_pending = None;
        }
    }

    fn toolbar(&mut self, ctx: &egui::Context) -> bool {
        let p = self.palette;
        let mut focused = false;
        egui::TopBottomPanel::top("toolbar")
            .exact_height(66.0)
            .frame(egui::Frame::new().fill(p.panel))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                draw_mark(
                    ui.painter(),
                    egui::pos2(rect.left() + 22.0, rect.top() + 21.0),
                    24.0,
                    p.accent,
                );
                paint_text(
                    ui,
                    egui::pos2(rect.left() + 60.0, rect.top() + 22.0),
                    170.0,
                    RichText::new("NoShitSherlock")
                        .size(18.0)
                        .strong()
                        .color(p.text),
                );
                let search_rect = egui::Rect::from_min_max(
                    egui::pos2(rect.left() + 238.0, rect.top() + 15.0),
                    egui::pos2(rect.right() - 158.0, rect.top() + 51.0),
                );
                let id = ui.make_persistent_id("process_search");
                let mut refocus = false;
                if (self.pending.is_none()
                    && self.bulk_pending.is_none()
                    && self.bulk_results.is_none())
                    && (self.search_active || ctx.memory(|m| m.has_focus(id)))
                    && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                {
                    self.query.clear();
                    refocus = true;
                }
                let search = ui.put(
                    search_rect,
                    egui::TextEdit::singleline(&mut self.query)
                        .id(id)
                        .hint_text("Search processes, folders, ports…")
                        .margin(egui::vec2(32.0, 9.0)),
                );
                draw_icon(
                    ui.painter(),
                    Icon::Search,
                    egui::pos2(search_rect.left() + 11.0, search_rect.center().y - 7.0),
                    14.0,
                    p.muted,
                );
                if self.query.is_empty() {
                    let hint = if cfg!(target_os = "macos") {
                        "⌘F"
                    } else {
                        "Ctrl F"
                    };
                    ui.painter().text(
                        search_rect.right_center() - egui::vec2(10.0, 0.0),
                        egui::Align2::RIGHT_CENTER,
                        hint,
                        egui::FontId::proportional(11.0),
                        p.muted,
                    );
                } else {
                    let clear = icon_button(
                        ui,
                        egui::Rect::from_center_size(
                            search_rect.right_center() - egui::vec2(17.0, 0.0),
                            egui::vec2(26.0, 26.0),
                        ),
                        Icon::Close,
                        "Clear search",
                        true,
                        false,
                        p,
                    );
                    #[cfg(test)]
                    {
                        self.probe.clear = Some(clear.rect);
                    }
                    if clear.clicked() {
                        self.query.clear();
                        search.request_focus();
                    }
                }
                if refocus
                    || ((self.pending.is_none()
                        && self.bulk_pending.is_none()
                        && self.bulk_results.is_none())
                        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)))
                {
                    search.request_focus();
                }
                focused = search.has_focus();
                #[cfg(test)]
                {
                    self.probe.search = Some(search.rect);
                }
                let live_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.right() - 100.0, rect.center().y),
                    egui::vec2(78.0, 32.0),
                );
                ui.put(
                    live_rect,
                    egui::Checkbox::new(&mut self.auto_refresh, "Live"),
                )
                .on_hover_text("Refresh every three seconds");
                let refresh_rect = egui::Rect::from_center_size(
                    egui::pos2(rect.right() - 34.0, rect.center().y),
                    egui::vec2(32.0, 32.0),
                );
                if icon_button(
                    ui,
                    refresh_rect,
                    Icon::Refresh,
                    "Refresh (Cmd/Ctrl-R)",
                    !self.busy,
                    true,
                    p,
                )
                .clicked()
                {
                    self.refresh(ctx);
                }
            });
        self.search_active = focused;
        focused
    }
    fn footer(&mut self, ctx: &egui::Context) {
        let p = self.palette;
        egui::TopBottomPanel::bottom("footer")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(20, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let text = if self.stopping_pid.is_some() {
                        "Stopping selected process…"
                    } else if self.busy && self.snapshot.is_none() {
                        "Reading processes…"
                    } else if self.auto_refresh {
                        "Live · updates every 3s"
                    } else {
                        "Live refresh paused"
                    };
                    let (r, _) =
                        ui.allocate_exact_size(egui::vec2(7.0, 14.0), egui::Sense::hover());
                    ui.painter().circle_filled(
                        r.center(),
                        2.5,
                        if self.auto_refresh { p.green } else { p.muted },
                    );
                    ui.label(RichText::new(text).size(11.5).color(p.muted));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("Local only").size(11.5).color(p.muted));
                        if ui.available_width() > 230.0 {
                            ui.label(
                                RichText::new("↑ ↓ Select   ·   Cmd/Ctrl-F Search")
                                    .size(11.5)
                                    .color(p.muted),
                            );
                        }
                    });
                });
                if let Some((text, error)) = self.status.clone() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(text).size(12.0).color(if error {
                            p.danger
                        } else {
                            p.text
                        }));
                        if ui.small_button("Dismiss").clicked() {
                            self.status = None;
                        }
                    });
                }
                if let Some(snapshot) = &self.snapshot
                    && !snapshot.warnings.is_empty()
                {
                    egui::CollapsingHeader::new(format!(
                        "Scan warnings ({})",
                        snapshot.warnings.len()
                    ))
                    .show(ui, |ui| {
                        for warning in &snapshot.warnings {
                            ui.label(RichText::new(warning).color(p.danger));
                        }
                    });
                }
            });
    }
    fn navigation(
        &mut self,
        ctx: &egui::Context,
        counts: &std::collections::BTreeMap<&str, usize>,
    ) {
        let p = self.palette;
        egui::SidePanel::left("navigation")
            .exact_width(178.0)
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(12, 20)),
            )
            .show(ctx, |ui| {
                for (scope, label, key, icon) in views() {
                    let count = counts.get(key).copied().unwrap_or(0);
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 38.0),
                        egui::Sense::click(),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::SelectableLabel,
                            true,
                            self.scope == scope,
                            format!("{label}: {count}"),
                        )
                    });
                    let active = self.scope == scope;
                    if active || response.hovered() || response.has_focus() {
                        ui.painter().rect_filled(
                            rect,
                            7,
                            if active { p.selected } else { p.raised },
                        );
                    }
                    if response.has_focus() {
                        ui.painter().rect_stroke(
                            rect,
                            7,
                            Stroke::new(1.0_f32, p.accent),
                            egui::StrokeKind::Inside,
                        );
                    }
                    draw_icon(
                        ui.painter(),
                        icon,
                        egui::pos2(rect.left() + 10.0, rect.center().y - 8.0),
                        16.0,
                        if active { p.accent } else { p.muted },
                    );
                    paint_text(
                        ui,
                        egui::pos2(rect.left() + 36.0, rect.center().y - 8.0),
                        rect.width() - 68.0,
                        RichText::new(label).size(12.5).color(if active {
                            p.text
                        } else {
                            p.muted
                        }),
                    );
                    ui.painter().text(
                        rect.right_center() - egui::vec2(9.0, 0.0),
                        egui::Align2::RIGHT_CENTER,
                        count.to_string(),
                        egui::FontId::proportional(11.5),
                        if active { p.accent } else { p.muted },
                    );
                    if response.clicked() {
                        self.scope = scope;
                        self.list_scroll = 0.0;
                    }
                    #[cfg(test)]
                    {
                        self.probe.views.insert(scope_key(scope), rect);
                    }
                    ui.add_space(3.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    ui.label(
                        RichText::new("Your processes only")
                            .size(11.5)
                            .color(p.muted),
                    );
                    ui.label(
                        RichText::new(if cfg!(target_os = "macos") {
                            "On this Mac"
                        } else {
                            "On this computer"
                        })
                        .size(12.0)
                        .color(p.text),
                    );
                });
            });
    }
    fn inspector(&mut self, ctx: &egui::Context, entry: Option<&Entry>) {
        let p = self.palette;
        let compact = ctx.content_rect().width() < 1060.0;
        egui::SidePanel::right("inspector").resizable(false).exact_width(if compact {292.0}else{324.0})
            .frame(egui::Frame::new().fill(p.panel).inner_margin(egui::Margin::symmetric(20,20)))
            .show(ctx,|ui| {
                let Some(entry)=entry else {
                    ui.add_space(32.0);
                    let (r,_)=ui.allocate_exact_size(egui::vec2(42.0,42.0),egui::Sense::hover());
                    ui.painter().rect_filled(r,10,p.raised);
                    draw_icon(ui.painter(),Icon::Terminal,r.min+egui::vec2(11.0,11.0),20.0,p.muted);
                    ui.add_space(12.0);ui.label(RichText::new("A closer look").size(18.0).strong());
                    ui.add_space(4.0);ui.label(RichText::new(if self.selected.is_some(){"This process has exited. Select another process to inspect."}else{"Select a process to see its folder, connections and command."}).color(p.muted));
                    return;
                };
                let (r,_)=ui.allocate_exact_size(egui::vec2(ui.available_width(),48.0),egui::Sense::hover());
                let tile=egui::Rect::from_min_size(r.min,egui::vec2(40.0,40.0));
                ui.painter().rect_filled(tile,10,p.raised);
                draw_icon(ui.painter(),if entry.listeners.is_empty(){Icon::Terminal}else{Icon::Globe},tile.min+egui::vec2(10.0,10.0),20.0,p.accent);
                paint_text(ui,r.min+egui::vec2(52.0,1.0),r.width()-52.0,RichText::new(project_title(entry)).size(17.0).strong().color(p.text));
                paint_text(ui,r.min+egui::vec2(52.0,24.0),r.width()-52.0,RichText::new(format!("{} · PID {}",entry.name,entry.pid())).size(12.0).color(p.muted));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let stop=ui.add_enabled(!self.busy,egui::Button::new(RichText::new(if self.stopping_pid == Some(entry.pid()) { "Stopping…" } else { "Stop process…" }).color(p.danger)).fill(p.background).stroke(Stroke::new(1.0_f32,p.line)).min_size(egui::vec2(132.0,34.0)));
                    #[cfg(test)] {self.probe.stop=Some(stop.rect);}
                    if stop.clicked() {self.pending=Some((entry.clone(),false));}
                    let force=ui.add_enabled(!self.busy,egui::Button::new("Force stop…").frame(false).min_size(egui::vec2(92.0,34.0))).on_hover_text("Send SIGKILL after a separate confirmation");
                    #[cfg(test)] {self.probe.force=Some(force.rect);}
                    if force.clicked() {self.pending=Some((entry.clone(),true));}
                });
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    property(ui,"Uptime",&age(entry.age_seconds),p);
                    ui.add_space(22.0);
                    property(ui,"Memory",&format!("{:.1} MiB",entry.memory_bytes as f64/1048576.0),p);
                });
                ui.add_space(12.0);ui.separator();
                egui::ScrollArea::vertical().id_salt("details_scroll").auto_shrink([false,false]).show(ui,|ui| {
                    let copied=self.was_copied("folder");
                    let copy_folder = section_header(ui,"Working folder",entry.cwd.as_ref().map(|_|copied),p);
                    #[cfg(test)] { self.probe.copy_folder = copy_folder.as_ref().map(|r| r.rect); }
                    if copy_folder.is_some_and(|r|r.clicked()) && let Some(folder)=&entry.cwd {self.copy(ctx,"folder",folder.clone());}
                    ui.add(egui::Label::new(entry.folder()).wrap().selectable(true));
                    section_header(ui,"Listening ports",None,p);
                    if entry.listeners.is_empty() {ui.label(RichText::new("No TCP listener observed").size(12.0).color(p.muted));}
                    for (index,listener) in entry.listeners.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            let (r,_)=ui.allocate_exact_size(egui::vec2(6.0,15.0),egui::Sense::hover());ui.painter().circle_filled(r.center(),2.5,p.green);
                            ui.add(egui::Label::new(RichText::new(&listener.address).monospace().color(p.text)).wrap().selectable(true));
                        });
                        // A normal copy control keeps full addresses available even when wrapped.
                        let key=format!("port-{index}");
                        if ui.small_button(if self.was_copied(&key){"Copied"}else{"Copy address"}).clicked() {self.copy(ctx,&key,listener.address.clone());}
                    }
                    section_header(ui,"Agent source",None,p);
                    if let Some(agent)=&entry.agent {
                        ui.horizontal(|ui| {badge(ui,agent,p.selected,p.accent);ui.label(RichText::new("Inferred").size(11.5).color(p.muted));}).response.on_hover_text("Recognized in the current process ancestry; not historical session ownership");
                    }else{ui.label(RichText::new("Not identified in current ancestry").size(12.0).color(p.muted));}
                    let copied=self.was_copied("command");
                    let copy_command = section_header(ui,"Command",Some(copied),p);
                    #[cfg(test)] { self.probe.copy_command = copy_command.as_ref().map(|r| r.rect); }
                    if copy_command.is_some_and(|r|r.clicked()) {self.copy(ctx,"command",entry.command_display());}
                    let command=entry.command_display();
                    let abbreviated=abbreviate(&command,180);
                    egui::Frame::new().fill(p.background).corner_radius(8).inner_margin(10).show(ui,|ui| {
                        ui.add(egui::Label::new(RichText::new(if self.full_command{&command}else{&abbreviated}).monospace().color(p.text)).wrap().selectable(true));
                    });
                    if abbreviated!=command && ui.small_button(if self.full_command{"Show less"}else{"Show full command"}).clicked(){self.full_command = !self.full_command;}
                    ui.add_space(14.0);
                    egui::CollapsingHeader::new("Executable and ancestry").id_salt("advanced_details").show(ui,|ui| {
                        field(ui,"Executable",entry.identity.executable.as_deref().unwrap_or("Unknown"),p);
                        field(ui,"Parent chain",&entry.ancestors.iter().map(|a|format!("{} ({})",a.name,a.pid)).collect::<Vec<_>>().join("\n"),p);
                        field(ui,"Start time (Unix seconds)",&entry.identity.started.to_string(),p);
                    });
                    ui.add_space(18.0);ui.separator();ui.add_space(6.0);
                    ui.label(RichText::new("Stops this PID only. Children may remain; a supervisor may restart it.").size(11.5).color(p.muted));
                });
            });
    }
    fn process_list(
        &mut self,
        ctx: &egui::Context,
        entries: &[&Entry],
        counts: &std::collections::BTreeMap<&str, usize>,
        inline_views: bool,
        keyboard_target: Option<usize>,
    ) {
        let p = self.palette;
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.background)
                    .inner_margin(egui::Margin::symmetric(20, 20)),
            )
            .show(ctx, |ui| {
                let copy_space = if entries.iter().any(|entry| !entry.listeners.is_empty()) {
                    COPY_PID_WIDTH + ui.spacing().item_spacing.x
                } else {
                    0.0
                };
                let (title, subtitle) = match self.scope {
                    Scope::Development => ("Development", "Servers, agents and development tools"),
                    Scope::Listeners => {
                        ("TCP listeners", "Processes holding a listening TCP socket")
                    }
                    Scope::All => ("All processes", "Every process owned by your user"),
                };
                if inline_views {
                    ui.horizontal(|ui| {
                        for (scope, label, key, _) in views() {
                            let text = if scope == Scope::All { "All" } else { label };
                            let response = ui.selectable_value(
                                &mut self.scope,
                                scope,
                                format!("{text} {}", counts.get(key).copied().unwrap_or(0)),
                            );
                            #[cfg(test)]
                            {
                                self.probe.views.insert(scope_key(scope), response.rect);
                            }
                            if response.changed() {
                                self.list_scroll = 0.0;
                            }
                        }
                    });
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(format!(
                            "{} matching processes · listening first",
                            entries.len()
                        ))
                        .size(11.5)
                        .color(p.muted),
                    );
                    ui.add_space(10.0);
                } else {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(title).size(22.0).strong());
                        badge(ui, &entries.len().to_string(), p.raised, p.muted);
                    });
                    ui.label(RichText::new(subtitle).size(12.0).color(p.muted));
                    ui.add_space(18.0);
                }
                if !entries.is_empty() || self.snapshot.is_none() {
                    let (columns, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 20.0),
                        egui::Sense::hover(),
                    );
                    paint_text(
                        ui,
                        columns.left_top() + egui::vec2(12.0, 0.0),
                        columns.width() - 100.0,
                        RichText::new("Process / working folder")
                            .size(11.0)
                            .color(p.muted),
                    );
                    ui.painter().text(
                        columns.right_top() + egui::vec2(-12.0 - copy_space, 0.0),
                        egui::Align2::RIGHT_TOP,
                        "Uptime",
                        egui::FontId::proportional(11.0),
                        p.muted,
                    );
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);
                }
                if self.snapshot.is_none() {
                    skeleton(ui, p);
                } else if entries.is_empty() {
                    ui.add_space(32.0);
                    let (r, _) =
                        ui.allocate_exact_size(egui::vec2(40.0, 40.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 10, p.raised);
                    draw_icon(
                        ui.painter(),
                        Icon::Search,
                        r.min + egui::vec2(11.0, 11.0),
                        18.0,
                        p.muted,
                    );
                    ui.add_space(12.0);
                    ui.label(RichText::new("No matching processes").size(18.0).strong());
                    if !self.port_empty_state(ui) {
                        ui.label(
                            RichText::new("Try a different search, or browse Listening or All.")
                                .color(p.muted),
                        );
                        if !self.query.is_empty() && ui.button("Clear search").clicked() {
                            self.query.clear();
                        }
                    }
                }
                let mut scroll = egui::ScrollArea::vertical()
                    .id_salt("process_scroll")
                    .auto_shrink([false, false]);
                let row_height = 86.0;
                if let Some(index) = keyboard_target {
                    let top = index as f32 * (row_height + ui.spacing().item_spacing.y);
                    let bottom = top + row_height;
                    let visible = ui.available_height();
                    let offset = if top < self.list_scroll {
                        top
                    } else if bottom > self.list_scroll + visible {
                        (bottom - visible).max(0.0)
                    } else {
                        self.list_scroll
                    };
                    scroll = scroll.vertical_scroll_offset(offset);
                }
                let output = scroll.show_rows(ui, row_height, entries.len(), |ui, range| {
                    for entry in &entries[range] {
                        let response = ui
                            .scope_builder(
                                egui::UiBuilder::new().id((entry.pid(), entry.identity.started)),
                                |ui| {
                                    ui.horizontal(|ui| {
                                        let response = ui.add_sized(
                                            [ui.available_width() - copy_space, row_height],
                                            egui::Button::new("").frame(false),
                                        );
                                        if keyboard_target
                                            .and_then(|i| entries.get(i))
                                            .is_some_and(|p| p.pid() == entry.pid())
                                        {
                                            response.request_focus();
                                        }
                                        if response.has_focus() {
                                            ui.memory_mut(|memory| {
                                                memory.set_focus_lock_filter(
                                                    response.id,
                                                    egui::EventFilter {
                                                        vertical_arrows: true,
                                                        ..Default::default()
                                                    },
                                                )
                                            });
                                        }
                                        let selected = self.selected == Some(entry.pid());
                                        paint_process(
                                            ui,
                                            response.rect,
                                            entry,
                                            selected,
                                            response.hovered(),
                                            response.has_focus(),
                                            p,
                                        );
                                        response.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::Button,
                                                true,
                                                format!(
                                                    "{}, PID {}, {}, {}",
                                                    entry.name,
                                                    entry.pid(),
                                                    entry.folder(),
                                                    entry.ports_display()
                                                ),
                                            )
                                        });
                                        if !entry.listeners.is_empty() {
                                            self.copy_pid_button(ui, entry, None);
                                        }
                                        response
                                    })
                                    .inner
                                },
                            )
                            .inner;
                        #[cfg(test)]
                        {
                            self.probe.rows.insert(entry.pid(), response.rect);
                            self.probe.row_ids.insert(entry.pid(), response.id);
                        }
                        if response.clicked() {
                            self.choose(entry.pid());
                        }
                    }
                });
                self.list_scroll = output.state.offset.y;
            });
    }
    fn confirmation(&mut self, ctx: &egui::Context) {
        let Some((entry, force)) = self.pending.clone() else {
            return;
        };
        let p = self.palette;
        let mut confirm = false;
        let mut cancel = false;
        let modal = egui::Modal::new(egui::Id::new("stop_confirmation")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.spacing_mut().item_spacing.y = 12.0;
            ui.label(
                RichText::new(if force {
                    "Force stop this process?"
                } else {
                    "Stop this process?"
                })
                .size(21.0)
                .strong(),
            );
            ui.label(RichText::new(format!("{} · PID {}", entry.name, entry.pid())).strong());
            egui::Frame::new()
                .fill(p.background)
                .corner_radius(7)
                .inner_margin(10)
                .show(ui, |ui| {
                    ui.add(egui::Label::new(entry.folder()).wrap());
                });
            ui.label(if force {
                "SIGKILL ends the process immediately. Unsaved work may be lost."
            } else {
                "SIGTERM asks this process to exit. Force stop is never automatic."
            });
            ui.label(
                RichText::new("The process identity will be checked again before stopping.")
                    .size(12.0)
                    .color(p.muted),
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let response = ui.add(egui::Button::new("Cancel").min_size(egui::vec2(80.0, 34.0)));
                cancel = response.clicked();
                #[cfg(test)]
                {
                    self.probe.cancel = Some(response.rect);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    confirm = ui
                        .add_enabled(
                            !self.busy,
                            egui::Button::new(
                                RichText::new(if force { "Force stop" } else { "Stop process" })
                                    .color(p.danger),
                            )
                            .fill(p.danger_bg)
                            .stroke(Stroke::NONE)
                            .min_size(egui::vec2(116.0, 34.0)),
                        )
                        .clicked();
                });
            });
        });
        if confirm {
            self.pending = None;
            self.stop(entry, force, ctx);
        } else if cancel || modal.should_close() {
            self.pending = None;
        }
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.ui(ctx);
    }
}
fn runtime_label(runtime: Runtime) -> &'static str {
    match runtime {
        Runtime::Node => "Node.js",
        Runtime::Bun => "Bun",
        Runtime::Deno => "Deno",
        Runtime::Python => "Python",
        Runtime::Php => "PHP",
        Runtime::Ruby => "Ruby",
        Runtime::Java => "Java",
        Runtime::Dotnet => ".NET",
        Runtime::Go => "Go",
        Runtime::Rust => "Rust",
        Runtime::Unknown => "Unknown / custom",
    }
}
fn compact_folder(path: &str) -> String {
    if let Some(home) = std::env::var_os("HOME") {
        let home = home.to_string_lossy();
        if let Some(rest) = path.strip_prefix(home.as_ref())
            && (rest.is_empty() || rest.starts_with('/'))
        {
            return format!("~{rest}");
        }
    }
    path.into()
}
fn process_path(snapshot: &Snapshot, members: &[u32], root: u32, pid: u32) -> Vec<u32> {
    let mut path = vec![pid];
    let mut at = pid;
    let mut seen = BTreeSet::new();
    while at != root && seen.insert(at) {
        let Some(parent) = snapshot
            .processes
            .iter()
            .find(|e| e.pid() == at)
            .and_then(|e| e.parent)
            .filter(|p| members.contains(p))
        else {
            break;
        };
        path.push(parent);
        at = parent;
    }
    path.reverse();
    path
}
fn views() -> [(Scope, &'static str, &'static str, Icon); 3] {
    [
        (
            Scope::Development,
            "Development",
            "development",
            Icon::Terminal,
        ),
        (Scope::Listeners, "Listening", "listeners", Icon::Globe),
        (Scope::All, "All processes", "processes", Icon::Layers),
    ]
}
#[cfg(test)]
fn scope_key(scope: Scope) -> u8 {
    match scope {
        Scope::Development => 0,
        Scope::Listeners => 1,
        Scope::All => 2,
    }
}
fn ordered<'a>(snapshot: &'a Snapshot, scope: Scope, query: &str) -> Vec<&'a Entry> {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let project = |entry: &&Entry| {
        entry
            .cwd
            .as_deref()
            .is_some_and(|folder| folder != "/" && home.as_deref() != Some(Path::new(folder)))
    };
    let mut entries = snapshot.filtered(scope, query, None);
    entries.sort_by(|a, b| {
        a.listeners
            .is_empty()
            .cmp(&b.listeners.is_empty())
            .then_with(|| project(b).cmp(&project(a)))
            .then_with(|| a.folder().cmp(b.folder()))
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.pid().cmp(&b.pid()))
    });
    entries
}
fn project_title(entry: &Entry) -> String {
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    entry
        .cwd
        .as_deref()
        .filter(|folder| home.as_deref() != Some(Path::new(folder)))
        .and_then(|s| Path::new(s).file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| entry.name.clone())
}
fn folder_label(entry: &Entry) -> String {
    if let (Some(folder), Some(home)) = (&entry.cwd, std::env::var_os("HOME"))
        && let Ok(relative) = Path::new(folder).strip_prefix(Path::new(&home))
    {
        return if relative.as_os_str().is_empty() {
            "~".into()
        } else {
            format!("~/{}", relative.display())
        };
    }
    entry.folder().to_owned()
}
fn age(seconds: u64) -> String {
    if seconds < 60 {
        format!("{seconds}s")
    } else if seconds < 3600 {
        format!("{}m", seconds / 60)
    } else if seconds < 86400 {
        format!("{}h {}m", seconds / 3600, (seconds % 3600) / 60)
    } else {
        format!("{}d {}h", seconds / 86400, (seconds % 86400) / 3600)
    }
}
fn abbreviate(text: &str, max: usize) -> String {
    use unicode_segmentation::UnicodeSegmentation;
    let mut graphemes = text.graphemes(true);
    let prefix = graphemes.by_ref().take(max).collect::<String>();
    if graphemes.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}
fn paint_text(ui: &egui::Ui, pos: egui::Pos2, width: f32, text: RichText) {
    let galley = egui::WidgetText::from(text).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        width.max(1.0),
        egui::TextStyle::Body,
    );
    ui.painter().galley(pos, galley, ui.visuals().text_color());
}
fn paint_process(
    ui: &egui::Ui,
    rect: egui::Rect,
    entry: &Entry,
    selected: bool,
    hovered: bool,
    focused: bool,
    p: Palette,
) {
    if selected || hovered {
        ui.painter()
            .rect_filled(rect, 8, if selected { p.selected } else { p.panel });
    }
    if focused {
        ui.painter().rect_stroke(
            rect,
            8,
            Stroke::new(1.0_f32, p.accent),
            egui::StrokeKind::Inside,
        );
    }
    let tile = egui::Rect::from_min_size(rect.min + egui::vec2(12.0, 15.0), egui::vec2(30.0, 30.0));
    ui.painter()
        .rect_filled(tile, 8, if selected { p.background } else { p.raised });
    draw_icon(
        ui.painter(),
        if entry.listeners.is_empty() {
            Icon::Terminal
        } else {
            Icon::Globe
        },
        tile.min + egui::vec2(7.0, 7.0),
        16.0,
        if selected { p.accent } else { p.muted },
    );
    let left = rect.left() + 54.0;
    let available = (rect.width() - 54.0 - 88.0).max(30.0);
    paint_text(
        ui,
        egui::pos2(left, rect.top() + 12.0),
        available,
        RichText::new(project_title(entry))
            .size(14.0)
            .strong()
            .color(p.text),
    );
    ui.painter().text(
        egui::pos2(rect.right() - 12.0, rect.top() + 14.0),
        egui::Align2::RIGHT_TOP,
        age(entry.age_seconds),
        egui::FontId::proportional(11.5),
        p.muted,
    );
    paint_text(
        ui,
        egui::pos2(left, rect.top() + 33.0),
        rect.right() - left - 12.0,
        RichText::new(folder_label(entry)).size(11.5).color(p.muted),
    );
    let meta = format!("{} · PID {}", entry.name, entry.pid());
    paint_text(
        ui,
        egui::pos2(left, rect.top() + 56.0),
        (rect.width() - 54.0) * 0.46,
        RichText::new(meta).size(11.0).color(p.muted),
    );
    let mut right = rect.right() - 12.0;
    let ports: std::collections::BTreeSet<_> = entry.listeners.iter().map(|l| l.port).collect();
    if let Some(port) = ports.first() {
        let value = if ports.len() > 1 {
            format!(":{port} +{}", ports.len() - 1)
        } else {
            format!(":{port}")
        };
        let width = paint_badge(
            ui,
            egui::pos2(right, rect.top() + 53.0),
            &value,
            p.green_bg,
            p.green,
            true,
        );
        right -= width + 6.0;
    }
    if let Some(agent) = &entry.agent {
        let value = format!("via {agent}");
        let estimated = value.chars().count() as f32 * 5.6 + 14.0;
        if right - estimated > left + (rect.width() - 54.0) * 0.46 + 6.0 {
            paint_badge(
                ui,
                egui::pos2(right, rect.top() + 53.0),
                &value,
                p.raised,
                p.muted,
                true,
            );
        }
    }
    if !selected {
        ui.painter().line_segment(
            [
                egui::pos2(rect.left() + 54.0, rect.bottom() - 1.0),
                egui::pos2(rect.right() - 12.0, rect.bottom() - 1.0),
            ],
            Stroke::new(0.5_f32, p.line),
        );
    }
}
fn paint_badge(
    ui: &egui::Ui,
    pos: egui::Pos2,
    text: &str,
    bg: Color32,
    fg: Color32,
    right: bool,
) -> f32 {
    let galley = egui::WidgetText::from(RichText::new(text).size(10.5).color(fg)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        200.0,
        egui::TextStyle::Body,
    );
    let size = galley.size() + egui::vec2(12.0, 6.0);
    let start = if right {
        pos - egui::vec2(size.x, 0.0)
    } else {
        pos
    };
    ui.painter()
        .rect_filled(egui::Rect::from_min_size(start, size), 5, bg);
    ui.painter()
        .galley(start + egui::vec2(6.0, 3.0), galley, fg);
    size.x
}
fn badge(ui: &mut egui::Ui, text: &str, bg: Color32, fg: Color32) {
    let galley = egui::WidgetText::from(RichText::new(text).size(11.5).color(fg)).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        ui.available_width(),
        egui::TextStyle::Body,
    );
    let (rect, _) =
        ui.allocate_exact_size(galley.size() + egui::vec2(14.0, 7.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 6, bg);
    ui.painter()
        .galley(rect.min + egui::vec2(7.0, 3.5), galley, fg);
}
fn section_header(
    ui: &mut egui::Ui,
    label: &str,
    copy: Option<bool>,
    p: Palette,
) -> Option<egui::Response> {
    ui.add_space(16.0);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 23.0), egui::Sense::hover());
    paint_text(
        ui,
        rect.min + egui::vec2(0.0, 3.0),
        rect.width() - 32.0,
        RichText::new(label).size(12.0).strong().color(p.text),
    );
    copy.map(|copied| {
        icon_button(
            ui,
            egui::Rect::from_center_size(
                rect.right_center() - egui::vec2(12.0, 0.0),
                egui::vec2(24.0, 24.0),
            ),
            if copied { Icon::Check } else { Icon::Copy },
            if copied { "Copied" } else { "Copy" },
            true,
            false,
            p,
        )
    })
}
fn property(ui: &mut egui::Ui, label: &str, value: &str, p: Palette) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        ui.label(RichText::new(label).size(11.0).color(p.muted));
        ui.label(RichText::new(value).size(13.0).color(p.text));
    });
}
fn field(ui: &mut egui::Ui, label: &str, value: &str, p: Palette) {
    ui.add_space(10.0);
    ui.label(RichText::new(label).size(11.5).color(p.muted));
    ui.add(
        egui::Label::new(if value.is_empty() { "Unknown" } else { value })
            .wrap()
            .selectable(true),
    );
}
#[derive(Clone, Copy)]
enum Icon {
    Folder,
    Terminal,
    Globe,
    Layers,
    Search,
    Refresh,
    Copy,
    Close,
    Check,
}
fn icon_button(
    ui: &mut egui::Ui,
    rect: egui::Rect,
    icon: Icon,
    label: &str,
    enabled: bool,
    frame: bool,
    p: Palette,
) -> egui::Response {
    let response = ui
        .add_enabled_ui(enabled, |ui| {
            ui.put(rect, egui::Button::new("").frame(frame))
        })
        .inner
        .on_hover_text(label);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    draw_icon(
        ui.painter(),
        icon,
        rect.center() - egui::vec2(7.0, 7.0),
        14.0,
        if enabled { p.muted } else { p.line },
    );
    response
}
fn draw_icon(painter: &egui::Painter, icon: Icon, pos: egui::Pos2, size: f32, color: Color32) {
    let point = |x: f32, y: f32| pos + egui::vec2(x * size, y * size);
    let stroke = Stroke::new(1.4_f32, color);
    let line = |points: &[(f32, f32)]| {
        painter.add(egui::Shape::line(
            points.iter().map(|&(x, y)| point(x, y)).collect(),
            stroke,
        ))
    };
    match icon {
        Icon::Folder => {
            let points = vec![
                point(0.08, 0.24),
                point(0.40, 0.24),
                point(0.50, 0.36),
                point(0.92, 0.36),
                point(0.92, 0.82),
                point(0.08, 0.82),
            ];
            painter.add(egui::Shape::closed_line(points, stroke));
        }
        Icon::Terminal => {
            painter.rect_stroke(
                egui::Rect::from_min_max(point(0.05, 0.12), point(0.95, 0.88)),
                3,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[(0.22, 0.34), (0.38, 0.50), (0.22, 0.66)]);
            line(&[(0.52, 0.65), (0.76, 0.65)]);
        }
        Icon::Globe => {
            painter.circle_stroke(point(0.5, 0.5), size * 0.43, stroke);
            line(&[(0.08, 0.5), (0.92, 0.5)]);
            let points = (0..=20)
                .map(|i| {
                    let t = i as f32 * std::f32::consts::TAU / 20.0;
                    point(0.5 + 0.20 * t.cos(), 0.5 + 0.43 * t.sin())
                })
                .collect();
            painter.add(egui::Shape::line(points, stroke));
        }
        Icon::Layers => {
            line(&[
                (0.5, 0.10),
                (0.95, 0.33),
                (0.5, 0.57),
                (0.05, 0.33),
                (0.5, 0.10),
            ]);
            line(&[(0.05, 0.55), (0.5, 0.79), (0.95, 0.55)]);
            line(&[(0.05, 0.74), (0.5, 0.97), (0.95, 0.74)]);
        }
        Icon::Search => {
            painter.circle_stroke(point(0.42, 0.42), size * 0.29, stroke);
            line(&[(0.65, 0.65), (0.95, 0.95)]);
        }
        Icon::Refresh => {
            let points = (0..=24)
                .map(|i| {
                    let t = 0.25 + i as f32 * 5.1 / 24.0;
                    point(0.5 + 0.37 * t.cos(), 0.5 + 0.37 * t.sin())
                })
                .collect();
            painter.add(egui::Shape::line(points, stroke));
            line(&[(0.70, 0.08), (0.77, 0.31), (0.54, 0.34)]);
        }
        Icon::Copy => {
            painter.rect_stroke(
                egui::Rect::from_min_max(point(0.29, 0.29), point(0.91, 0.94)),
                2,
                stroke,
                egui::StrokeKind::Inside,
            );
            line(&[
                (0.68, 0.16),
                (0.68, 0.08),
                (0.08, 0.08),
                (0.08, 0.68),
                (0.18, 0.68),
            ]);
        }
        Icon::Close => {
            line(&[(0.20, 0.20), (0.80, 0.80)]);
            line(&[(0.20, 0.80), (0.80, 0.20)]);
        }
        Icon::Check => {
            line(&[(0.12, 0.52), (0.40, 0.80), (0.90, 0.18)]);
        }
    }
}
fn draw_mark(painter: &egui::Painter, pos: egui::Pos2, size: f32, color: Color32) {
    for (index, width) in [0.68, 0.43, 0.68].iter().enumerate() {
        let y = pos.y + 4.0 + index as f32 * size * 0.31;
        let end = pos.x + width * size;
        painter.line_segment(
            [egui::pos2(pos.x, y), egui::pos2(end - 3.0, y)],
            Stroke::new(1.8_f32, color),
        );
        painter.circle_stroke(egui::pos2(end + 1.0, y), 2.6, Stroke::new(1.5_f32, color));
    }
}
fn skeleton(ui: &mut egui::Ui, p: Palette) {
    for _ in 0..4 {
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 86.0), egui::Sense::hover());
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min + egui::vec2(12.0, 15.0), egui::vec2(30.0, 30.0)),
            8,
            p.raised,
        );
        for (y, width) in [(15.0, 0.42), (38.0, 0.68), (61.0, 0.30)] {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(
                    rect.min + egui::vec2(54.0, y),
                    egui::vec2((rect.width() - 70.0) * width, 7.0),
                ),
                3,
                p.raised,
            );
        }
    }
}
#[cfg(test)]
#[derive(Default)]
struct Probe {
    matching: Vec<u32>,
    buttons: std::collections::BTreeMap<&'static str, egui::Rect>,
    runtime: Option<egui::Rect>,
    port: Option<egui::Rect>,
    clear_port: Option<egui::Rect>,
    empty_clear_port: Option<egui::Rect>,
    disclosures: std::collections::BTreeMap<u32, egui::Rect>,
    service_ids: std::collections::BTreeMap<u32, egui::Id>,
    service_checks: std::collections::BTreeMap<u32, egui::Rect>,
    service_rows: std::collections::BTreeMap<u32, egui::Rect>,
    project_select: Option<egui::Rect>,
    bulk_review: Option<egui::Rect>,
    bulk_cancel: Option<egui::Rect>,
    copy_folder: Option<egui::Rect>,
    copy_command: Option<egui::Rect>,
    copy_pids: std::collections::BTreeMap<(Option<u32>, u32), (egui::Rect, egui::Id)>,
    search: Option<egui::Rect>,
    clear: Option<egui::Rect>,
    rows: std::collections::BTreeMap<u32, egui::Rect>,
    row_ids: std::collections::BTreeMap<u32, egui::Id>,
    stop: Option<egui::Rect>,
    force: Option<egui::Rect>,
    cancel: Option<egui::Rect>,
    views: std::collections::BTreeMap<u8, egui::Rect>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use noshitsherlock::{Ancestor, Identity, ports::Listener};
    #[test]
    fn only_filters_survive_relaunch() {
        use std::fs;
        let dir = std::env::temp_dir().join(format!("sherlock-filters-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join("filters.json");
        let launch = || App::session(&egui::Context::default(), Some(path.clone()));
        let mut app = launch();
        assert!(app.grouped && app.current_filters() == Filters::default());
        app.grouped = false;
        app.scope = Scope::Listeners;
        app.runtime = Some(Runtime::Node);
        app.purpose = Some(Purpose::Server);
        app.query = "private".into();
        app.port_input = "5173".into();
        app.selected = Some(42);
        app.selected_services.insert("service".into());
        app.bulk_force = true;
        app.current_filters().save(&path).unwrap();
        let record: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            record,
            serde_json::json!({"version":1,"scope":"listeners","runtime":"node","purpose":"server"})
        );
        let next = launch();
        assert!(next.grouped && next.current_filters() == app.current_filters());
        assert!(next.query.is_empty() && next.port_input.is_empty());
        assert!(next.selected.is_none() && next.selected_services.is_empty());
        assert!(next.pending.is_none() && next.bulk_pending.is_none() && !next.bulk_force);
        assert!(next.stopping_pid.is_none() && !next.busy);
        app.reset_filters();
        assert_eq!(app.query, "private");
        assert_eq!(app.port_input, "5173");
        app.current_filters().save(&path).unwrap();
        assert!(launch().current_filters() == Filters::default());

        for bad in ["{", r#"{"version":2,"scope":"all"}"#] {
            fs::write(&path, bad).unwrap();
            assert!(launch().current_filters() == Filters::default());
        }
        fs::write(
            &path,
            r#"{"version":1,"scope":"all","runtime":"invalid","purpose":12}"#,
        )
        .unwrap();
        app.scope = Scope::All;
        assert!(launch().current_filters() == app.current_filters());
        assert!(app.current_filters().save(&path.join("child")).is_err());
        assert!(app.scope == Scope::All);
        fs::remove_dir_all(dir).unwrap();
    }

    fn fixture() -> (App, egui::Context) {
        let ctx = egui::Context::default();
        let palette = setup(&ctx);
        let (tx, rx) = mpsc::channel();
        let entry = |pid, folder: &str, listener| Entry {
            identity: Identity {
                pid,
                started: 100,
                executable: Some("/test/node".into()),
                command: vec!["node".into(), "--message".into(), "hello world 👩‍💻".into()],
                uid: Some(501),
            },
            name: "node".into(),
            cwd: Some(folder.into()),
            parent: Some(50),
            ancestors: vec![Ancestor {
                pid: 50,
                name: "codex".into(),
            }],
            agent: Some("Codex".into()),
            listeners: if listener {
                vec![Listener {
                    address: "127.0.0.1:5173".into(),
                    port: 5173,
                }]
            } else {
                vec![]
            },
            development: true,
            memory_bytes: 10485760,
            age_seconds: 95,
        };
        let app = App {
            preference_path: None,
            snapshot: Some(Arc::new(Snapshot {
                processes: vec![
                    entry(991101, "/workspace/café-web", true),
                    entry(991102, "/workspace/worker", false),
                ],
                warnings: vec![],
                scanned_at: 200,
            })),
            inventory: None,
            grouped: false,
            runtime: None,
            purpose: None,
            selected_services: BTreeSet::new(),
            bulk_pending: None,
            bulk_results: None,
            bulk_force: false,
            query: String::new(),
            port_input: String::new(),
            scope: Scope::Development,
            selected: Some(991101),
            pending: None,
            status: None,
            busy: false,
            stopping_pid: None,
            auto_refresh: false,
            last_scan: Instant::now(),
            tx,
            rx,
            palette,
            copied: None,
            copied_pid: None,
            full_command: false,
            list_scroll: 0.0,
            search_active: false,
            probe: Probe::default(),
        };
        (app, ctx)
    }
    fn frame(app: &mut App, ctx: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
        frame_at_size(app, ctx, events, [1120.0, 740.0])
    }
    fn frame_at_size(
        app: &mut App,
        ctx: &egui::Context,
        events: Vec<egui::Event>,
        size: [f32; 2],
    ) -> egui::FullOutput {
        let modifiers = events
            .iter()
            .find_map(|event| match event {
                egui::Event::Key { modifiers, .. } => Some(*modifiers),
                _ => None,
            })
            .unwrap_or_default();
        ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(size[0], size[1]),
                )),
                events,
                modifiers,
                focused: true,
                ..Default::default()
            },
            |ctx| app.ui(ctx),
        )
    }
    fn warm(app: &mut App, ctx: &egui::Context) {
        let _ = frame(app, ctx, vec![]);
        let _ = frame(app, ctx, vec![]);
    }
    fn click(app: &mut App, ctx: &egui::Context, rect: egui::Rect) -> egui::FullOutput {
        click_at_size(app, ctx, rect, [1120.0, 740.0])
    }
    fn click_at_size(
        app: &mut App,
        ctx: &egui::Context,
        rect: egui::Rect,
        size: [f32; 2],
    ) -> egui::FullOutput {
        let pos = rect.center();
        let _ = frame_at_size(
            app,
            ctx,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            size,
        );
        frame_at_size(
            app,
            ctx,
            vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            size,
        )
    }
    fn key(key: egui::Key, modifiers: egui::Modifiers) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }
    fn text_positions(output: &egui::FullOutput, needle: &str) -> Vec<egui::Pos2> {
        fn visit(shape: &egui::Shape, needle: &str, result: &mut Vec<egui::Pos2>) {
            match shape {
                egui::Shape::Text(t) if t.galley.job.text == needle => result.push(t.pos),
                egui::Shape::Vec(shapes) => {
                    for s in shapes {
                        visit(s, needle, result);
                    }
                }
                _ => {}
            }
        }
        let mut result = Vec::new();
        for shape in &output.shapes {
            visit(&shape.shape, needle, &mut result);
        }
        result
    }
    #[test]
    fn row_titles_align_with_folders_and_pointer_keyboard_selection_work() {
        let (mut app, ctx) = fixture();
        warm(&mut app, &ctx);
        let output = frame(&mut app, &ctx, vec![]);
        let title = text_positions(&output, "café-web");
        let folder = text_positions(&output, "/workspace/café-web");
        assert!(
            title
                .iter()
                .any(|t| folder.iter().any(|f| (t.x - f.x).abs() < 1.0)),
            "list title and folder must share one left scanning edge"
        );
        let row = app.probe.rows[&991102];
        let _ = click(&mut app, &ctx, row);
        assert_eq!(app.selected, Some(991102));
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowUp, egui::Modifiers::NONE)],
        );
        assert_eq!(app.selected, Some(991101));
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.selected, Some(991102));
        let first = app.probe.rows[&991101];
        let _ = click(&mut app, &ctx, first);
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(
            ctx.memory(|m| m.focused()),
            Some(app.probe.row_ids[&991102]),
            "keyboard focus follows the highlighted row"
        );
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(
            app.selected,
            Some(991102),
            "Enter must act on the keyboard-highlighted row"
        );
    }
    #[test]
    fn search_focus_empty_state_and_escape_recovery_work() {
        let (mut app, ctx) = fixture();
        warm(&mut app, &ctx);
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::F, egui::Modifiers::COMMAND)],
        );
        let output = frame(
            &mut app,
            &ctx,
            vec![egui::Event::Text("no-such-project-界".into())],
        );
        assert_eq!(app.query, "no-such-project-界");
        assert!(!text_positions(&output, "No matching processes").is_empty());
        assert_eq!(app.selected, None);
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.query.is_empty());
        let _ = frame(&mut app, &ctx, vec![egui::Event::Text("worker".into())]);
        assert_eq!(app.query, "worker", "Escape keeps search ready for input");
        let clear = app.probe.clear.expect("clear control");
        let _ = click(&mut app, &ctx, clear);
        assert!(app.query.is_empty());
    }
    #[test]
    fn stop_and_force_are_modal_and_cancel_without_dispatching_a_signal() {
        let (mut app, ctx) = fixture();
        warm(&mut app, &ctx);
        let stop = app.probe.stop.unwrap();
        let _ = click(&mut app, &ctx, stop);
        assert!(matches!(app.pending, Some((_, false))));
        let _ = frame(&mut app, &ctx, vec![]);
        let second = app.probe.rows[&991102];
        let backdrop = egui::Rect::from_center_size(
            egui::pos2(second.left() + 5.0, second.center().y),
            egui::vec2(2.0, 2.0),
        );
        let _ = click(&mut app, &ctx, backdrop);
        assert_eq!(app.selected, Some(991101), "a modal blocks underlying rows");
        assert!(app.pending.is_none(), "backdrop click cancels");
        warm(&mut app, &ctx);
        let stop = app.probe.stop.unwrap();
        let _ = click(&mut app, &ctx, stop);
        let _ = frame(&mut app, &ctx, vec![]);
        let cancel = app.probe.cancel.unwrap();
        let _ = click(&mut app, &ctx, cancel);
        assert!(app.pending.is_none(), "Cancel closes without dispatch");
        warm(&mut app, &ctx);
        let force = app.probe.force.unwrap();
        let output = click(&mut app, &ctx, force);
        assert!(matches!(app.pending, Some((_, true))));
        assert!(!text_positions(&output, "Force stop this process?").is_empty());
        let _ = frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.pending.is_none());
        assert!(!app.busy);
        assert!(app.stopping_pid.is_none());
        assert!(app.rx.try_recv().is_err());
    }
    #[test]
    fn copy_requests_complete_folder_and_abbreviated_command_values() {
        let (mut app, ctx) = fixture();
        Arc::make_mut(app.snapshot.as_mut().unwrap()).processes[0]
            .identity
            .command
            .push("long-👩‍💻-argument".repeat(40));
        warm(&mut app, &ctx);
        let folder = app.probe.copy_folder.expect("folder copy button");
        let output = click(&mut app, &ctx, folder);
        assert!(output.platform_output.commands.iter().any(|command|matches!(command,egui::OutputCommand::CopyText(text)if text=="/workspace/café-web")));
        assert!(app.was_copied("folder"));
        let expected = app.snapshot.as_ref().unwrap().processes[0].command_display();
        let command = app.probe.copy_command.expect("command copy button");
        let output = click(&mut app, &ctx, command);
        assert!(output.platform_output.commands.iter().any(
            |command| matches!(command,egui::OutputCommand::CopyText(text)if text == &expected)
        ));
        assert!(app.was_copied("command"));
    }
    #[test]
    fn grouped_project_selection_review_cancel_and_filters() {
        let (mut app, ctx) = fixture();
        Arc::make_mut(app.snapshot.as_mut().unwrap())
            .processes
            .retain(|e| !e.listeners.is_empty());
        app.inventory = Some(Arc::new(Inventory::build(app.snapshot.as_ref().unwrap())));
        app.grouped = true;
        warm(&mut app, &ctx);
        let select = app.probe.project_select.expect("project server selection");
        click(&mut app, &ctx, select);
        assert_eq!(app.selected_services.len(), 1);
        warm(&mut app, &ctx);
        let review = app.probe.bulk_review.expect("review action");
        click(&mut app, &ctx, review);
        let plan = app.bulk_pending.as_ref().expect("exact review modal");
        assert_eq!(
            plan.targets.iter().map(Entry::pid).collect::<Vec<_>>(),
            vec![991101]
        );
        warm(&mut app, &ctx);
        let cancel = app.probe.bulk_cancel.expect("bulk cancel");
        click(&mut app, &ctx, cancel);
        assert!(app.bulk_pending.is_none());
        assert!(!app.busy);
        assert!(app.rx.try_recv().is_err());
        app.runtime = Some(Runtime::Bun);
        let output = frame(&mut app, &ctx, vec![]);
        assert!(
            !text_positions(
                &output,
                "Try another runtime or purpose, or browse All processes."
            )
            .is_empty()
        );
        app.runtime = Some(Runtime::Node);
        app.purpose = Some(Purpose::Server);
        let output = frame(&mut app, &ctx, vec![]);
        assert!(
            text_positions(
                &output,
                "Try another runtime or purpose, or browse All processes."
            )
            .is_empty()
        );
        app.bulk_pending = Some(
            StopPlan::services(
                app.snapshot.as_ref().unwrap(),
                app.inventory.as_ref().unwrap(),
                &app.selected_services.iter().cloned().collect::<Vec<_>>(),
            )
            .unwrap(),
        );
        warm(&mut app, &ctx);
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.bulk_pending.is_none());
        assert!(!app.busy);
    }
    #[test]
    fn grouped_filtered_helper_remains_inspectable() {
        let (mut app, ctx) = fixture();
        let snapshot = Arc::make_mut(app.snapshot.as_mut().unwrap());
        snapshot.processes.retain(|e| !e.listeners.is_empty());
        let mut helper = snapshot.processes[0].clone();
        helper.identity.pid = 991103;
        helper.name = "helper".into();
        helper.identity.executable = Some("/test/helper".into());
        helper.identity.command = vec!["helper".into()];
        helper.listeners.clear();
        helper.development = false;
        helper.parent = Some(991101);
        snapshot.processes.push(helper);
        app.inventory = Some(Arc::new(Inventory::build(snapshot)));
        app.grouped = true;
        app.purpose = Some(Purpose::Server);
        app.choose(991103);
        warm(&mut app, &ctx);
        assert_eq!(app.selected, Some(991103));
        let output = frame(&mut app, &ctx, vec![]);
        assert!(!text_positions(&output, "helper · PID 991103").is_empty());
        app.runtime = Some(Runtime::Bun);
        warm(&mut app, &ctx);
        assert_eq!(app.selected, None);
    }
    #[test]
    fn service_summary_disclosure_helper_and_checkbox_have_separate_actions() {
        let (mut app, ctx) = fixture();
        let snapshot = Arc::make_mut(app.snapshot.as_mut().unwrap());
        let folder = snapshot.processes[0].cwd.clone();
        snapshot.processes[1].cwd = folder;
        snapshot.processes[1].parent = Some(991101);
        snapshot.processes[1].development = false;
        snapshot.processes[1].name = "helper".into();
        app.inventory = Some(Arc::new(Inventory::build(snapshot)));
        app.grouped = true;
        app.purpose = Some(Purpose::Server);
        app.selected = None;
        warm(&mut app, &ctx);
        let row = app.probe.service_rows[&991101];
        click(&mut app, &ctx, row);
        assert_eq!(app.selected, Some(991101));
        assert!(app.selected_services.is_empty());
        let check = app.probe.service_checks[&991101];
        click(&mut app, &ctx, check);
        assert_eq!(app.selected_services.len(), 1);
        assert_eq!(app.selected, Some(991101));
        let disclosure = app.probe.disclosures[&991101];
        click(&mut app, &ctx, disclosure);
        warm(&mut app, &ctx);
        let child = app.probe.service_rows[&991102];
        click(&mut app, &ctx, child);
        warm(&mut app, &ctx);
        assert_eq!(app.selected, Some(991102));
        assert_eq!(app.selected_services.len(), 1);
        assert!(app.pending.is_none());
        assert!(app.bulk_pending.is_none());
        assert!(app.rx.try_recv().is_err());
    }
    #[test]
    fn filter_popups_and_results_keep_arrows_out_of_process_navigation() {
        let (mut app, ctx) = fixture();
        warm(&mut app, &ctx);
        let runtime = app.probe.runtime.expect("runtime filter");
        click(&mut app, &ctx, runtime);
        assert!(egui::Popup::is_any_open(&ctx));
        let selected = app.selected;
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.selected, selected);
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        app.bulk_results = Some("exited · PID 123\nFixture outcome".into());
        warm(&mut app, &ctx);
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.selected, selected);
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Escape, egui::Modifiers::NONE)],
        );
        assert!(app.bulk_results.is_none());
    }

    #[test]
    fn service_focus_identity_survives_live_insertions() {
        let (mut app, ctx) = fixture();
        app.inventory = Some(Arc::new(Inventory::build(app.snapshot.as_ref().unwrap())));
        app.grouped = true;
        warm(&mut app, &ctx);
        let original = app.probe.service_ids[&991101];
        ctx.memory_mut(|m| m.request_focus(original));
        let snapshot = Arc::make_mut(app.snapshot.as_mut().unwrap());
        let mut earlier = snapshot.processes[0].clone();
        earlier.identity.pid = 991100;
        snapshot.processes.insert(0, earlier);
        app.inventory = Some(Arc::new(Inventory::build(snapshot)));
        warm(&mut app, &ctx);
        assert_eq!(app.probe.service_ids[&991101], original);
        assert!(ctx.memory(|m| m.has_focus(original)));
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
        );
        assert_eq!(app.selected, Some(991101));
    }
    #[test]
    fn initial_service_selection_respects_existing_search() {
        let (mut app, ctx) = fixture();
        let mut snapshot = (**app.snapshot.as_ref().unwrap()).clone();
        snapshot.processes[1].cwd = Some("/aaa-other-project".into());
        snapshot.processes[1].listeners = snapshot.processes[0].listeners.clone();
        app.snapshot = None;
        app.inventory = None;
        app.selected = None;
        app.grouped = true;
        app.query = "café-web".into();
        app.tx.send(Message::Snapshot(snapshot)).unwrap();
        warm(&mut app, &ctx);
        assert_eq!(app.selected, Some(991101));
        assert!(app.pending.is_none());
        assert!(app.bulk_pending.is_none());
    }

    const PORT_PROJECT: &str = "/workspace/café-web";

    fn port_fixture() -> (App, egui::Context) {
        let (mut app, ctx) = fixture();
        let snapshot = Arc::make_mut(app.snapshot.as_mut().unwrap());
        let template = snapshot.processes[0].clone();
        let process = |pid, name: &str, folder: &str, parent, ports: &[u16]| {
            let mut entry = template.clone();
            entry.identity.pid = pid;
            entry.identity.executable = Some(format!("/test/{name}"));
            entry.identity.command = vec![name.into()];
            entry.name = name.into();
            entry.cwd = Some(folder.into());
            entry.parent = parent;
            entry.development = name != "custom-server";
            entry.listeners = ports
                .iter()
                .map(|port| Listener {
                    address: format!("127.0.0.1:{port}"),
                    port: *port,
                })
                .collect();
            entry
        };
        snapshot.processes = vec![
            process(991101, "npm", PORT_PROJECT, None, &[]),
            process(
                991102,
                "custom-server",
                PORT_PROJECT,
                Some(991101),
                &[3000, 8080],
            ),
            process(991103, "helper", PORT_PROJECT, Some(991101), &[]),
            process(991104, "node", PORT_PROJECT, None, &[13000]),
            process(991105, "node", PORT_PROJECT, None, &[5173]),
            process(3000, "node", PORT_PROJECT, None, &[]),
            process(991106, "node", "/workspace/3000", None, &[]),
            process(991107, "node", PORT_PROJECT, None, &[]),
        ];
        snapshot
            .processes
            .last_mut()
            .unwrap()
            .identity
            .command
            .push("3000".into());
        app.inventory = Some(Arc::new(Inventory::build(snapshot)));
        (app, ctx)
    }

    fn assert_pid_copy(output: &egui::FullOutput, expected: &str) {
        let copied: Vec<_> = output
            .platform_output
            .commands
            .iter()
            .filter_map(|command| match command {
                egui::OutputCommand::CopyText(text) => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(copied, [expected]);
    }

    #[test]
    fn process_pid_copy_works_by_keyboard_and_feedback_follows_the_process_identity() {
        let (mut app, ctx) = port_fixture();
        let size = [820.0, 520.0];
        app.port_input = "3000".into();
        app.scope = Scope::All;
        frame_at_size(&mut app, &ctx, vec![], size);
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        assert_eq!(text_positions(&output, "Copy PID").len(), 1);
        let row = (None, 991102);
        let (copy, copy_id) = app.probe.copy_pids[&row];
        let row_id = app.probe.row_ids[&991102];
        assert!(!copy.intersects(app.probe.rows[&991102]));
        ctx.memory_mut(|m| m.request_focus(row_id));
        frame_at_size(
            &mut app,
            &ctx,
            vec![key(egui::Key::Tab, egui::Modifiers::NONE)],
            size,
        );
        assert_eq!(ctx.memory(|m| m.focused()), Some(copy_id));
        let output = frame_at_size(
            &mut app,
            &ctx,
            vec![key(egui::Key::Enter, egui::Modifiers::NONE)],
            size,
        );
        assert_pid_copy(&output, "991102");
        assert_eq!(app.selected, None);
        assert!(app.pending.is_none());
        assert!(app.bulk_pending.is_none());

        let mut refreshed = app.snapshot.as_deref().unwrap().clone();
        refreshed.processes[1].age_seconds += 1;
        let new_owner = &mut refreshed.processes[3];
        new_owner.listeners[0].port = 3000;
        new_owner.listeners[0].address = "127.0.0.1:3000".into();
        app.tx.send(Message::Snapshot(refreshed.clone())).unwrap();
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        let copied = text_positions(&output, "Copied");
        assert_eq!(copied.len(), 1);
        assert!(app.probe.copy_pids[&row].0.contains(copied[0]));
        assert_eq!(text_positions(&output, "Copy PID").len(), 1);

        refreshed.processes[1].identity.started += 1;
        app.tx.send(Message::Snapshot(refreshed)).unwrap();
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        assert!(text_positions(&output, "Copied").is_empty());
        let copy = app.probe.copy_pids[&row].0;
        assert_pid_copy(&click_at_size(&mut app, &ctx, copy, size), "991102");
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        assert_eq!(text_positions(&output, "Copied").len(), 1);
        app.copied_pid.as_mut().unwrap().1 -= COPY_FEEDBACK_DURATION;
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        assert!(text_positions(&output, "Copied").is_empty());
        assert_eq!(text_positions(&output, "Copy PID").len(), 2);
    }

    #[test]
    fn project_pid_copy_targets_the_matching_child_without_changing_row_actions() {
        let (mut app, ctx) = port_fixture();
        let size = [820.0, 520.0];
        app.grouped = true;
        app.scope = Scope::All;
        app.port_input = "3000".into();
        frame_at_size(&mut app, &ctx, vec![], size);
        frame_at_size(&mut app, &ctx, vec![], size);
        assert!(app.probe.copy_pids.is_empty());
        let check = app.probe.service_checks[&991101];
        click_at_size(&mut app, &ctx, check, size);
        frame_at_size(&mut app, &ctx, vec![], size);
        let disclosure = app.probe.disclosures[&991101];
        click_at_size(&mut app, &ctx, disclosure, size);
        frame_at_size(&mut app, &ctx, vec![], size);
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        assert_eq!(
            app.probe.copy_pids.keys().copied().collect::<Vec<_>>(),
            [(Some(991101), 991102)]
        );
        assert!(app.probe.service_rows.contains_key(&991103));
        let copy = app.probe.copy_pids[&(Some(991101), 991102)].0;
        assert!(!copy.intersects(app.probe.service_rows[&991102]));
        assert_eq!(text_positions(&output, "Copy PID").len(), 1);
        assert_pid_copy(&click_at_size(&mut app, &ctx, copy, size), "991102");
        let output = frame_at_size(&mut app, &ctx, vec![], size);
        assert_eq!(text_positions(&output, "Copied").len(), 1);
        assert_eq!(app.selected, Some(991101));
        assert_eq!(app.selected_services, BTreeSet::from(["991101:100".into()]));
        assert!(app.probe.service_rows.contains_key(&991102));
        assert!(app.pending.is_none());
        assert!(app.bulk_pending.is_none());
    }

    #[test]
    fn project_pid_copy_targets_the_service_root_when_it_matches() {
        let (mut app, ctx) = port_fixture();
        app.grouped = true;
        app.scope = Scope::All;
        app.port_input = "3000".into();
        let snapshot = Arc::make_mut(app.snapshot.as_mut().unwrap());
        snapshot.processes[0].listeners = snapshot.processes[1].listeners.clone();
        app.inventory = Some(Arc::new(Inventory::build(snapshot)));
        warm(&mut app, &ctx);
        assert_eq!(
            app.probe.copy_pids.keys().copied().collect::<Vec<_>>(),
            [(Some(991101), 991101)]
        );
        let copy = app.probe.copy_pids[&(Some(991101), 991101)].0;
        assert_pid_copy(&click(&mut app, &ctx, copy), "991101");
        let output = frame(&mut app, &ctx, vec![]);
        assert_eq!(text_positions(&output, "Copied").len(), 1);

        app.runtime = Some(Runtime::Unknown);
        warm(&mut app, &ctx);
        assert!(app.probe.service_rows.contains_key(&991101));
        assert!(app.probe.copy_pids.is_empty());
    }

    #[test]
    fn project_pid_copy_feedback_stays_on_the_activated_row_in_overlapping_services() {
        let (mut app, ctx) = port_fixture();
        app.grouped = true;
        app.scope = Scope::All;
        app.port_input = "3000".into();

        let snapshot = Arc::make_mut(app.snapshot.as_mut().unwrap());
        let parent_pid = 991108;
        let child_pid = 991102;
        // The lower-PID listener gets its own service before the parent branch is collected.
        snapshot.processes[0].identity.pid = parent_pid;
        snapshot.processes[0].listeners = vec![Listener {
            address: "127.0.0.2:3000".into(),
            port: 3000,
        }];
        snapshot.processes[1].parent = Some(parent_pid);
        snapshot.processes[2].parent = Some(parent_pid);
        app.inventory = Some(Arc::new(Inventory::build(snapshot)));

        warm(&mut app, &ctx);
        let disclosure = app.probe.disclosures[&parent_pid];
        click(&mut app, &ctx, disclosure);
        warm(&mut app, &ctx);
        let summary = (Some(child_pid), child_pid);
        let member = (Some(parent_pid), child_pid);
        assert_eq!(
            app.probe.copy_pids.keys().copied().collect::<Vec<_>>(),
            [summary, member, (Some(parent_pid), parent_pid)]
        );

        for row in [summary, member] {
            let copy = app.probe.copy_pids[&row].0;
            assert_pid_copy(&click(&mut app, &ctx, copy), "991102");
            let mut refreshed = app.snapshot.as_deref().unwrap().clone();
            refreshed.processes[1].age_seconds += 1;
            app.tx.send(Message::Snapshot(refreshed)).unwrap();
            let output = frame(&mut app, &ctx, vec![]);
            let copied = text_positions(&output, "Copied");
            assert_eq!(copied.len(), 1);
            assert!(app.probe.copy_pids[&row].0.contains(copied[0]));
            assert_eq!(text_positions(&output, "Copy PID").len(), 2);
        }

        app.copied_pid.as_mut().unwrap().1 -= COPY_FEEDBACK_DURATION;
        let output = frame(&mut app, &ctx, vec![]);
        assert!(text_positions(&output, "Copied").is_empty());
        assert_eq!(text_positions(&output, "Copy PID").len(), 3);
    }

    #[test]
    fn exact_port_keeps_only_socket_owners_satisfying_every_filter() {
        let (mut app, ctx) = port_fixture();
        app.port_input = " 3000 ".into();
        app.scope = Scope::All;
        warm(&mut app, &ctx);
        assert_eq!(app.probe.rows.keys().copied().collect::<Vec<_>>(), [991102]);
        assert!(
            app.probe.stop.is_none(),
            "the unrelated selection is hidden"
        );
        frame(
            &mut app,
            &ctx,
            vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
        );
        assert_eq!(app.selected, Some(991102));

        app.query = "/workspace/café-web".into();
        app.runtime = Some(Runtime::Unknown);
        app.purpose = Some(Purpose::Server);
        warm(&mut app, &ctx);
        assert_eq!(app.probe.rows.keys().copied().collect::<Vec<_>>(), [991102]);

        app.grouped = true;
        for query in ["/workspace/3000", "helper"] {
            app.query = query.into();
            warm(&mut app, &ctx);
            assert!(app.probe.service_rows.is_empty());
        }
        app.query = PORT_PROJECT.into();
        app.runtime = Some(Runtime::Node);
        warm(&mut app, &ctx);
        assert!(app.probe.service_rows.is_empty());
        app.runtime = Some(Runtime::Unknown);
        app.purpose = Some(Purpose::Watcher);
        warm(&mut app, &ctx);
        assert!(app.probe.service_rows.is_empty());
    }

    #[test]
    fn port_input_validates_paste_and_preserves_keyboard_editing() {
        for size in [[1120.0, 740.0], [820.0, 520.0]] {
            for grouped in [true, false] {
                let (mut app, ctx) = port_fixture();
                app.grouped = grouped;
                app.query = PORT_PROJECT.into();
                app.runtime = Some(Runtime::Unknown);
                app.purpose = Some(Purpose::Server);
                frame_at_size(&mut app, &ctx, vec![], size);
                frame_at_size(&mut app, &ctx, vec![], size);
                let input = app.probe.port.unwrap();
                assert!(
                    input.left() >= 0.0
                        && input.right() <= size[0]
                        && input.top() >= 0.0
                        && input.bottom() <= size[1],
                    "Port input {input:?} at {size:?} with Projects set to {grouped}"
                );
                let pos = input.center();
                for pressed in [true, false] {
                    frame_at_size(
                        &mut app,
                        &ctx,
                        vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                        size,
                    );
                }
                assert!(
                    ctx.memory(|memory| memory.has_focus(egui::Id::new(PORT_INPUT_ID))),
                    "clicking {input:?} at {size:?} with Projects set to {grouped} must focus Port"
                );
                for input in ["0", "65536", "-1", "1.5", "abc", "1", "65535", "   "] {
                    let output = frame_at_size(
                        &mut app,
                        &ctx,
                        vec![
                            key(egui::Key::A, egui::Modifiers::COMMAND),
                            egui::Event::Paste(input.into()),
                        ],
                        size,
                    );
                    assert_eq!(app.port_input, input);
                    assert_eq!(
                        !text_positions(&output, PORT_GUIDANCE).is_empty(),
                        !matches!(input, "1" | "65535" | "   ")
                    );
                    if input != "   " {
                        assert!(app.probe.rows.is_empty() && app.probe.service_rows.is_empty());
                    } else {
                        assert!(!app.probe.rows.is_empty() || !app.probe.service_rows.is_empty());
                    }
                }
                frame_at_size(
                    &mut app,
                    &ctx,
                    vec![
                        key(egui::Key::A, egui::Modifiers::COMMAND),
                        egui::Event::Text("30000".into()),
                        key(egui::Key::Backspace, egui::Modifiers::NONE),
                    ],
                    size,
                );
                assert_eq!(app.port_input, "3000");
                frame_at_size(
                    &mut app,
                    &ctx,
                    vec![key(egui::Key::ArrowDown, egui::Modifiers::NONE)],
                    size,
                );
                assert_eq!(app.selected, None);
                assert!(ctx.memory(|memory| memory.has_focus(egui::Id::new(PORT_INPUT_ID))));
                assert_eq!(app.query, PORT_PROJECT);
                assert_eq!(app.runtime, Some(Runtime::Unknown));
                assert_eq!(app.purpose, Some(Purpose::Server));
            }
        }
    }

    #[test]
    fn exact_port_empty_state_clears_independently_after_snapshot_changes() {
        for grouped in [true, false] {
            let (mut app, ctx) = port_fixture();
            app.grouped = grouped;
            app.port_input = "3000".into();
            app.query = PORT_PROJECT.into();
            app.purpose = Some(Purpose::Server);
            app.choose(991102);
            warm(&mut app, &ctx);
            assert!(app.probe.stop.is_some());
            let mut refreshed = (**app.snapshot.as_ref().unwrap()).clone();
            refreshed.processes[1]
                .listeners
                .retain(|listener| listener.port != 3000);
            app.tx.send(Message::Snapshot(refreshed)).unwrap();
            let output = frame(&mut app, &ctx, vec![]);
            assert_eq!(app.port_input, "3000");
            assert_eq!(app.selected, None);
            assert!(app.probe.stop.is_none());
            assert!(app.probe.rows.is_empty() && app.probe.service_rows.is_empty());
            assert!(!text_positions(&output, "No matching TCP listeners on port 3000.").is_empty());
            warm(&mut app, &ctx);
            let clear = app.probe.empty_clear_port.unwrap();
            click(&mut app, &ctx, clear);
            warm(&mut app, &ctx);
            assert!(app.port_input.is_empty());
            assert_eq!(app.query, PORT_PROJECT);
            assert_eq!(app.purpose, Some(Purpose::Server));
            assert!(!app.probe.rows.is_empty() || !app.probe.service_rows.is_empty());

            app.port_input = "invalid".into();
            warm(&mut app, &ctx);
            let clear = app.probe.clear_port.unwrap();
            click(&mut app, &ctx, clear);
            assert!(app.port_input.is_empty());
            assert_eq!(app.query, PORT_PROJECT);
        }
    }

    #[test]
    fn port_filtered_project_keeps_context_and_reviews_complete_checked_services() {
        let (mut app, ctx) = port_fixture();
        app.grouped = true;
        warm(&mut app, &ctx);
        let previous_check = app.probe.service_checks[&991105];
        click(&mut app, &ctx, previous_check);
        assert_eq!(app.selected_services, BTreeSet::from(["991105:100".into()]));
        app.port_input = "3000".into();
        warm(&mut app, &ctx);
        assert_eq!(
            app.probe.service_rows.keys().copied().collect::<Vec<_>>(),
            [991101]
        );
        let expand = app.probe.disclosures[&991101];
        click(&mut app, &ctx, expand);
        warm(&mut app, &ctx);
        let output = frame(&mut app, &ctx, vec![]);
        assert!(
            !text_positions(
                &output,
                "custom-server · PID 991102 · Unknown / custom · TCP 3000 listener"
            )
            .is_empty()
        );
        let helper = app.probe.service_rows[&991103];
        click(&mut app, &ctx, helper);
        warm(&mut app, &ctx);
        assert_eq!(app.selected, Some(991103));
        assert!(app.probe.stop.is_some());
        let select = app.probe.project_select.unwrap();
        click(&mut app, &ctx, select);
        assert_eq!(
            app.selected_services,
            BTreeSet::from(["991101:100".into(), "991105:100".into()])
        );
        let review = app.probe.bulk_review.unwrap();
        click(&mut app, &ctx, review);
        let plan = app.bulk_pending.as_ref().unwrap();
        assert_eq!(
            plan.targets.iter().map(Entry::pid).collect::<BTreeSet<_>>(),
            BTreeSet::from([991101, 991102, 991103, 991105])
        );
        warm(&mut app, &ctx);
        let cancel = app.probe.bulk_cancel.unwrap();
        click(&mut app, &ctx, cancel);
        assert!(app.bulk_pending.is_none());
        assert!(!app.busy);
        assert!(app.rx.try_recv().is_err());
    }
    use serde_json::{Value, json};
    use std::fs;

    fn controlled_snapshot() -> Snapshot {
        let template = fixture().0.snapshot.unwrap().processes[0].clone();
        let processes = (991201..=991204)
            .map(|pid| {
                let mut e = template.clone();
                e.identity.pid = pid;
                e.cwd = Some(format!("/workspace/project-{pid}"));
                if pid == 991202 {
                    e.name = "python".into();
                    e.identity.command[0] = "python".into();
                    e.identity.executable = Some("/test/python".into());
                }
                if pid != 991203 {
                    e.identity.command.push("--watch".into());
                }
                if pid == 991204 {
                    e.listeners.clear();
                } else {
                    let port = 5173 + (pid - 991201) as u16;
                    e.listeners[0].port = port;
                    e.listeners[0].address = format!("127.0.0.1:{port}");
                }
                e
            })
            .collect();
        Snapshot {
            processes,
            warnings: vec![],
            scanned_at: 200,
        }
    }

    struct Driver {
        app: App,
        ctx: egui::Context,
        size: [u32; 2],
        generation: u32,
        frame: u32,
        actions: Vec<Value>,
        observations: Vec<Value>,
        paint: Vec<Value>,
    }
    impl Driver {
        fn launch(path: &Path, size: [u32; 2], generation: u32) -> Self {
            let ctx = egui::Context::default();
            let mut app = App::session(&ctx, Some(path.to_owned()));
            app.auto_refresh = false;
            assert!(
                app.grouped
                    && app.selected.is_none()
                    && app.selected_services.is_empty()
                    && app.pending.is_none()
                    && app.bulk_pending.is_none()
                    && !app.bulk_force
                    && app.query.is_empty()
                    && app.port_input.is_empty()
                    && !app.busy
                    && app.stopping_pid.is_none()
            );
            app.tx
                .send(Message::Snapshot(controlled_snapshot()))
                .unwrap();
            let mut d = Self {
                app,
                ctx,
                size,
                generation,
                frame: 0,
                actions: vec![],
                observations: vec![],
                paint: vec![],
            };
            d.draw(vec![]);
            assert!(d.app.inventory.is_some() && !d.app.busy && d.app.stopping_pid.is_none());
            assert_eq!(d.app.probe.buttons.contains_key("scope"), size[0] < 1060);
            assert!(!d.paint.is_empty());
            d.record("first inventory");
            d
        }
        fn reopen(self, path: &Path) -> Self {
            let Self {
                size,
                generation,
                actions,
                observations,
                app,
                ctx,
                ..
            } = self;
            drop((app, ctx));
            let mut next = Self::launch(path, size, generation + 1);
            next.actions = actions;
            next.observations.splice(..0, observations);
            next
        }
        fn draw(&mut self, events: Vec<egui::Event>) {
            self.frame += 1;
            let out = frame_at_size(
                &mut self.app,
                &self.ctx,
                events,
                self.size.map(|x| x as f32),
            );
            fn visit(s: &egui::Shape, paint: &mut Vec<Value>) {
                match s {
                    egui::Shape::Text(t) => paint.push(json!([
                        t.galley.job.text,
                        t.pos.x,
                        t.pos.y,
                        t.galley.size().x,
                        t.galley.size().y
                    ])),
                    egui::Shape::Vec(v) => {
                        for shape in v {
                            visit(shape, paint)
                        }
                    }
                    _ => (),
                }
            }
            self.paint.clear();
            for s in out.shapes {
                visit(&s.shape, &mut self.paint);
            }
        }
        fn controls(&self) -> Value {
            let a = &self.app;
            json!({"scope":(["development","listeners","all"][scope_key(a.scope) as usize]),
                "runtime":a.runtime,"purpose":a.purpose,"display":if a.grouped {"projects"}else{"processes"}})
        }
        fn state(&self) -> Value {
            json!({"controls":self.controls(),"visible_ids":self.app.probe.matching,"search":self.app.query,
                "port":self.app.port_input,"reset_available":self.app.probe.buttons.contains_key("reset"),
                "generation":self.generation,"frame":self.frame,"viewport":self.size,
                "stop_pending":self.app.pending.is_some()||self.app.bulk_pending.is_some(),"stopping_pid":self.app.stopping_pid,
                "selected_services":self.app.selected_services.len(),"selected":self.app.selected,"status":self.app.status})
        }
        fn record(&mut self, label: &str) {
            let mut state = self.state();
            state["event"] = json!(label);
            state["paint"] = json!(self.paint);
            self.observations.push(state);
        }
        fn click(&mut self, key: &str) {
            self.draw(vec![]);
            self.draw(vec![]);
            let p = &self.app.probe;
            let rect = match key {
                "runtime" => p.runtime.unwrap(),
                "search" => p.search.unwrap(),
                "port" => p.port.unwrap(),
                "clear port" => p.empty_clear_port.unwrap(),
                "Development" if self.size[0] > 1060 => p.views[&0],
                "Listening" if self.size[0] > 1060 => p.views[&1],
                _ => p.buttons[key],
            };
            let pos = rect.center();
            assert!(
                rect.is_positive()
                    && pos.x > 0.
                    && pos.y > 0.
                    && pos.x < self.size[0] as f32
                    && pos.y < self.size[1] as f32,
                "{key} {rect:?}"
            );
            let before = self.state();
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.draw(vec![egui::Event::PointerMoved(pos), button(true)]);
            self.draw(vec![button(false)]);
            self.draw(vec![]);
            let after = self.state();
            self.actions.push(json!({"control":key,"input":"pointer","rect":[rect.left(),rect.top(),rect.right(),rect.bottom()],
                "generation":self.generation,"frame":self.frame,"viewport":self.size,"before":before,"after":after,
                "phase":if self.generation==1 {"before_relaunch"}else{"after_relaunch"},
                "manual_correction":self.generation>1 && before["controls"]!=after["controls"]}));
        }
        fn type_text(&mut self, key: &str, text: &str) {
            self.click(key);
            let before = self.state();
            self.draw(vec![egui::Event::Text(text.into())]);
            self.draw(vec![]);
            self.actions.push(json!({"control":key,"input":"keyboard","text":text,"before":before,"after":self.state(),
                "generation":self.generation,"frame":self.frame,"viewport":self.size,"manual_correction":false,"phase":if self.generation==1 {"before_relaunch"}else{"after_relaunch"}}));
        }
        fn choose(&mut self, key: &str, label: &str) {
            let before = self.controls();
            if key != "scope" || self.size[0] < 1060 {
                self.click(key);
            }
            self.click(label);
            assert_ne!(before[key], self.controls()[key], "{label}");
            self.record(label);
        }
        fn select_three(&mut self) {
            self.choose("scope", "Listening");
            assert_eq!(self.app.probe.matching, [991201, 991202, 991203]);
            self.choose("runtime", "Node.js");
            assert_eq!(self.app.probe.matching, [991201, 991203]);
            self.choose("purpose", Purpose::Watcher.label());
            self.check_target();
        }
        fn check_target(&self) {
            assert_eq!(
                self.controls(),
                json!({"scope":"listeners","runtime":"node","purpose":"watcher","display":"projects"})
            );
            assert_eq!(self.app.probe.matching, [991201]);
            for label in [
                "Listening",
                "Runtime: Node.js",
                "Purpose: Watchers / builds",
                "Projects",
            ] {
                assert!(self.paint.iter().any(|item| item[0] == label), "{label}");
            }
        }
        fn storage(&self) -> Value {
            let bytes = fs::read_to_string(self.app.preference_path.as_ref().unwrap()).unwrap();
            let record: Value = serde_json::from_str(&bytes).unwrap();
            let c = self.controls();
            assert_eq!(
                record,
                json!({"version":1,"scope":c["scope"],"runtime":c["runtime"],"purpose":c["purpose"]})
            );
            json!({"bytes":bytes,"record":record})
        }
        fn case(&self, id: &str, storage: Value) -> Value {
            let mut result = self.state();
            result["id"] = json!(id);
            result["actions"] = json!(self.actions);
            result["observations"] = json!(self.observations);
            result["storage"] = storage;
            result["status"] = json!("passed");
            result
        }
    }
    #[test]
    #[ignore = "requires a fresh owned report directory"]
    fn native_filter_verification() {
        let root =
            std::path::PathBuf::from(std::env::var_os("SHERLOCK_VERIFICATION_REPORT_DIR").unwrap());
        assert!(root.is_absolute() && fs::symlink_metadata(&root).unwrap().is_dir());
        let report = root.join("native-filter-verification.json");
        assert!(!report.try_exists().unwrap());
        let snapshot = controlled_snapshot();
        let inventory = Inventory::build(&snapshot);
        let entries:Vec<_>=snapshot.processes.iter().map(|e|{
            let pid=e.pid();
            let c=inventory.classification(pid).unwrap();
            assert_eq!(c.runtime==Runtime::Node,pid!=991202);
            assert_eq!(c.purposes.contains(&Purpose::Watcher),pid!=991203);
            assert_eq!(e.listeners.is_empty(),pid==991204);
            json!({"pid":pid,"runtime":c.runtime,"purposes":c.purposes,"listening":!e.listeners.is_empty()})
        }).collect();
        let mut cases = Vec::new();
        for size in [[1440, 960], [900, 760]] {
            let dir = root.join(format!("fixture-{}", size[0]));
            fs::create_dir(&dir).unwrap();
            let path = dir.join("filters.json");
            let mut d = Driver::launch(&path, size, 1);
            assert!(d.app.current_filters() == Filters::default() && !path.exists());
            assert_eq!(d.app.probe.matching, [991201, 991202, 991203, 991204]);
            cases.push(d.case("AC-01", json!({"exists":path.exists()})));
            d.select_three();
            let saved = d.storage();
            d.type_text("search", "node");
            d.type_text("port", "5173");
            assert_eq!(d.app.query, "node");
            assert_eq!(d.app.port_input, "5173");
            d.app.selected_services.insert("temporary".into());
            d.app.selected = Some(991204);
            d.app.pending = Some((snapshot.processes[0].clone(), false));
            d.record("transient state before dropping App and Context");
            d = d.reopen(&path);
            d.check_target();
            assert_eq!(d.storage(), saved);
            assert_ne!(d.app.selected, Some(991204));
            let changes = d
                .actions
                .iter()
                .filter(|a| a["generation"] == d.generation && a["manual_correction"] == true)
                .count();
            assert_eq!(changes, 0);
            for id in ["AC-02", "AC-06", "AC-07", "AC-10"] {
                let mut case = d.case(id, saved.clone());
                case["first_inventory_after_relaunch"] = d.observations.last().unwrap().clone();
                case["manual_filter_changes_after_relaunch"] = json!(changes);
                cases.push(case);
            }
            d.observations.clear();
            for (key, label, expected) in [
                ("runtime", "All runtimes", vec![991201, 991202]),
                ("purpose", "All purposes", vec![991201, 991202, 991203]),
                ("scope", "Development", vec![991201, 991202, 991203, 991204]),
            ] {
                d.choose(key, label);
                let stored = d.storage();
                d = d.reopen(&path);
                assert_eq!(d.storage(), stored);
                assert_eq!(d.app.probe.matching, expected);
                d.observations.last_mut().unwrap()["storage"] = stored;
            }
            assert!(d.app.current_filters() == Filters::default());
            cases.push(d.case("AC-03", d.storage()));
            d.observations.clear();
            d.actions.clear();
            d.choose("scope", "Listening");
            d.type_text("search", "node");
            d.type_text("port", "5173");
            assert!(d.app.probe.buttons.contains_key("reset"));
            d.click("reset");
            assert!(d.app.current_filters() == Filters::default());
            assert_eq!(d.app.query, "node");
            assert_eq!(d.app.port_input, "5173");
            d.record("toolbar reset");
            d = d.reopen(&path);
            assert!(d.app.current_filters() == Filters::default());
            cases.push(d.case("AC-04", d.storage()));
            d.observations.clear();
            d.actions.clear();
            d.select_three();
            d.type_text("search", "absent");
            d.type_text("port", "9999");
            assert_eq!(d.app.port_input, "9999");
            let before = d.controls();
            d.click("clear port");
            assert_eq!(d.controls(), before);
            assert!(
                d.app.port_input.is_empty()
                    && d.app.query == "absent"
                    && d.app.probe.matching.is_empty()
            );
            d.click("empty");
            assert!(d.app.current_filters() == Filters::default() && d.app.query.is_empty());
            d.record("empty reset");
            d = d.reopen(&path);
            assert!(d.app.current_filters() == Filters::default());
            cases.push(d.case("AC-05", d.storage()));
            drop(d);
            cases.push(failure_case(&path, size));
            fs::remove_dir_all(dir).unwrap();
        }
        assert_eq!(cases.len(), 18);
        let bytes=serde_json::to_vec(&json!({"schema_version":1,"kind":"candidate","harness":"egui-production-controls-v1",
            "evidence_kind":"headless-egui-controls-and-paint-not-physical-desktop","cases":cases,
            "inventory":{"entries":entries,"desired_filters":{"scope":"listeners","runtime":"node","purpose":"watcher"},
            "matching_ids":[991201],"exclusions":[{"pid":991202,"reason":"runtime"},{"pid":991203,"reason":"purpose"},{"pid":991204,"reason":"scope"}]}})).unwrap();
        assert!(bytes.len() <= 4 * 1024 * 1024);
        std::io::Write::write_all(&mut fs::File::create_new(report).unwrap(), &bytes).unwrap();
    }

    fn failure_case(path: &Path, size: [u32; 2]) -> Value {
        let mut observations = vec![];
        for (index, (name, data)) in [
            ("malformed", "{".to_owned()),
            ("unsupported", r#"{"version":2,"scope":"all"}"#.into()),
            (
                "partial",
                r#"{"version":1,"scope":"all","purpose":12,"runtime":"bad"}"#.into(),
            ),
            (
                "oversized",
                format!(r#"{{"version":1,"scope":"all"}}{}"#, " ".repeat(4096)),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            fs::write(path, data).unwrap();
            let mut d = Driver::launch(path, size, index as u32 + 1);
            assert_eq!(
                d.controls()["scope"],
                if name == "partial" {
                    "all"
                } else {
                    "development"
                }
            );
            assert!(d.app.runtime.is_none() && d.app.purpose.is_none());
            d.record(name);
            observations.push(d.observations.pop().unwrap());
        }
        fs::remove_file(path).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let name = std::ffi::CString::new(path.as_os_str().as_bytes()).unwrap();
            // SAFETY: name is a live NUL-terminated fixture path.
            assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            let owned = path.to_owned();
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let mut d = Driver::launch(&owned, size, 5);
                assert!(d.app.current_filters() == Filters::default());
                d.record("FIFO");
                tx.send(d.observations.pop().unwrap()).unwrap();
            });
            observations.push(rx.recv_timeout(Duration::from_secs(5)).unwrap());
            fs::remove_file(path).unwrap();
        }
        fs::create_dir(path).unwrap();
        let mut d = Driver::launch(path, size, 6);
        assert!(d.app.current_filters() == Filters::default());
        d.observations.splice(..0, observations);
        d.choose("scope", "Listening");
        assert_eq!(d.app.status, Some(("Could not save filters".into(), true)));
        d.choose("runtime", "Node.js");
        assert_eq!(d.app.probe.matching, [991201, 991203]);
        assert!(path.is_dir());
        d.case(
            "AC-08",
            json!({"directory_in_place_of_file":path.is_dir(),"save_error":d.app.status}),
        )
    }
}
