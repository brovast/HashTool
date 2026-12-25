use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, channel};

use chrono::Local;
use cpui::{App, Bitmap, Edges, FileDialog, IconName, TableColumn, Ui, Waker, Window};

use crate::hash::{Algorithm, HashResult, calculate_hash};
use crate::report::{copy_all_text, default_report_name, generate_report};

const TITLE_BAR_HEIGHT: f32 = 40.0;

const ALGORITHM_OPTIONS: [(Algorithm, &str); 5] = [
    (Algorithm::Sha256, "SHA256"),
    (Algorithm::Sha1, "SHA1"),
    (Algorithm::Md5, "MD5"),
    (Algorithm::Sha384, "SHA384"),
    (Algorithm::Sha512, "SHA512"),
];

enum JobMessage {
    Progress {
        done: usize,
        filename: String,
    },
    Result {
        result: HashResult,
        done: usize,
    },
    Error {
        filename: String,
        error: String,
        done: usize,
    },
    Finished,
}

struct HashJob {
    receiver: Receiver<JobMessage>,
    cancel: Arc<AtomicBool>,
    total: usize,
}

enum ResultAction {
    Hash,
    Filename,
    All,
}

pub struct HashToolApp {
    logo: Option<Bitmap>,
    files: Vec<PathBuf>,
    results: Vec<HashResult>,
    log: Vec<String>,
    algorithm: Algorithm,
    selected_result: Option<usize>,
    job: Option<HashJob>,
    calculating: bool,
    show_progress: bool,
    progress: f32,
    progress_text: String,
    log_seen: usize,
}

impl HashToolApp {
    pub fn new(logo: Option<Bitmap>) -> Self {
        Self {
            logo,
            files: Vec::new(),
            results: Vec::new(),
            log: Vec::new(),
            algorithm: Algorithm::Sha256,
            selected_result: None,
            job: None,
            calculating: false,
            show_progress: false,
            progress: 0.0,
            progress_text: String::new(),
            log_seen: 0,
        }
    }

    fn select_files(&mut self, ui: &mut Ui<'_>) {
        let dialog = FileDialog::open_files().title("选择文件");
        ui.show_file_dialog("select_files", dialog);
    }

    fn export_report_dialog(&mut self, ui: &mut Ui<'_>) {
        if self.results.is_empty() {
            ui.toast("没有可导出的结果！").warning();
            return;
        }
        let default_name = default_report_name(Local::now());
        let dialog = FileDialog::save_file()
            .title("导出报告")
            .file_name(default_name)
            .filter("Markdown 文件", &["md"]);
        ui.show_file_dialog("export_report", dialog);
    }

    fn handle_file_dialogs(&mut self, ui: &mut Ui<'_>) {
        if let Some(paths) = ui.file_dialog_result("select_files") {
            self.files = paths.to_vec();
        }

        if let Some(path) = ui
            .file_dialog_result("export_report")
            .and_then(|paths| paths.first().cloned())
        {
            let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            let content = generate_report(&self.results, &generated_at);
            match std::fs::write(&path, content) {
                Ok(()) => {
                    ui.toast(format!("报告已导出到: {}", path.display()))
                        .success();
                }
                Err(error) => {
                    ui.toast(format!("导出失败: {error}")).danger();
                }
            }
        }
    }

    fn start_calculation(&mut self, ui: &mut Ui<'_>) {
        if self.files.is_empty() {
            ui.toast("请先选择文件！").warning();
            return;
        }

        if let Some(previous) = self.job.take() {
            previous.cancel.store(true, Ordering::Relaxed);
        }

        self.results.clear();
        self.selected_result = None;
        self.log.clear();
        self.log_seen = 0;
        self.calculating = true;
        self.show_progress = true;
        self.progress = 0.0;
        let first_name = self
            .files
            .first()
            .and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.progress_text = format!("正在计算: {first_name} (0%)");

        let files = self.files.clone();
        let algorithm = self.algorithm;
        let (sender, receiver) = channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let thread_cancel = cancel.clone();
        let waker: Waker = ui.waker();
        let total = files.len();
        self.job = Some(HashJob {
            receiver,
            cancel,
            total,
        });

        std::thread::spawn(move || {
            for (index, path) in files.iter().enumerate() {
                if thread_cancel.load(Ordering::Relaxed) {
                    break;
                }
                let filename = path
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let _ = sender.send(JobMessage::Progress {
                    done: index,
                    filename: filename.clone(),
                });
                waker.wake();

                match calculate_hash(path, algorithm) {
                    Ok(result) => {
                        let _ = sender.send(JobMessage::Result {
                            result,
                            done: index + 1,
                        });
                    }
                    Err(error) => {
                        let _ = sender.send(JobMessage::Error {
                            filename,
                            error,
                            done: index + 1,
                        });
                    }
                }
                waker.wake();
            }
            let _ = sender.send(JobMessage::Finished);
            waker.wake();
        });
    }

    fn drain_messages(&mut self) {
        let Some(job) = self.job.take() else {
            return;
        };
        let mut finished = false;
        let total = job.total.max(1) as f32;

        while let Ok(message) = job.receiver.try_recv() {
            match message {
                JobMessage::Progress { done, filename } => {
                    self.progress = (done as f32 / total).clamp(0.0, 1.0);
                    self.progress_text = format!(
                        "正在计算: {filename} ({}%)",
                        (self.progress * 100.0).round() as u32
                    );
                }
                JobMessage::Result { result, done } => {
                    self.progress = (done as f32 / total).clamp(0.0, 1.0);
                    self.log.push(format!(
                        "文件名：{} | 路径：{} | 命令：{} | 哈希：{}",
                        result.filename, result.filepath, result.command, result.hash
                    ));
                    self.results.push(result);
                }
                JobMessage::Error {
                    filename,
                    error,
                    done,
                } => {
                    self.progress = (done as f32 / total).clamp(0.0, 1.0);
                    self.log.push(format!("[错误] {filename}: {error}"));
                }
                JobMessage::Finished => {
                    finished = true;
                }
            }
        }

        if finished {
            self.calculating = false;
            self.show_progress = true;
            self.progress = 1.0;
            self.progress_text = String::from("计算完成");
            if !self.results.is_empty() {
                self.log
                    .push(format!("共计算 {} 个文件的哈希值", self.results.len()));
            }
        } else {
            self.job = Some(job);
        }
    }

    fn clear_all(&mut self) {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
        self.files.clear();
        self.results.clear();
        self.log.clear();
        self.selected_result = None;
        self.calculating = false;
        self.show_progress = false;
        self.progress = 0.0;
        self.progress_text.clear();
        self.log_seen = 0;
    }

    fn apply_result_action(&mut self, ui: &mut Ui<'_>, action: ResultAction) {
        match action {
            ResultAction::Hash => {
                if let Some(result) = self
                    .selected_result
                    .and_then(|index| self.results.get(index))
                {
                    ui.copy_text(result.hash.clone());
                    ui.toast("已复制哈希值");
                }
            }
            ResultAction::Filename => {
                if let Some(result) = self
                    .selected_result
                    .and_then(|index| self.results.get(index))
                {
                    ui.copy_text(result.filename.clone());
                    ui.toast("已复制文件名");
                }
            }
            ResultAction::All => {
                let text = copy_all_text(&self.results);
                if !text.is_empty() {
                    ui.copy_text(text);
                    ui.toast("已复制全部结果");
                }
            }
        }
    }

    fn title_bar(&mut self, ui: &mut Ui<'_>) {
        let focused = ui.window_focused();
        let maximized = ui.window_maximized();

        ui.row()
            .w_fill()
            .h(TITLE_BAR_HEIGHT)
            .px(12)
            .gap(8)
            .items_center()
            .bg_surface()
            .drag_window()
            .children(|ui| {
                if let Some(logo) = &self.logo {
                    ui.image(logo).size(20, 20);
                } else {
                    ui.icon(IconName::Hash).size(18);
                }
                if focused {
                    ui.text("HashTool - 哈希值提取工具").font_medium();
                } else {
                    ui.text("HashTool - 哈希值提取工具").font_medium().muted();
                }
                ui.spacer();

                if ui
                    .button("最小化")
                    .icon(IconName::Minus)
                    .icon_only()
                    .ghost()
                    .tab_stop(false)
                    .tooltip("最小化")
                    .clicked()
                {
                    ui.minimize_window();
                }

                if ui
                    .button(if maximized { "还原" } else { "最大化" })
                    .icon(if maximized {
                        IconName::WindowRestore
                    } else {
                        IconName::WindowMaximize
                    })
                    .icon_only()
                    .ghost()
                    .tab_stop(false)
                    .maximize_button()
                    .tooltip(if maximized { "还原" } else { "最大化" })
                    .clicked()
                {
                    ui.set_window_maximized(!maximized);
                }

                if ui
                    .button("关闭")
                    .icon(IconName::Close)
                    .icon_only()
                    .ghost()
                    .tab_stop(false)
                    .tooltip("关闭")
                    .clicked()
                {
                    ui.request_close();
                }
            });
    }

    fn controls(&mut self, ui: &mut Ui<'_>) {
        let calculating = self.calculating;
        ui.card().children(|ui| {
            ui.text("控制面板").font_semibold();
            ui.row().w_fill().gap(10).items_center().children(|ui| {
                if ui
                    .button("选择文件...")
                    .icon(IconName::FolderOpen)
                    .outline()
                    .disabled(calculating)
                    .clicked()
                {
                    self.select_files(ui);
                }

                ui.text("算法:");
                ui.select(&mut self.algorithm, &ALGORITHM_OPTIONS)
                    .w(120)
                    .disabled(calculating);

                if ui
                    .button("计算哈希")
                    .icon(IconName::Play)
                    .primary()
                    .disabled(calculating)
                    .clicked()
                {
                    self.start_calculation(ui);
                }

                if ui
                    .button("清空")
                    .icon(IconName::Trash)
                    .outline()
                    .disabled(calculating)
                    .clicked()
                {
                    self.clear_all();
                }

                ui.spacer();

                if ui
                    .button("导出报告")
                    .icon(IconName::Download)
                    .outline()
                    .disabled(calculating || self.results.is_empty())
                    .clicked()
                {
                    self.export_report_dialog(ui);
                }
            });

            if self.show_progress {
                ui.column().w_fill().gap(4).children(|ui| {
                    ui.text(&self.progress_text).text_sm().muted();
                    ui.progress(f64::from(self.progress));
                });
            }
        });
    }

    fn files_panel(&mut self, ui: &mut Ui<'_>) {
        let files = &self.files;
        ui.card().children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("已选文件").font_semibold();
                ui.spacer();
                let count_text = if files.is_empty() {
                    "未选择文件".to_string()
                } else {
                    format!("已选择 {} 个文件", files.len())
                };
                ui.text(count_text).text_sm().muted();
            });

            let columns = [
                TableColumn::new("文件名").w(240),
                TableColumn::new("文件路径").w_fill(),
            ];
            ui.table(&columns, files.len()).h(120).show(|row, index| {
                let name = files[index]
                    .file_name()
                    .map(|name| name.to_string_lossy())
                    .unwrap_or_else(|| std::borrow::Cow::Borrowed(""));
                row.text(name).truncate();
                row.text(files[index].display()).truncate();
            });
        });
    }

    fn results_panel(&mut self, ui: &mut Ui<'_>) {
        let results = &self.results;
        let log = &self.log;
        let log_len = log.len();
        let log_changed = log_len != self.log_seen;
        let selected_label = self
            .selected_result
            .and_then(|index| self.results.get(index))
            .map(|result| result.filename.clone());
        let header_note = match selected_label {
            Some(name) => format!("已选择: {name}"),
            None if results.is_empty() => String::from("尚未计算哈希值"),
            None => String::new(),
        };
        let selected = &mut self.selected_result;
        let mut chosen_action = None;

        ui.card().h_fill().children(|ui| {
            ui.row().w_fill().items_center().children(|ui| {
                ui.text("哈希结果").font_semibold();
                ui.spacer();
                if !header_note.is_empty() {
                    ui.text(header_note).text_sm().muted();
                }
            });

            let columns = [
                TableColumn::new("文件名").w(240),
                TableColumn::new("哈希值").w_fill(),
            ];
            let table = ui
                .table(&columns, results.len())
                .h_fill()
                .selected(selected)
                .show(|row, index| {
                    let result = &results[index];
                    row.text(&result.filename).truncate();
                    row.text(&result.hash).mono().truncate();
                });

            let chosen = if selected.is_some() {
                ui.context_menu(&table.response()).children(|ui| {
                    if ui.menu_item("复制哈希值").icon(IconName::Copy).clicked() {
                        return Some(ResultAction::Hash);
                    }
                    if ui
                        .menu_item("复制文件名")
                        .icon(IconName::FileText)
                        .clicked()
                    {
                        return Some(ResultAction::Filename);
                    }
                    ui.menu_separator();
                    if ui
                        .menu_item("复制全部结果")
                        .icon(IconName::Copy)
                        .disabled(results.is_empty())
                        .clicked()
                    {
                        return Some(ResultAction::All);
                    }
                    None
                })
            } else {
                None
            };

            if let Some(Some(action)) = chosen {
                chosen_action = Some(action);
            }

            let (_, log_area) = ui
                .scroll()
                .w_fill()
                .h(96)
                .bg_muted()
                .p(8)
                .rounded_md()
                .children_with_response(|ui| {
                    if log.is_empty() {
                        ui.text("日志输出...").text_sm().muted();
                    } else {
                        for line in log {
                            ui.text(line).mono().text_sm().w_fill();
                        }
                    }
                });
            if log_changed {
                ui.scroll_to_end(&log_area);
            }
        });

        self.log_seen = log_len;
        if let Some(action) = chosen_action {
            self.apply_result_action(ui, action);
        }
    }
}

impl App for HashToolApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        self.drain_messages();
        self.handle_file_dialogs(ui);
        ui.set_toast_insets(Edges {
            top: TITLE_BAR_HEIGHT,
            ..Edges::default()
        });

        ui.column().w_fill().h_fill().gap(0).children(|ui| {
            self.title_bar(ui);
            ui.separator();
            ui.column().w_fill().h_fill().p(16).gap(12).children(|ui| {
                self.controls(ui);
                self.files_panel(ui);
                self.results_panel(ui);
            });
        });
    }

    fn close_requested(&mut self, _window: Window) -> bool {
        if let Some(job) = self.job.take() {
            job.cancel.store(true, Ordering::Relaxed);
        }
        true
    }
}
