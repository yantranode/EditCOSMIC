// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

use std::collections::HashMap;
use std::path::PathBuf;

use cosmic::app::{Core, Task};
use cosmic::dialog::file_chooser::{self, FileFilter};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::font::{self, Font};
use cosmic::iced::keyboard::{self, Key, Modifiers};
use cosmic::iced::widget::scrollable::{self, AbsoluteOffset, Viewport};
use cosmic::iced::widget::text::LineHeight;
use cosmic::iced::widget::text_editor::{self, Action, Binding, Edit, KeyPress, Position};
use cosmic::iced::widget::{column, row, space, stack, text_input};
use cosmic::iced::{event, window, Event, Length, Padding, Pixels, Subscription};
use cosmic::widget::menu::action::MenuAction;
use cosmic::widget::menu::key_bind::{KeyBind, Modifier};
use cosmic::widget::menu::{self, ItemHeight, ItemWidth};
use cosmic::widget::segmented_button::{Entity, SingleSelectModel};
use cosmic::widget::{
    button, container, dialog, icon, scrollable as cosmic_scrollable, text, RcElementWrapper,
};
use cosmic::{executor, Application, ApplicationExt, Element};

use crate::document::Document;
use crate::find::FindState;
use crate::gutter::LineGutter;
use crate::settings::{DefaultLineEnding, EditorTheme, Settings, SettingsCategory};
use crate::style;
use crate::syntax::{EditHighlighter, HighlightSettings, SyntaxMode};

const APP_ID: &str = "io.github.editcosmic.EditCOSMIC";
const EDITOR_PAD_V: f32 = 14.0;
const EDITOR_PAD_H: f32 = 18.0;
const INSPECTOR_WIDTH: f32 = 236.0;

#[derive(Clone, Debug)]
pub struct Flags {
    pub files: Vec<PathBuf>,
}

#[derive(Clone, Debug)]
pub enum Message {
    // Editor & tabs
    EditorAction(Action),
    InsertTab,
    Unindent,
    TabSelected(Entity),
    TabCloseRequested(Entity),
    NextTab,
    PrevTab,
    NewTab,
    JumpToLine(usize),
    EditorScrolled(Viewport),

    // Files
    OpenFileDialog,
    FilesSelected(Vec<PathBuf>),
    FileLoaded(PathBuf, Result<String, String>),
    SaveFile,
    SaveFileAs,
    SavePathSelected(u64, PathBuf),
    SaveCompleted(u64, PathBuf, String, Result<(), String>),
    SaveAndCloseSelected(u64, PathBuf),

    // Edit
    Undo,
    Redo,

    // View & Inspector
    ToggleLineNumbers,
    ToggleWordWrap,
    ToggleInspector,
    SelectSyntax(usize),
    ToggleLineEnding,
    ZoomIn,
    ZoomOut,
    ZoomReset,

    // Settings
    OpenSettings,
    CloseSettings,
    SelectSettingsCategory(SettingsCategory),
    SetTheme(EditorTheme),
    SetLineHeight(f32),
    ToggleHighlightCurrentLine,
    ToggleShowStatusBar,
    ToggleAutoIndent,
    ToggleBracketMatching,
    ToggleAutoClosePairs,
    SetUseSpaces(bool),
    SetTabWidth(u8),
    SetDefaultLineEnding(DefaultLineEnding),
    ToggleTrimTrailingWhitespace,
    ToggleEnsureFinalNewline,
    ToggleConfirmUnsavedClose,
    ResetSettings,

    // Find & Replace
    OpenFind,
    OpenFindReplace,
    CloseFind,
    ToggleFind,
    ToggleReplaceRow,
    FindQueryChanged(String),
    ReplaceQueryChanged(String),
    ToggleCaseSensitive,
    ToggleRegex,
    FindNext,
    FindPrev,
    ReplaceOne,
    ReplaceAll,

    // Dialog / App lifecycle
    DialogSave,
    DialogDiscard,
    DialogCancel,
    CloseWindowRequested,
    Quit,
    Escape,
    DialogCancelled,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MenuCmd {
    NewTab,
    OpenFile,
    SaveFile,
    SaveFileAs,
    CloseTab,
    Quit,
    Undo,
    Redo,
    Find,
    FindReplace,
    FindNext,
    FindPrev,
    ToggleLineNumbers,
    ToggleWordWrap,
    ToggleInspector,
    OpenSettings,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    SetSyntax(usize),
}

impl MenuAction for MenuCmd {
    type Message = Message;

    fn message(&self) -> Self::Message {
        match *self {
            MenuCmd::NewTab => Message::NewTab,
            MenuCmd::OpenFile => Message::OpenFileDialog,
            MenuCmd::SaveFile => Message::SaveFile,
            MenuCmd::SaveFileAs => Message::SaveFileAs,
            MenuCmd::CloseTab => Message::TabCloseRequested(Entity::default()),
            MenuCmd::Quit => Message::Quit,
            MenuCmd::Undo => Message::Undo,
            MenuCmd::Redo => Message::Redo,
            MenuCmd::Find => Message::OpenFind,
            MenuCmd::FindReplace => Message::OpenFindReplace,
            MenuCmd::FindNext => Message::FindNext,
            MenuCmd::FindPrev => Message::FindPrev,
            MenuCmd::ToggleLineNumbers => Message::ToggleLineNumbers,
            MenuCmd::ToggleWordWrap => Message::ToggleWordWrap,
            MenuCmd::ToggleInspector => Message::ToggleInspector,
            MenuCmd::OpenSettings => Message::OpenSettings,
            MenuCmd::ZoomIn => Message::ZoomIn,
            MenuCmd::ZoomOut => Message::ZoomOut,
            MenuCmd::ZoomReset => Message::ZoomReset,
            MenuCmd::SetSyntax(idx) => Message::SelectSyntax(idx),
        }
    }
}

#[derive(Clone, Debug)]
enum PendingClose {
    Tab(Entity),
    Quit(Vec<u64>),
}

pub struct EditCosmicApp {
    core: Core,
    tab_model: SingleSelectModel,
    documents: HashMap<Entity, Document>,
    next_doc_id: u64,
    untitled_counter: usize,
    settings: Settings,
    show_inspector: bool,
    show_settings: bool,
    settings_category: SettingsCategory,
    find: FindState,
    find_input_id: cosmic::iced::widget::Id,
    replace_input_id: cosmic::iced::widget::Id,
    pending_close: Option<PendingClose>,
    close_after_save: Option<u64>,
    quit_after_save: bool,
    status_notice: Option<String>,
    key_binds: HashMap<KeyBind, MenuCmd>,
    viewport_height: f32,
}

impl EditCosmicApp {
    fn active_entity(&self) -> Option<Entity> {
        let active = self.tab_model.active();
        if self.documents.contains_key(&active) {
            Some(active)
        } else {
            None
        }
    }

    fn active_doc(&self) -> Option<&Document> {
        self.active_entity().and_then(|e| self.documents.get(&e))
    }

    fn active_doc_mut(&mut self) -> Option<&mut Document> {
        let entity = self.active_entity()?;
        self.documents.get_mut(&entity)
    }

    fn entity_by_doc_id(&self, doc_id: u64) -> Option<Entity> {
        self.documents
            .iter()
            .find(|(_, d)| d.id == doc_id)
            .map(|(e, _)| *e)
    }

    fn line_height_px(&self) -> f32 {
        (self.settings.font_size * self.settings.line_height_ratio).round()
    }

    fn add_document(&mut self, doc: Document) -> Entity {
        let label = doc.tab_label();
        let entity = self.tab_model.insert().text(label).closable().activate().id();
        self.documents.insert(entity, doc);
        self.sync_tab_labels();
        entity
    }

    fn sync_tab_labels(&mut self) {
        let updates: Vec<(Entity, String)> = self
            .documents
            .iter()
            .map(|(&e, d)| (e, d.tab_label()))
            .collect();
        for (entity, label) in updates {
            self.tab_model.text_set(entity, label);
        }
    }

    fn update_title_task(&mut self) -> Task<Message> {
        let (header, window_title) = if let Some(doc) = self.active_doc() {
            let label = doc.tab_label();
            let win = format!("{label} — EditCOSMIC");
            (label, win)
        } else {
            ("EditCOSMIC".to_string(), "EditCOSMIC".to_string())
        };
        self.set_header_title(header);
        if let Some(id) = self.core.main_window_id() {
            self.set_window_title(window_title, id)
        } else {
            Task::none()
        }
    }

    fn refresh_find_matches(&mut self, preserve_index: bool) {
        let text = self.active_doc().map(|d| d.raw_text()).unwrap_or_default();
        self.find.update_matches(&text, preserve_index);
    }

    fn refresh_all_brackets(&mut self) {
        let enabled = self.settings.bracket_matching;
        for doc in self.documents.values_mut() {
            if enabled {
                doc.update_bracket_match();
            } else {
                doc.bracket_pair = None;
            }
        }
    }

    fn save_settings(&self) {
        self.settings.save();
    }

    fn jump_to_line_task(&self, line: usize) -> Task<Message> {
        let Some(doc) = self.active_doc() else {
            return Task::none();
        };
        let lh = self.line_height_px();
        let line_top = EDITOR_PAD_V + (line as f32) * lh;
        let line_bottom = line_top + lh;
        let view_top = doc.last_scroll_y;
        let view_bottom = view_top + self.viewport_height;

        if line_top < view_top {
            scrollable::scroll_to(
                doc.scroll_id.clone(),
                AbsoluteOffset {
                    x: None,
                    y: Some((line_top - lh).max(0.0)),
                },
            )
        } else if line_bottom > view_bottom && self.viewport_height > lh * 2.0 {
            scrollable::scroll_to(
                doc.scroll_id.clone(),
                AbsoluteOffset {
                    x: None,
                    y: Some((line_bottom - self.viewport_height + lh * 1.5).max(0.0)),
                },
            )
        } else {
            Task::none()
        }
    }

    fn focus_active_editor(&self) -> Task<Message> {
        if let Some(doc) = self.active_doc() {
            cosmic::iced::widget::operation::focus(doc.editor_id.clone())
        } else {
            Task::none()
        }
    }

    fn select_active_match(&mut self) -> Task<Message> {
        let Some(span) = self.find.active_span() else {
            return Task::none();
        };
        let Some(doc) = self.active_doc_mut() else {
            return Task::none();
        };
        doc.move_and_select(
            Position {
                line: span.start_line,
                column: span.start_col,
            },
            Some(Position {
                line: span.end_line,
                column: span.end_col,
            }),
        );
        self.jump_to_line_task(span.start_line)
    }

    fn remove_tab(&mut self, entity: Entity) -> Task<Message> {
        if !self.documents.contains_key(&entity) {
            return Task::none();
        }
        let pos = self.tab_model.position(entity);
        self.documents.remove(&entity);
        self.tab_model.remove(entity);

        if self.documents.is_empty() {
            self.untitled_counter += 1;
            let id = self.next_doc_id;
            self.next_doc_id += 1;
            let doc = Document::new_untitled(id, 1, self.settings.default_line_ending.to_line_end());
            self.add_document(doc);
        } else if let Some(p) = pos {
            let max_pos = self.tab_model.len().saturating_sub(1) as u16;
            self.tab_model.activate_position(p.min(max_pos));
        }

        self.refresh_find_matches(false);
        self.status_notice = None;
        self.update_title_task()
    }

    fn trigger_open_dialog(&self) -> Task<Message> {
        Task::perform(
            async {
                let text_filter = FileFilter::new("Text & Code Files")
                    .glob("*.txt")
                    .glob("*.md")
                    .glob("*.json")
                    .glob("*.toml")
                    .glob("*.yaml")
                    .glob("*.yml")
                    .glob("*.py")
                    .glob("*.rs")
                    .glob("*.sh")
                    .glob("*.bash")
                    .glob("*.html")
                    .glob("*.css")
                    .glob("*.js")
                    .glob("*.ts");
                let all_filter = FileFilter::new("All Files").glob("*");
                let dialog = file_chooser::open::Dialog::new()
                    .title("Open File")
                    .filter(all_filter)
                    .filter(text_filter);

                match dialog.open_files().await {
                    Ok(response) => {
                        let paths: Vec<PathBuf> = response
                            .urls()
                            .iter()
                            .filter_map(|u| u.to_file_path().ok())
                            .collect();
                        if paths.is_empty() {
                            Message::DialogCancelled
                        } else {
                            Message::FilesSelected(paths)
                        }
                    }
                    Err(_) => Message::DialogCancelled,
                }
            },
            cosmic::Action::App,
        )
    }

    fn load_file_task(path: PathBuf) -> Task<Message> {
        Task::perform(
            async move {
                let res = tokio::fs::read_to_string(&path)
                    .await
                    .map_err(|e| format!("Failed to open {}: {e}", path.display()));
                Message::FileLoaded(path, res)
            },
            cosmic::Action::App,
        )
    }

    fn trigger_save_as_dialog(
        &self,
        doc_id: u64,
        suggested_name: String,
        close_after: bool,
    ) -> Task<Message> {
        Task::perform(
            async move {
                let dialog = file_chooser::save::Dialog::new()
                    .title("Save File".to_string())
                    .file_name(suggested_name);
                match dialog.save_file().await {
                    Ok(response) => {
                        if let Some(path) = response.url().and_then(|u| u.to_file_path().ok()) {
                            if close_after {
                                Message::SaveAndCloseSelected(doc_id, path)
                            } else {
                                Message::SavePathSelected(doc_id, path)
                            }
                        } else {
                            Message::DialogCancelled
                        }
                    }
                    Err(_) => Message::DialogCancelled,
                }
            },
            cosmic::Action::App,
        )
    }

    fn write_file_task(
        doc_id: u64,
        path: PathBuf,
        serialized: String,
        normalized: String,
    ) -> Task<Message> {
        Task::perform(
            async move {
                let res = tokio::fs::write(&path, serialized.as_bytes())
                    .await
                    .map_err(|e| format!("Failed to save {}: {e}", path.display()));
                Message::SaveCompleted(doc_id, path, normalized, res)
            },
            cosmic::Action::App,
        )
    }

    fn save_active_document(&mut self, force_as: bool, close_after: bool) -> Task<Message> {
        let trim = self.settings.trim_trailing_whitespace;
        let final_nl = self.settings.ensure_final_newline;
        let Some(doc) = self.active_doc() else {
            return Task::none();
        };
        let doc_id = doc.id;
        let suggested = doc.title.clone();
        if force_as || doc.path.is_none() {
            return self.trigger_save_as_dialog(doc_id, suggested, close_after);
        }
        let path = doc.path.clone().unwrap();
        let (serialized, normalized) = doc.serialized_for_save_with(trim, final_nl);
        if close_after {
            self.close_after_save = Some(doc_id);
        }
        Self::write_file_task(doc_id, path, serialized, normalized)
    }

    fn save_doc_by_id(&mut self, doc_id: u64, close_after: bool) -> Task<Message> {
        let Some(entity) = self.entity_by_doc_id(doc_id) else {
            return Task::none();
        };
        self.tab_model.activate(entity);
        self.save_active_document(false, close_after)
    }

    /// Compact `⋯` overflow menu keeping the CotEditor unified toolbar completely uncluttered.
    fn build_overflow_menu(&self) -> Element<'_, Message> {
        let active_syntax = self.active_doc().map(|d| d.syntax).unwrap_or_default();

        let syntax_items: Vec<menu::Item<MenuCmd, &'static str>> = SyntaxMode::ALL
            .iter()
            .enumerate()
            .map(|(idx, mode)| {
                menu::Item::CheckBox(
                    mode.label(),
                    None,
                    *mode == active_syntax,
                    MenuCmd::SetSyntax(idx),
                )
            })
            .collect();

        let trigger = container(icon::from_name("open-menu-symbolic").size(16)).padding([4, 6]);

        menu::bar(vec![menu::Tree::with_children(
            RcElementWrapper::new(Element::from(trigger)),
            menu::items(
                &self.key_binds,
                vec![
                    menu::Item::Button("New Tab", None, MenuCmd::NewTab),
                    menu::Item::Button("Open…", None, MenuCmd::OpenFile),
                    menu::Item::Divider,
                    menu::Item::Button("Save", None, MenuCmd::SaveFile),
                    menu::Item::Button("Save As…", None, MenuCmd::SaveFileAs),
                    menu::Item::Divider,
                    menu::Item::Button("Undo", None, MenuCmd::Undo),
                    menu::Item::Button("Redo", None, MenuCmd::Redo),
                    menu::Item::Divider,
                    menu::Item::Button("Find…", None, MenuCmd::Find),
                    menu::Item::Button("Find & Replace…", None, MenuCmd::FindReplace),
                    menu::Item::Divider,
                    menu::Item::Folder("Syntax", syntax_items),
                    menu::Item::Folder(
                        "View",
                        vec![
                            menu::Item::CheckBox(
                                "Line Numbers",
                                None,
                                self.settings.show_line_numbers,
                                MenuCmd::ToggleLineNumbers,
                            ),
                            menu::Item::CheckBox(
                                "Word Wrap",
                                None,
                                self.settings.word_wrap,
                                MenuCmd::ToggleWordWrap,
                            ),
                            menu::Item::CheckBox(
                                "Document Inspector",
                                None,
                                self.show_inspector,
                                MenuCmd::ToggleInspector,
                            ),
                            menu::Item::Divider,
                            menu::Item::Button("Zoom In", None, MenuCmd::ZoomIn),
                            menu::Item::Button("Zoom Out", None, MenuCmd::ZoomOut),
                            menu::Item::Button("Reset Zoom", None, MenuCmd::ZoomReset),
                        ],
                    ),
                    menu::Item::Divider,
                    menu::Item::Button("Settings…", None, MenuCmd::OpenSettings),
                    menu::Item::Divider,
                    menu::Item::Button("Close Tab", None, MenuCmd::CloseTab),
                    menu::Item::Button("Quit", None, MenuCmd::Quit),
                ],
            ),
        )])
        .item_height(ItemHeight::Dynamic(30))
        .item_width(ItemWidth::Uniform(215))
        .spacing(0.0)
        .into()
    }

    /// Slim 28px CotEditor-style flat tab bar (only displayed when 2+ tabs are open).
    fn view_tab_bar(&self) -> Element<'_, Message> {
        let active_entity = self.active_entity();
        let entities: Vec<Entity> = self.tab_model.iter().collect();

        let mut bar_row = row![].height(Length::Fixed(28.0)).width(Length::Fill);

        for (i, entity) in entities.iter().enumerate() {
            let Some(doc) = self.documents.get(entity) else {
                continue;
            };
            let is_active = Some(*entity) == active_entity;
            let e = *entity;

            if i > 0 {
                bar_row = bar_row.push(
                    container(space().width(1.0).height(Length::Fill))
                        .class(cosmic::theme::Container::custom(style::hairline_style)),
                );
            }

            let dot = if doc.dirty { "• " } else { "" };
            let title = text::body(format!("{dot}{}", doc.title)).size(12.0);

            let close_btn = button::custom(icon::from_name("window-close-symbolic").size(12))
                .padding([2, 3])
                .class(style::quiet_pill_class(false, 4.0))
                .on_press(Message::TabCloseRequested(e));

            let inner = row![space::horizontal(), title, space::horizontal(), close_btn]
                .spacing(4)
                .padding([0, 6])
                .align_y(Vertical::Center)
                .width(Length::Fill)
                .height(Length::Fill);

            let tab_btn = button::custom(inner)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(0)
                .class(style::tab_button_class(is_active))
                .on_press(Message::TabSelected(e));

            bar_row = bar_row.push(tab_btn);
        }

        bar_row = bar_row
            .push(
                container(space().width(1.0).height(Length::Fill))
                    .class(cosmic::theme::Container::custom(style::hairline_style)),
            )
            .push(
                button::custom(
                    container(icon::from_name("list-add-symbolic").size(13))
                        .width(Length::Fixed(30.0))
                        .height(Length::Fill)
                        .align_x(Horizontal::Center)
                        .align_y(Vertical::Center),
                )
                .padding(0)
                .height(Length::Fill)
                .class(style::tab_button_class(false))
                .on_press(Message::NewTab),
            );

        let strip = container(bar_row)
            .width(Length::Fill)
            .class(cosmic::theme::Container::custom(style::tab_strip_style));

        let divider = container(space().height(1.0))
            .width(Length::Fill)
            .class(cosmic::theme::Container::custom(style::hairline_style));

        column![strip, divider].width(Length::Fill).into()
    }

    /// CotEditor-style compact top-sliding Find & Replace strip.
    fn view_find_bar(&self) -> Element<'_, Message> {
        let match_label = self.find.status_label();
        let has_regex_error = self.find.regex_error.is_some();

        let toggle_replace_btn = button::custom(
            icon::from_name(if self.find.show_replace {
                "pan-down-symbolic"
            } else {
                "pan-end-symbolic"
            })
            .size(13),
        )
        .padding([3, 4])
        .class(style::quiet_pill_class(false, 4.0))
        .on_press(Message::ToggleReplaceRow);

        let find_input = text_input("Find", &self.find.query)
            .id(self.find_input_id.clone())
            .on_input(Message::FindQueryChanged)
            .on_submit(Message::FindNext)
            .size(12.5)
            .padding([3, 8])
            .width(Length::Fixed(230.0));

        let case_btn = button::custom(text::body("Aa").size(11.5))
            .padding([3, 7])
            .class(style::quiet_pill_class(self.find.case_sensitive, 5.0))
            .on_press(Message::ToggleCaseSensitive);

        let regex_btn = button::custom(text::body(".*").size(11.5))
            .padding([3, 7])
            .class(style::quiet_pill_class(self.find.use_regex, 5.0))
            .on_press(Message::ToggleRegex);

        let prev_btn = button::custom(icon::from_name("go-up-symbolic").size(13))
            .padding([3, 5])
            .class(style::quiet_pill_class(false, 4.0))
            .on_press(Message::FindPrev);

        let next_btn = button::custom(icon::from_name("go-down-symbolic").size(13))
            .padding([3, 5])
            .class(style::quiet_pill_class(false, 4.0))
            .on_press(Message::FindNext);

        let count_text = text::body(match_label)
            .size(11.5)
            .class(if has_regex_error {
                cosmic::theme::Text::Accent
            } else {
                cosmic::theme::Text::Default
            });

        let done_btn = button::custom(text::body("Done").size(11.5))
            .padding([3, 8])
            .class(style::subtle_outlined_class())
            .on_press(Message::CloseFind);

        let find_row = row![
            toggle_replace_btn,
            find_input,
            case_btn,
            regex_btn,
            prev_btn,
            next_btn,
            count_text,
            space::horizontal(),
            done_btn,
        ]
        .spacing(5)
        .align_y(Vertical::Center);

        let content: Element<'_, Message> = if self.find.show_replace {
            let replace_input = text_input("Replace", &self.find.replace_with)
                .id(self.replace_input_id.clone())
                .on_input(Message::ReplaceQueryChanged)
                .on_submit(Message::ReplaceOne)
                .size(12.5)
                .padding([3, 8])
                .width(Length::Fixed(230.0));

            let replace_btn = button::custom(text::body("Replace").size(11.5))
                .padding([3, 10])
                .class(style::subtle_outlined_class())
                .on_press(Message::ReplaceOne);

            let replace_all_btn = button::custom(text::body("All").size(11.5))
                .padding([3, 10])
                .class(style::subtle_outlined_class())
                .on_press(Message::ReplaceAll);

            let replace_row = row![space().width(26.0), replace_input, replace_btn, replace_all_btn]
                .spacing(5)
                .align_y(Vertical::Center);

            column![find_row, replace_row].spacing(5).into()
        } else {
            find_row.into()
        };

        let bar = container(content)
            .width(Length::Fill)
            .padding([6, 12])
            .class(cosmic::theme::Container::custom(style::chrome_bar_style));

        let divider = container(space().height(1.0))
            .width(Length::Fill)
            .class(cosmic::theme::Container::custom(style::hairline_style));

        column![bar, divider].width(Length::Fill).into()
    }

    /// Signature CotEditor right-side Document Inspector panel (`Ctrl+I`).
    fn view_inspector(&self) -> Element<'_, Message> {
        let Some(doc) = self.active_doc() else {
            return container(space()).into();
        };

        let section_header = |title: &'static str| -> Element<'_, Message> {
            text::body(title).size(10.5).into()
        };

        let kv = |k: &'static str, v: String| -> Element<'_, Message> {
            row![text::body(k).size(11.5), space::horizontal(), text::body(v).size(11.5)]
                .align_y(Vertical::Center)
                .width(Length::Fill)
                .into()
        };

        let sep = || -> Element<'_, Message> {
            container(space().height(1.0))
                .width(Length::Fill)
                .class(cosmic::theme::Container::custom(style::hairline_style))
                .into()
        };

        let (ln, col) = doc.display_cursor();
        let le_toggle = button::custom(text::body(doc.line_ending.label()).size(11.5))
            .padding([2, 8])
            .class(style::subtle_outlined_class())
            .on_press(Message::ToggleLineEnding);

        let line_num_toggle = button::custom(
            text::body(if self.settings.show_line_numbers {
                "On"
            } else {
                "Off"
            })
            .size(11.5),
        )
        .padding([2, 8])
        .class(style::quiet_pill_class(self.settings.show_line_numbers, 5.0))
        .on_press(Message::ToggleLineNumbers);

        let wrap_toggle = button::custom(
            text::body(if self.settings.word_wrap { "On" } else { "Off" }).size(11.5),
        )
        .padding([2, 8])
        .class(style::quiet_pill_class(self.settings.word_wrap, 5.0))
        .on_press(Message::ToggleWordWrap);

        let zoom_controls = row![
            button::custom(text::body("−").size(12.0))
                .padding([1, 7])
                .class(style::subtle_outlined_class())
                .on_press(Message::ZoomOut),
            text::body(format!("{} px", self.settings.font_size as i32)).size(11.5),
            button::custom(text::body("+").size(12.0))
                .padding([1, 7])
                .class(style::subtle_outlined_class())
                .on_press(Message::ZoomIn),
        ]
        .spacing(6)
        .align_y(Vertical::Center);

        let settings_btn = button::custom(
            row![
                icon::from_name("preferences-system-symbolic").size(13),
                text::body("Open Settings…").size(11.5),
            ]
            .spacing(6)
            .align_y(Vertical::Center),
        )
        .padding([5, 10])
        .width(Length::Fill)
        .class(style::subtle_outlined_class())
        .on_press(Message::OpenSettings);

        let body = column![
            section_header("DOCUMENT"),
            kv("Name", doc.title.clone()),
            kv("Size", doc.formatted_byte_size()),
            text::body(doc.folder_display()).size(10.5),
            sep(),
            section_header("MODE"),
            kv("Theme", self.settings.theme.label().to_string()),
            kv("Syntax", doc.syntax.label().to_string()),
            kv("Encoding", doc.encoding.to_string()),
            row![text::body("Line Ending").size(11.5), space::horizontal(), le_toggle]
                .align_y(Vertical::Center)
                .width(Length::Fill),
            sep(),
            section_header("COUNTS"),
            kv("Lines", format!("{}", doc.stats.lines)),
            kv("Words", format!("{}", doc.stats.words)),
            kv("Characters", format!("{}", doc.stats.chars)),
            kv("Cursor", format!("Ln {ln}, Col {col}")),
            sep(),
            section_header("EDITOR"),
            row![
                text::body("Line Numbers").size(11.5),
                space::horizontal(),
                line_num_toggle,
            ]
            .align_y(Vertical::Center)
            .width(Length::Fill),
            row![
                text::body("Word Wrap").size(11.5),
                space::horizontal(),
                wrap_toggle,
            ]
            .align_y(Vertical::Center)
            .width(Length::Fill),
            row![
                text::body("Font Size").size(11.5),
                space::horizontal(),
                zoom_controls,
            ]
            .align_y(Vertical::Center)
            .width(Length::Fill),
            sep(),
            settings_btn,
        ]
        .spacing(8)
        .padding([14, 14])
        .width(Length::Fill);

        let panel = container(cosmic_scrollable(body).width(Length::Fill).height(Length::Fill))
            .width(Length::Fixed(INSPECTOR_WIDTH))
            .height(Length::Fill)
            .class(cosmic::theme::Container::custom(style::inspector_style));

        let v_divider = container(space().width(1.0).height(Length::Fill))
            .class(cosmic::theme::Container::custom(style::hairline_style));

        row![v_divider, panel].height(Length::Fill).into()
    }

    /// Sleek CotEditor-style Settings overlay sheet (`Ctrl+,`).
    fn view_settings_modal(&self) -> Element<'_, Message> {
        let system_is_dark = self.core.system_theme().theme_type.is_dark();

        let h_sep = || -> Element<'_, Message> {
            container(space().height(1.0))
                .width(Length::Fill)
                .class(cosmic::theme::Container::custom(style::hairline_style))
                .into()
        };

        let header = container(
            row![
                text::body("Settings").size(14.0),
                space::horizontal(),
                button::custom(text::body("Reset Defaults").size(11.5))
                    .padding([4, 10])
                    .class(style::quiet_pill_class(false, 5.0))
                    .on_press(Message::ResetSettings),
                button::custom(text::body("Done").size(12.0))
                    .padding([4, 12])
                    .class(style::subtle_outlined_class())
                    .on_press(Message::CloseSettings),
            ]
            .spacing(8)
            .align_y(Vertical::Center),
        )
        .width(Length::Fill)
        .padding([10, 16])
        .class(cosmic::theme::Container::custom(style::chrome_bar_style));

        let nav_item = |cat: SettingsCategory, label: &'static str, icon_name: &'static str| -> Element<'_, Message> {
            let active = self.settings_category == cat;
            button::custom(
                row![
                    icon::from_name(icon_name).size(15),
                    text::body(label).size(12.5),
                ]
                .spacing(8)
                .align_y(Vertical::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .class(style::quiet_pill_class(active, 6.0))
            .on_press(Message::SelectSettingsCategory(cat))
            .into()
        };

        let sidebar = container(
            column![
                nav_item(SettingsCategory::Appearance, "Appearance", "preferences-desktop-theme-symbolic"),
                nav_item(SettingsCategory::Editing, "Editing", "document-edit-symbolic"),
                nav_item(SettingsCategory::Files, "Files", "document-save-symbolic"),
            ]
            .spacing(4)
            .padding([12, 10]),
        )
        .width(Length::Fixed(158.0))
        .height(Length::Fill)
        .class(cosmic::theme::Container::custom(style::inspector_style));

        let v_sep = container(space().width(1.0).height(Length::Fill))
            .class(cosmic::theme::Container::custom(style::hairline_style));

        let toggle_row = |label: &'static str, desc: &'static str, on: bool, msg: Message| -> Element<'_, Message> {
            row![
                column![
                    text::body(label).size(12.5),
                    text::body(desc).size(10.5),
                ]
                .spacing(2)
                .width(Length::Fill),
                button::custom(text::body(if on { "On" } else { "Off" }).size(11.5))
                    .padding([4, 12])
                    .class(style::quiet_pill_class(on, 6.0))
                    .on_press(msg),
            ]
            .spacing(12)
            .align_y(Vertical::Center)
            .width(Length::Fill)
            .into()
        };

        let right_content: Element<'_, Message> = match self.settings_category {
            SettingsCategory::Appearance => {
                // Build a balanced 3×4 grid of live theme swatch cards.
                let mut theme_grid = column![].spacing(8).width(Length::Fill);
                for chunk in EditorTheme::ALL.chunks(3) {
                    let mut r = row![].spacing(8).width(Length::Fill);
                    for &theme_opt in chunk {
                        let selected = self.settings.theme == theme_opt;
                        let (canvas, accent, kw, st) = theme_opt.swatch_colors(system_is_dark);
                        let border_col = cosmic::iced::Color::from_rgba(0.5, 0.5, 0.5, 0.28);

                        let preview = container(
                            column![
                                row![
                                    container(space().width(22.0).height(4.0))
                                        .class(cosmic::theme::Container::custom(move |_| {
                                            style::swatch_bar_style(kw)
                                        })),
                                    container(space().width(32.0).height(4.0))
                                        .class(cosmic::theme::Container::custom(move |_| {
                                            style::swatch_bar_style(accent)
                                        })),
                                ]
                                .spacing(4),
                                row![
                                    container(space().width(14.0).height(4.0))
                                        .class(cosmic::theme::Container::custom(move |_| {
                                            style::swatch_bar_style(accent)
                                        })),
                                    container(space().width(42.0).height(4.0))
                                        .class(cosmic::theme::Container::custom(move |_| {
                                            style::swatch_bar_style(st)
                                        })),
                                ]
                                .spacing(4),
                                container(space().width(36.0).height(4.0))
                                    .class(cosmic::theme::Container::custom(move |_| {
                                        style::swatch_bar_style(st)
                                    })),
                            ]
                            .spacing(5),
                        )
                        .width(Length::Fill)
                        .padding([8, 9])
                        .class(cosmic::theme::Container::custom(move |_| {
                            style::swatch_box_style(canvas, border_col)
                        }));

                        let card = button::custom(
                            column![
                                preview,
                                text::body(theme_opt.label()).size(11.0),
                            ]
                            .spacing(5)
                            .align_x(Horizontal::Center)
                            .width(Length::Fill),
                        )
                        .padding(6)
                        .width(Length::Fill)
                        .class(style::theme_card_class(selected))
                        .on_press(Message::SetTheme(theme_opt));

                        r = r.push(card);
                    }
                    theme_grid = theme_grid.push(r);
                }

                let spacing_pills = [
                    (1.25f32, "Compact"),
                    (1.52f32, "Normal"),
                    (1.75f32, "Relaxed"),
                    (2.0f32, "Double"),
                ]
                .into_iter()
                .fold(row![].spacing(4), |r, (val, label)| {
                    let active = (self.settings.line_height_ratio - val).abs() < 0.05;
                    r.push(
                        button::custom(text::body(label).size(11.5))
                            .padding([4, 8])
                            .class(style::quiet_pill_class(active, 5.0))
                            .on_press(Message::SetLineHeight(val)),
                    )
                });

                let font_controls = row![
                    button::custom(text::body("−").size(13.0))
                        .padding([2, 9])
                        .class(style::subtle_outlined_class())
                        .on_press(Message::ZoomOut),
                    text::body(format!("{} px", self.settings.font_size as i32)).size(12.0),
                    button::custom(text::body("+").size(13.0))
                        .padding([2, 9])
                        .class(style::subtle_outlined_class())
                        .on_press(Message::ZoomIn),
                    button::custom(text::body("Reset").size(11.0))
                        .padding([3, 8])
                        .class(style::quiet_pill_class(false, 5.0))
                        .on_press(Message::ZoomReset),
                ]
                .spacing(6)
                .align_y(Vertical::Center);

                column![
                    text::body("THEME").size(10.5),
                    theme_grid,
                    h_sep(),
                    row![
                        text::body("Font Size").size(12.5),
                        space::horizontal(),
                        font_controls,
                    ]
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                    row![
                        text::body("Line Spacing").size(12.5),
                        space::horizontal(),
                        spacing_pills,
                    ]
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                    h_sep(),
                    toggle_row(
                        "Line Numbers",
                        "Show the line number gutter beside the editor",
                        self.settings.show_line_numbers,
                        Message::ToggleLineNumbers,
                    ),
                    toggle_row(
                        "Highlight Active Line",
                        "Subtly emphasize the current line number",
                        self.settings.highlight_current_line,
                        Message::ToggleHighlightCurrentLine,
                    ),
                    toggle_row(
                        "Show Status Bar",
                        "Display cursor position, counts, and syntax mode",
                        self.settings.show_status_bar,
                        Message::ToggleShowStatusBar,
                    ),
                ]
                .spacing(12)
                .padding([16, 18])
                .width(Length::Fill)
                .into()
            }

            SettingsCategory::Editing => {
                let indent_pills = row![
                    button::custom(text::body("Spaces").size(11.5))
                        .padding([4, 10])
                        .class(style::quiet_pill_class(self.settings.use_spaces, 5.0))
                        .on_press(Message::SetUseSpaces(true)),
                    button::custom(text::body("Tabs").size(11.5))
                        .padding([4, 10])
                        .class(style::quiet_pill_class(!self.settings.use_spaces, 5.0))
                        .on_press(Message::SetUseSpaces(false)),
                ]
                .spacing(4);

                let tab_width_pills = [2u8, 4, 8].into_iter().fold(row![].spacing(4), |r, w| {
                    r.push(
                        button::custom(text::body(format!("{w}")).size(11.5))
                            .padding([4, 10])
                            .class(style::quiet_pill_class(self.settings.tab_width == w, 5.0))
                            .on_press(Message::SetTabWidth(w)),
                    )
                });

                column![
                    text::body("WRITING & CODE").size(10.5),
                    toggle_row(
                        "Soft Word Wrap",
                        "Wrap long lines to fit the window width",
                        self.settings.word_wrap,
                        Message::ToggleWordWrap,
                    ),
                    toggle_row(
                        "Auto-Indent on Enter",
                        "Preserve leading indentation and indent after {, (, [, or :",
                        self.settings.auto_indent,
                        Message::ToggleAutoIndent,
                    ),
                    toggle_row(
                        "Bracket Matching",
                        "Highlight matching (), [], and {} around the cursor",
                        self.settings.bracket_matching,
                        Message::ToggleBracketMatching,
                    ),
                    toggle_row(
                        "Auto-Close Brackets & Quotes",
                        "Automatically insert closing pair for (), [], {}, \"\", ''",
                        self.settings.auto_close_pairs,
                        Message::ToggleAutoClosePairs,
                    ),
                    h_sep(),
                    text::body("INDENTATION").size(10.5),
                    row![
                        column![
                            text::body("Indent Using").size(12.5),
                            text::body("Insert spaces or tab characters on Tab").size(10.5),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        indent_pills,
                    ]
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                    row![
                        column![
                            text::body("Tab Width").size(12.5),
                            text::body("Number of spaces per indent level").size(10.5),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        tab_width_pills,
                    ]
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                ]
                .spacing(12)
                .padding([16, 18])
                .width(Length::Fill)
                .into()
            }

            SettingsCategory::Files => {
                let le_pills = row![
                    button::custom(text::body("LF (Unix)").size(11.5))
                        .padding([4, 10])
                        .class(style::quiet_pill_class(
                            self.settings.default_line_ending == DefaultLineEnding::Lf,
                            5.0,
                        ))
                        .on_press(Message::SetDefaultLineEnding(DefaultLineEnding::Lf)),
                    button::custom(text::body("CRLF (Windows)").size(11.5))
                        .padding([4, 10])
                        .class(style::quiet_pill_class(
                            self.settings.default_line_ending == DefaultLineEnding::CrLf,
                            5.0,
                        ))
                        .on_press(Message::SetDefaultLineEnding(DefaultLineEnding::CrLf)),
                ]
                .spacing(4);

                let config_location = Settings::config_path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "~/.config/editcosmic/settings.json".to_string());

                column![
                    text::body("NEW FILES").size(10.5),
                    row![
                        column![
                            text::body("Default Line Ending").size(12.5),
                            text::body("Used when creating new untitled documents").size(10.5),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        le_pills,
                    ]
                    .align_y(Vertical::Center)
                    .width(Length::Fill),
                    h_sep(),
                    text::body("ON SAVE").size(10.5),
                    toggle_row(
                        "Trim Trailing Whitespace",
                        "Remove trailing spaces and tabs at the end of lines when saving",
                        self.settings.trim_trailing_whitespace,
                        Message::ToggleTrimTrailingWhitespace,
                    ),
                    toggle_row(
                        "Ensure Final Newline",
                        "Append a trailing newline to non-empty files on save",
                        self.settings.ensure_final_newline,
                        Message::ToggleEnsureFinalNewline,
                    ),
                    h_sep(),
                    text::body("SAFETY").size(10.5),
                    toggle_row(
                        "Confirm Unsaved Close",
                        "Prompt before closing tabs or quitting with unsaved edits",
                        self.settings.confirm_unsaved_close,
                        Message::ToggleConfirmUnsavedClose,
                    ),
                    h_sep(),
                    text::body(format!("Saved to: {config_location}")).size(10.5),
                ]
                .spacing(12)
                .padding([16, 18])
                .width(Length::Fill)
                .into()
            }
        };

        let body = row![
            sidebar,
            v_sep,
            cosmic_scrollable(right_content)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .height(Length::Fill);

        let card = container(column![header, h_sep(), body].height(Length::Fill))
            .width(Length::Fixed(700.0))
            .height(Length::Fixed(480.0))
            .class(cosmic::theme::Container::custom(style::settings_card_style));

        container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .padding(24)
            .class(cosmic::theme::Container::custom(style::modal_backdrop_style))
            .into()
    }

    /// Ultra-slim 24px quiet CotEditor bottom status bar.
    fn view_status_bar(&self) -> Element<'_, Message> {
        let Some(doc) = self.active_doc() else {
            return container(space()).into();
        };

        let (ln, col) = doc.display_cursor();
        let sel = doc.selection_char_count();
        let cursor_label = if sel > 0 {
            format!("Ln {ln}, Col {col}  ({sel} sel)")
        } else {
            format!("Ln {ln}, Col {col}")
        };

        let indent_label = if self.settings.use_spaces {
            format!("Spaces: {}", self.settings.tab_width)
        } else {
            format!("Tabs: {}", self.settings.tab_width)
        };

        let stats_label = format!(
            "Lines: {}   Words: {}   Chars: {}",
            doc.stats.lines, doc.stats.words, doc.stats.chars
        );

        let notice = self.status_notice.as_deref().unwrap_or("");
        let bracket_hint = if self.settings.bracket_matching {
            if let Some([_, other]) = doc.bracket_pair {
                let ch = doc
                    .content
                    .line(other.0)
                    .and_then(|l| l.text.get(other.1..).and_then(|s| s.chars().next()))
                    .unwrap_or(' ');
                format!("Match '{ch}' Ln {}", other.0 + 1)
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let le_btn = button::custom(text::body(doc.line_ending.label()).size(11.0))
            .padding([2, 6])
            .class(style::quiet_pill_class(false, 4.0))
            .on_press(Message::ToggleLineEnding);

        let active_syntax = doc.syntax;
        let syntax_items: Vec<menu::Item<MenuCmd, &'static str>> = SyntaxMode::ALL
            .iter()
            .enumerate()
            .map(|(idx, mode)| {
                menu::Item::CheckBox(
                    mode.label(),
                    None,
                    *mode == active_syntax,
                    MenuCmd::SetSyntax(idx),
                )
            })
            .collect();

        let syntax_trigger = container(
            row![
                text::body(active_syntax.label()).size(11.0),
                text::body(" ▾").size(10.0),
            ]
            .align_y(Vertical::Center),
        )
        .padding([2, 6]);

        let syntax_popup = menu::bar(vec![menu::Tree::with_children(
            RcElementWrapper::new(Element::from(syntax_trigger)),
            menu::items(&self.key_binds, syntax_items),
        )])
        .item_height(ItemHeight::Dynamic(26))
        .item_width(ItemWidth::Uniform(150))
        .spacing(0.0);

        let tick = || -> Element<'_, Message> {
            container(space().width(1.0).height(12.0))
                .class(cosmic::theme::Container::custom(style::hairline_style))
                .into()
        };

        let bar = row![
            text::body(cursor_label).size(11.0),
            tick(),
            text::body(stats_label).size(11.0),
            space::horizontal(),
            text::body(bracket_hint).size(11.0),
            text::body(notice).size(11.0),
            tick(),
            text::body(indent_label).size(11.0),
            tick(),
            le_btn,
            tick(),
            text::body(doc.encoding).size(11.0),
            tick(),
            syntax_popup,
        ]
        .spacing(8)
        .align_y(Vertical::Center);

        let divider = container(space().height(1.0))
            .width(Length::Fill)
            .class(cosmic::theme::Container::custom(style::hairline_style));

        let strip = container(bar)
            .width(Length::Fill)
            .height(Length::Fixed(24.0))
            .padding([0, 10])
            .align_y(Vertical::Center)
            .class(cosmic::theme::Container::custom(style::chrome_bar_style));

        column![divider, strip].width(Length::Fill).into()
    }
}

impl Application for EditCosmicApp {
    type Executor = executor::Default;
    type Flags = Flags;
    type Message = Message;

    const APP_ID: &'static str = APP_ID;

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(mut core: Core, flags: Self::Flags) -> (Self, Task<Self::Message>) {
        core.window.content_container = false;
        let settings = Settings::load();
        style::set_active_theme(settings.theme);

        let mut app = Self {
            core,
            tab_model: SingleSelectModel::builder().build(),
            documents: HashMap::new(),
            next_doc_id: 1,
            untitled_counter: 0,
            settings,
            show_inspector: false,
            show_settings: false,
            settings_category: SettingsCategory::Appearance,
            find: FindState::new(),
            find_input_id: cosmic::iced::widget::Id::unique(),
            replace_input_id: cosmic::iced::widget::Id::unique(),
            pending_close: None,
            close_after_save: None,
            quit_after_save: false,
            status_notice: None,
            key_binds: build_key_binds(),
            viewport_height: 600.0,
        };

        let mut tasks = Vec::new();
        let started_empty = flags.files.is_empty();
        if started_empty {
            app.untitled_counter += 1;
            let id = app.next_doc_id;
            app.next_doc_id += 1;
            let doc = Document::new_untitled(id, 1, app.settings.default_line_ending.to_line_end());
            app.add_document(doc);
        } else {
            for path in flags.files {
                tasks.push(Self::load_file_task(path));
            }
        }

        tasks.push(app.update_title_task());
        if started_empty {
            tasks.push(app.focus_active_editor());
        }
        (app, Task::batch(tasks))
    }

    fn header_start(&self) -> Vec<Element<'_, Self::Message>> {
        vec![
            button::custom(icon::from_name("list-add-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(false))
                .on_press(Message::NewTab)
                .into(),
            button::custom(icon::from_name("document-open-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(false))
                .on_press(Message::OpenFileDialog)
                .into(),
            self.build_overflow_menu(),
        ]
    }

    fn header_end(&self) -> Vec<Element<'_, Self::Message>> {
        vec![
            button::custom(icon::from_name("edit-find-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(self.find.visible))
                .on_press(Message::ToggleFind)
                .into(),
            button::custom(icon::from_name("view-list-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(self.settings.show_line_numbers))
                .on_press(Message::ToggleLineNumbers)
                .into(),
            button::custom(icon::from_name("view-wrapped-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(self.settings.word_wrap))
                .on_press(Message::ToggleWordWrap)
                .into(),
            button::custom(icon::from_name("dialog-information-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(self.show_inspector))
                .on_press(Message::ToggleInspector)
                .into(),
            button::custom(icon::from_name("preferences-system-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(self.show_settings))
                .on_press(Message::OpenSettings)
                .into(),
            button::custom(icon::from_name("document-save-symbolic").size(16))
                .padding([5, 6])
                .class(style::toolbar_icon_class(
                    self.active_doc().is_some_and(|d| d.dirty),
                ))
                .on_press(Message::SaveFile)
                .into(),
        ]
    }

    fn on_close_requested(&self, _id: window::Id) -> Option<Self::Message> {
        Some(Message::CloseWindowRequested)
    }

    fn dialog(&self) -> Option<Element<'_, Self::Message>> {
        let pending = self.pending_close.as_ref()?;
        let body = match pending {
            PendingClose::Tab(entity) => {
                let name = self
                    .documents
                    .get(entity)
                    .map(|d| d.title.as_str())
                    .unwrap_or("this document");
                format!("\"{name}\" has unsaved changes. Save before closing?")
            }
            PendingClose::Quit(ids) => {
                if ids.len() == 1 {
                    let name = ids
                        .first()
                        .and_then(|id| self.entity_by_doc_id(*id))
                        .and_then(|e| self.documents.get(&e))
                        .map(|d| d.title.as_str())
                        .unwrap_or("a document");
                    format!("\"{name}\" has unsaved changes. Save before quitting?")
                } else {
                    format!(
                        "{} open documents have unsaved changes. Save before quitting?",
                        ids.len()
                    )
                }
            }
        };

        let dlg = dialog()
            .title("Unsaved Changes")
            .body(body)
            .primary_action(button::suggested("Save").on_press(Message::DialogSave))
            .secondary_action(button::destructive("Don't Save").on_press(Message::DialogDiscard))
            .tertiary_action(button::standard("Cancel").on_press(Message::DialogCancel));

        Some(dlg.into())
    }

    fn subscription(&self) -> Subscription<Self::Message> {
        event::listen_with(|event, _status, _window| match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key, modifiers, ..
            }) => match_global_shortcut(&key, modifiers),
            _ => None,
        })
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::EditorAction(action) => {
                let auto_indent = self.settings.auto_indent;
                let indent_unit = self.settings.indent_string();
                let bracket_matching = self.settings.bracket_matching;
                let auto_close = self.settings.auto_close_pairs;

                let mut edited = false;
                let mut moved_line = None;
                if let Some(doc) = self.active_doc_mut() {
                    let prev_line = doc.cursor_position().line;

                    if auto_close && doc.content.selection().is_none() {
                        if let Action::Edit(Edit::Insert(ch)) = action {
                            let pair = match ch {
                                '(' => Some(('(', ')')),
                                '[' => Some(('[', ']')),
                                '{' => Some(('{', '}')),
                                '"' => Some(('"', '"')),
                                '\'' => Some(('\'', '\'')),
                                _ => None,
                            };
                            if let Some((open, close)) = pair {
                                doc.insert_pair(open, close, bracket_matching);
                                edited = true;
                            } else {
                                edited = doc.perform_action(
                                    action,
                                    auto_indent,
                                    &indent_unit,
                                    bracket_matching,
                                );
                            }
                        } else {
                            edited = doc.perform_action(
                                action,
                                auto_indent,
                                &indent_unit,
                                bracket_matching,
                            );
                        }
                    } else {
                        edited = doc.perform_action(
                            action,
                            auto_indent,
                            &indent_unit,
                            bracket_matching,
                        );
                    }

                    let cur_line = doc.cursor_position().line;
                    if edited || cur_line != prev_line {
                        moved_line = Some(cur_line);
                    }
                }
                let mut tasks = Vec::new();
                if edited {
                    self.status_notice = None;
                    self.sync_tab_labels();
                    if self.find.visible {
                        self.refresh_find_matches(true);
                    }
                    tasks.push(self.update_title_task());
                }
                if let Some(line) = moved_line {
                    tasks.push(self.jump_to_line_task(line));
                }
                if !tasks.is_empty() {
                    return Task::batch(tasks);
                }
            }

            Message::InsertTab => {
                let indent_unit = self.settings.indent_string();
                let auto_indent = self.settings.auto_indent;
                let bm = self.settings.bracket_matching;
                if let Some(doc) = self.active_doc_mut() {
                    doc.push_undo_snapshot();
                    for ch in indent_unit.chars() {
                        doc.perform_action(
                            Action::Edit(Edit::Insert(ch)),
                            auto_indent,
                            &indent_unit,
                            bm,
                        );
                    }
                }
                self.sync_tab_labels();
                if self.find.visible {
                    self.refresh_find_matches(true);
                }
                return self.update_title_task();
            }

            Message::Unindent => {
                let indent_unit = self.settings.indent_string();
                let auto_indent = self.settings.auto_indent;
                let bm = self.settings.bracket_matching;
                if let Some(doc) = self.active_doc_mut() {
                    doc.perform_action(Action::Edit(Edit::Unindent), auto_indent, &indent_unit, bm);
                }
                self.sync_tab_labels();
                return self.update_title_task();
            }

            Message::TabSelected(entity) => {
                if self.documents.contains_key(&entity) {
                    self.tab_model.activate(entity);
                    self.status_notice = None;
                    if self.find.visible {
                        self.refresh_find_matches(false);
                    }
                    return Task::batch([self.update_title_task(), self.focus_active_editor()]);
                }
            }

            Message::TabCloseRequested(target) => {
                let entity = if self.documents.contains_key(&target) {
                    target
                } else {
                    match self.active_entity() {
                        Some(e) => e,
                        None => return Task::none(),
                    }
                };
                let is_dirty = self.documents.get(&entity).is_some_and(|d| d.dirty);
                if is_dirty && self.settings.confirm_unsaved_close {
                    self.pending_close = Some(PendingClose::Tab(entity));
                    return Task::none();
                }
                return self.remove_tab(entity);
            }

            Message::NextTab => {
                let len = self.tab_model.len();
                if len > 1 {
                    if let Some(entity) = self.active_entity() {
                        let cur = self.tab_model.position(entity).unwrap_or(0) as usize;
                        let next = ((cur + 1) % len) as u16;
                        self.tab_model.activate_position(next);
                        if self.find.visible {
                            self.refresh_find_matches(false);
                        }
                        return self.update_title_task();
                    }
                }
            }

            Message::PrevTab => {
                let len = self.tab_model.len();
                if len > 1 {
                    if let Some(entity) = self.active_entity() {
                        let cur = self.tab_model.position(entity).unwrap_or(0) as usize;
                        let prev = ((cur + len - 1) % len) as u16;
                        self.tab_model.activate_position(prev);
                        if self.find.visible {
                            self.refresh_find_matches(false);
                        }
                        return self.update_title_task();
                    }
                }
            }

            Message::NewTab => {
                self.untitled_counter += 1;
                let id = self.next_doc_id;
                self.next_doc_id += 1;
                let doc = Document::new_untitled(
                    id,
                    self.untitled_counter,
                    self.settings.default_line_ending.to_line_end(),
                );
                self.add_document(doc);
                self.status_notice = None;
                return Task::batch([self.update_title_task(), self.focus_active_editor()]);
            }

            Message::JumpToLine(line) => {
                if let Some(doc) = self.active_doc_mut() {
                    doc.move_and_select(Position { line, column: 0 }, None);
                }
                return Task::batch([self.jump_to_line_task(line), self.focus_active_editor()]);
            }

            Message::EditorScrolled(vp) => {
                let h = vp.bounds().height;
                if h > 0.0 {
                    self.viewport_height = h;
                }
                let y = vp.absolute_offset().y;
                if let Some(doc) = self.active_doc_mut() {
                    doc.last_scroll_y = y;
                }
            }

            Message::OpenFileDialog => {
                return self.trigger_open_dialog();
            }

            Message::FilesSelected(paths) => {
                let mut tasks = Vec::new();
                for path in paths {
                    if let Some((&entity, _)) = self
                        .documents
                        .iter()
                        .find(|(_, d)| d.path.as_deref() == Some(path.as_path()))
                    {
                        self.tab_model.activate(entity);
                    } else {
                        tasks.push(Self::load_file_task(path));
                    }
                }
                tasks.push(self.update_title_task());
                return Task::batch(tasks);
            }

            Message::FileLoaded(path, result) => match result {
                Ok(content) => {
                    let replace_empty_untitled = if self.documents.len() == 1 {
                        self.active_doc()
                            .is_some_and(|d| d.path.is_none() && !d.dirty && d.stats.chars == 0)
                    } else {
                        false
                    };
                    let old_entity = if replace_empty_untitled {
                        self.active_entity()
                    } else {
                        None
                    };

                    let id = self.next_doc_id;
                    self.next_doc_id += 1;
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    let doc = Document::from_file(id, path, &content);
                    self.add_document(doc);

                    if let Some(old) = old_entity {
                        self.documents.remove(&old);
                        self.tab_model.remove(old);
                    }

                    self.status_notice = Some(format!("Opened {name}"));
                    if self.find.visible {
                        self.refresh_find_matches(false);
                    }
                    return Task::batch([self.update_title_task(), self.focus_active_editor()]);
                }
                Err(err) => {
                    if self.documents.is_empty() {
                        self.untitled_counter += 1;
                        let id = self.next_doc_id;
                        self.next_doc_id += 1;
                        let doc = Document::new_untitled(
                            id,
                            1,
                            self.settings.default_line_ending.to_line_end(),
                        );
                        self.add_document(doc);
                    }
                    self.status_notice = Some(err);
                    return self.update_title_task();
                }
            },

            Message::SaveFile => {
                return self.save_active_document(false, false);
            }

            Message::SaveFileAs => {
                return self.save_active_document(true, false);
            }

            Message::SavePathSelected(doc_id, path) => {
                let trim = self.settings.trim_trailing_whitespace;
                let final_nl = self.settings.ensure_final_newline;
                let Some(entity) = self.entity_by_doc_id(doc_id) else {
                    return Task::none();
                };
                let (serialized, normalized) =
                    self.documents[&entity].serialized_for_save_with(trim, final_nl);
                return Self::write_file_task(doc_id, path, serialized, normalized);
            }

            Message::SaveAndCloseSelected(doc_id, path) => {
                self.close_after_save = Some(doc_id);
                let trim = self.settings.trim_trailing_whitespace;
                let final_nl = self.settings.ensure_final_newline;
                let Some(entity) = self.entity_by_doc_id(doc_id) else {
                    return Task::none();
                };
                let (serialized, normalized) =
                    self.documents[&entity].serialized_for_save_with(trim, final_nl);
                return Self::write_file_task(doc_id, path, serialized, normalized);
            }

            Message::SaveCompleted(doc_id, path, normalized, result) => match result {
                Ok(()) => {
                    let mut saved_name = String::new();
                    if let Some(entity) = self.entity_by_doc_id(doc_id) {
                        if let Some(doc) = self.documents.get_mut(&entity) {
                            doc.mark_saved(path, normalized);
                            saved_name = doc.title.clone();
                        }
                    }
                    self.sync_tab_labels();
                    self.status_notice = Some(format!("Saved {saved_name}"));

                    if self.close_after_save == Some(doc_id) {
                        self.close_after_save = None;
                        if self.quit_after_save {
                            let dirty_ids: Vec<u64> = self
                                .documents
                                .values()
                                .filter(|d| d.dirty)
                                .map(|d| d.id)
                                .collect();
                            if dirty_ids.is_empty() {
                                return cosmic::iced::exit();
                            }
                            let next_id = dirty_ids[0];
                            return self.save_doc_by_id(next_id, true);
                        }
                        if let Some(entity) = self.entity_by_doc_id(doc_id) {
                            return self.remove_tab(entity);
                        }
                    }
                    return self.update_title_task();
                }
                Err(err) => {
                    self.close_after_save = None;
                    self.quit_after_save = false;
                    self.status_notice = Some(err);
                }
            },

            Message::Undo => {
                let changed = self.active_doc_mut().is_some_and(|d| d.undo());
                if changed {
                    self.sync_tab_labels();
                    self.status_notice = Some("Undo".to_string());
                    if self.find.visible {
                        self.refresh_find_matches(true);
                    }
                    return self.update_title_task();
                }
            }

            Message::Redo => {
                let changed = self.active_doc_mut().is_some_and(|d| d.redo());
                if changed {
                    self.sync_tab_labels();
                    self.status_notice = Some("Redo".to_string());
                    if self.find.visible {
                        self.refresh_find_matches(true);
                    }
                    return self.update_title_task();
                }
            }

            Message::ToggleLineNumbers => {
                self.settings.show_line_numbers = !self.settings.show_line_numbers;
                self.save_settings();
            }

            Message::ToggleWordWrap => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.save_settings();
            }

            Message::ToggleInspector => {
                self.show_inspector = !self.show_inspector;
            }

            Message::SelectSyntax(idx) => {
                if let Some(&mode) = SyntaxMode::ALL.get(idx) {
                    let bm = self.settings.bracket_matching;
                    if let Some(doc) = self.active_doc_mut() {
                        doc.syntax = mode;
                        if bm {
                            doc.update_bracket_match();
                        } else {
                            doc.bracket_pair = None;
                        }
                    }
                    self.status_notice = Some(format!("Syntax: {}", mode.label()));
                }
            }

            Message::ToggleLineEnding => {
                let label = if let Some(doc) = self.active_doc_mut() {
                    doc.toggle_line_ending();
                    Some(doc.line_ending.label())
                } else {
                    None
                };
                self.sync_tab_labels();
                if let Some(l) = label {
                    self.status_notice = Some(format!("Line endings: {l}"));
                }
                return self.update_title_task();
            }

            Message::ZoomIn => {
                self.settings.font_size =
                    (self.settings.font_size + 1.0).min(Settings::MAX_FONT_SIZE);
                self.save_settings();
                self.status_notice = Some(format!("{} px", self.settings.font_size as i32));
            }

            Message::ZoomOut => {
                self.settings.font_size =
                    (self.settings.font_size - 1.0).max(Settings::MIN_FONT_SIZE);
                self.save_settings();
                self.status_notice = Some(format!("{} px", self.settings.font_size as i32));
            }

            Message::ZoomReset => {
                self.settings.font_size = Settings::default().font_size;
                self.save_settings();
                self.status_notice = Some(format!("{} px", self.settings.font_size as i32));
            }

            // Settings handlers
            Message::OpenSettings => {
                self.show_settings = !self.show_settings;
                if !self.show_settings {
                    return self.focus_active_editor();
                }
            }

            Message::CloseSettings => {
                self.show_settings = false;
                return self.focus_active_editor();
            }

            Message::SelectSettingsCategory(cat) => {
                self.settings_category = cat;
            }

            Message::SetTheme(theme) => {
                self.settings.theme = theme;
                style::set_active_theme(theme);
                self.save_settings();
                self.status_notice = Some(format!("Theme: {}", theme.label()));
            }

            Message::SetLineHeight(ratio) => {
                self.settings.line_height_ratio = ratio;
                self.save_settings();
            }

            Message::ToggleHighlightCurrentLine => {
                self.settings.highlight_current_line = !self.settings.highlight_current_line;
                self.save_settings();
            }

            Message::ToggleShowStatusBar => {
                self.settings.show_status_bar = !self.settings.show_status_bar;
                self.save_settings();
            }

            Message::ToggleAutoIndent => {
                self.settings.auto_indent = !self.settings.auto_indent;
                self.save_settings();
            }

            Message::ToggleBracketMatching => {
                self.settings.bracket_matching = !self.settings.bracket_matching;
                self.refresh_all_brackets();
                self.save_settings();
            }

            Message::ToggleAutoClosePairs => {
                self.settings.auto_close_pairs = !self.settings.auto_close_pairs;
                self.save_settings();
            }

            Message::SetUseSpaces(use_spaces) => {
                self.settings.use_spaces = use_spaces;
                self.save_settings();
            }

            Message::SetTabWidth(width) => {
                self.settings.tab_width = width;
                self.save_settings();
            }

            Message::SetDefaultLineEnding(le) => {
                self.settings.default_line_ending = le;
                self.save_settings();
            }

            Message::ToggleTrimTrailingWhitespace => {
                self.settings.trim_trailing_whitespace = !self.settings.trim_trailing_whitespace;
                self.save_settings();
            }

            Message::ToggleEnsureFinalNewline => {
                self.settings.ensure_final_newline = !self.settings.ensure_final_newline;
                self.save_settings();
            }

            Message::ToggleConfirmUnsavedClose => {
                self.settings.confirm_unsaved_close = !self.settings.confirm_unsaved_close;
                self.save_settings();
            }

            Message::ResetSettings => {
                self.settings = Settings::default();
                style::set_active_theme(self.settings.theme);
                self.refresh_all_brackets();
                self.save_settings();
                self.status_notice = Some("Settings reset".to_string());
            }

            Message::ToggleFind => {
                if self.find.visible {
                    self.find.visible = false;
                    return self.focus_active_editor();
                } else {
                    return self.update(Message::OpenFind);
                }
            }

            Message::OpenFind => {
                self.find.visible = true;
                self.find.show_replace = false;
                if let Some(sel) = self
                    .active_doc()
                    .and_then(|d| d.content.selection())
                    .filter(|s| !s.is_empty() && !s.contains('\n'))
                {
                    self.find.query = sel;
                }
                self.refresh_find_matches(false);
                return cosmic::iced::widget::operation::focus(self.find_input_id.clone());
            }

            Message::OpenFindReplace => {
                self.find.visible = true;
                self.find.show_replace = true;
                if let Some(sel) = self
                    .active_doc()
                    .and_then(|d| d.content.selection())
                    .filter(|s| !s.is_empty() && !s.contains('\n'))
                {
                    self.find.query = sel;
                }
                self.refresh_find_matches(false);
                return cosmic::iced::widget::operation::focus(self.find_input_id.clone());
            }

            Message::CloseFind => {
                self.find.visible = false;
                return self.focus_active_editor();
            }

            Message::ToggleReplaceRow => {
                self.find.show_replace = !self.find.show_replace;
            }

            Message::FindQueryChanged(q) => {
                self.find.query = q;
                let (text, cursor) = self
                    .active_doc()
                    .map(|d| (d.raw_text(), d.cursor_position()))
                    .unwrap_or_else(|| (String::new(), Position { line: 0, column: 0 }));
                self.find.update_matches(&text, false);
                self.find.select_nearest_after(cursor.line, cursor.column);
                return self.select_active_match();
            }

            Message::ReplaceQueryChanged(r) => {
                self.find.replace_with = r;
            }

            Message::ToggleCaseSensitive => {
                self.find.case_sensitive = !self.find.case_sensitive;
                self.refresh_find_matches(false);
                return self.select_active_match();
            }

            Message::ToggleRegex => {
                self.find.use_regex = !self.find.use_regex;
                self.refresh_find_matches(false);
                return self.select_active_match();
            }

            Message::FindNext => {
                if !self.find.visible {
                    self.find.visible = true;
                }
                if self.find.matches.is_empty() {
                    self.refresh_find_matches(false);
                }
                self.find.next_match();
                return self.select_active_match();
            }

            Message::FindPrev => {
                if !self.find.visible {
                    self.find.visible = true;
                }
                if self.find.matches.is_empty() {
                    self.refresh_find_matches(false);
                }
                self.find.prev_match();
                return self.select_active_match();
            }

            Message::ReplaceOne => {
                let text = self.active_doc().map(|d| d.raw_text()).unwrap_or_default();
                let bm = self.settings.bracket_matching;
                if self.find.matches.is_empty() {
                    self.find.update_matches(&text, false);
                }
                if let Some((new_text, start_b, end_b)) = self.find.replace_current(&text) {
                    if let Some(doc) = self.active_doc_mut() {
                        doc.replace_all_text_with(new_text.clone(), Some((start_b, end_b)), bm);
                    }
                    self.sync_tab_labels();
                    self.find.update_matches(&new_text, true);
                    self.find.select_nearest_after(
                        self.active_doc().map(|d| d.cursor_position().line).unwrap_or(0),
                        self.active_doc().map(|d| d.cursor_position().column).unwrap_or(0),
                    );
                    self.status_notice = Some("Replaced 1".to_string());
                    return Task::batch([self.update_title_task(), self.select_active_match()]);
                }
            }

            Message::ReplaceAll => {
                let text = self.active_doc().map(|d| d.raw_text()).unwrap_or_default();
                let bm = self.settings.bracket_matching;
                if let Some((new_text, count)) = self.find.replace_all(&text) {
                    if let Some(doc) = self.active_doc_mut() {
                        doc.replace_all_text_with(new_text.clone(), None, bm);
                    }
                    self.sync_tab_labels();
                    self.find.update_matches(&new_text, false);
                    let noun = if count == 1 { "match" } else { "matches" };
                    self.status_notice = Some(format!("Replaced {count} {noun}"));
                    return self.update_title_task();
                }
            }

            Message::DialogSave => {
                let Some(pending) = self.pending_close.take() else {
                    return Task::none();
                };
                match pending {
                    PendingClose::Tab(entity) => {
                        let Some(doc) = self.documents.get(&entity) else {
                            return Task::none();
                        };
                        let id = doc.id;
                        return self.save_doc_by_id(id, true);
                    }
                    PendingClose::Quit(ids) => {
                        if let Some(&first_id) = ids.first() {
                            self.quit_after_save = true;
                            return self.save_doc_by_id(first_id, true);
                        }
                        return cosmic::iced::exit();
                    }
                }
            }

            Message::DialogDiscard => {
                let Some(pending) = self.pending_close.take() else {
                    return Task::none();
                };
                match pending {
                    PendingClose::Tab(entity) => {
                        return self.remove_tab(entity);
                    }
                    PendingClose::Quit(_) => {
                        return cosmic::iced::exit();
                    }
                }
            }

            Message::DialogCancel => {
                self.pending_close = None;
                self.close_after_save = None;
                self.quit_after_save = false;
            }

            Message::CloseWindowRequested | Message::Quit => {
                if !self.settings.confirm_unsaved_close {
                    return cosmic::iced::exit();
                }
                let dirty_ids: Vec<u64> = self
                    .documents
                    .values()
                    .filter(|d| d.dirty)
                    .map(|d| d.id)
                    .collect();
                if dirty_ids.is_empty() {
                    return cosmic::iced::exit();
                }
                self.pending_close = Some(PendingClose::Quit(dirty_ids));
            }

            Message::Escape => {
                if self.show_settings {
                    self.show_settings = false;
                    return self.focus_active_editor();
                } else if self.pending_close.is_some() {
                    self.pending_close = None;
                } else if self.find.visible {
                    self.find.visible = false;
                    return self.focus_active_editor();
                }
            }

            Message::DialogCancelled => {}
        }

        Task::none()
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let system_is_dark = self.core.system_theme().theme_type.is_dark();
        let line_height_px = self.line_height_px();

        let top_divider = container(space().height(1.0))
            .width(Length::Fill)
            .class(cosmic::theme::Container::custom(style::hairline_style));

        let mut layout = column![top_divider]
            .width(Length::Fill)
            .height(Length::Fill);

        if self.documents.len() > 1 {
            layout = layout.push(self.view_tab_bar());
        }

        if self.find.visible {
            layout = layout.push(self.view_find_bar());
        }

        let editor_area: Element<'_, Message> = if let Some(doc) = self.active_doc() {
            let hl_settings = HighlightSettings {
                syntax: doc.syntax,
                theme: self.settings.theme,
                system_is_dark,
                font_base: Font::MONOSPACE,
                font_bold: Font {
                    weight: font::Weight::Bold,
                    ..Font::MONOSPACE
                },
                search: self.find.highlight_spec(),
                brackets: if self.settings.bracket_matching {
                    doc.bracket_pair
                } else {
                    None
                },
            };

            let wrapping = if self.settings.word_wrap {
                cosmic::iced::core::text::Wrapping::Word
            } else {
                cosmic::iced::core::text::Wrapping::None
            };

            let editor = text_editor::TextEditor::new(&doc.content)
                .id(doc.editor_id.clone())
                .placeholder("Start writing…")
                .font(Font::MONOSPACE)
                .size(Pixels(self.settings.font_size))
                .line_height(LineHeight::Absolute(Pixels(line_height_px)))
                .padding(Padding {
                    top: EDITOR_PAD_V,
                    right: EDITOR_PAD_H,
                    bottom: EDITOR_PAD_V + 48.0,
                    left: if self.settings.show_line_numbers {
                        12.0
                    } else {
                        EDITOR_PAD_H
                    },
                })
                .height(Length::Shrink)
                .wrapping(wrapping)
                .highlight_with::<EditHighlighter>(hl_settings, |hl, _theme| hl.to_format())
                .on_action(Message::EditorAction)
                .key_binding(editor_key_binding)
                .style(style::editor_style);

            let body_row: Element<'_, Message> = if self.settings.show_line_numbers {
                let gutter = LineGutter::new(
                    doc.line_count(),
                    doc.cursor_position().line,
                    self.settings.highlight_current_line,
                    self.settings.font_size,
                    line_height_px,
                    EDITOR_PAD_V,
                    EDITOR_PAD_V + 48.0,
                    Font::MONOSPACE,
                )
                .on_select_line(Message::JumpToLine);

                row![gutter, editor]
                    .width(Length::Fill)
                    .align_y(Vertical::Top)
                    .into()
            } else {
                editor.into()
            };

            let scroller = cosmic_scrollable(body_row)
                .id(doc.scroll_id.clone())
                .width(Length::Fill)
                .height(Length::Fill)
                .on_scroll(Message::EditorScrolled);

            container(scroller)
                .width(Length::Fill)
                .height(Length::Fill)
                .class(cosmic::theme::Container::custom(style::editor_surface_style))
                .into()
        } else {
            container(text::body("No open documents"))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center)
                .into()
        };

        let center_row: Element<'_, Message> = if self.show_inspector {
            row![editor_area, self.view_inspector()]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            editor_area
        };

        layout = layout.push(center_row);

        if self.settings.show_status_bar {
            layout = layout.push(self.view_status_bar());
        }

        if self.show_settings {
            stack![layout, self.view_settings_modal()]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            layout.into()
        }
    }
}

fn editor_key_binding(key_press: KeyPress) -> Option<Binding<Message>> {
    let mods = key_press.modifiers;
    let ctrl = mods.control();

    if ctrl {
        if let Key::Character(ref ch) = key_press.key {
            match ch.to_ascii_lowercase().as_str() {
                "n" | "o" | "s" | "w" | "q" | "z" | "y" | "f" | "h" | "i" | "," | "=" | "+"
                | "-" | "0" => {
                    return None;
                }
                _ => {}
            }
        }
        if matches!(key_press.key, Key::Named(keyboard::key::Named::Tab)) {
            return None;
        }
    }

    if mods.alt() {
        if let Key::Character(ref ch) = key_press.key {
            if ch.eq_ignore_ascii_case("z") {
                return None;
            }
        }
    }

    if matches!(
        key_press.key,
        Key::Named(keyboard::key::Named::F3 | keyboard::key::Named::Escape)
    ) {
        return None;
    }

    if matches!(key_press.key, Key::Named(keyboard::key::Named::Tab)) && !ctrl {
        return if mods.shift() {
            Some(Binding::Custom(Message::Unindent))
        } else {
            Some(Binding::Custom(Message::InsertTab))
        };
    }

    Binding::from_key_press(key_press)
}

fn match_global_shortcut(key: &Key, modifiers: Modifiers) -> Option<Message> {
    let ctrl = modifiers.control();
    let shift = modifiers.shift();
    let alt = modifiers.alt();

    match key {
        Key::Named(keyboard::key::Named::Escape) => return Some(Message::Escape),
        Key::Named(keyboard::key::Named::F3) => {
            return Some(if shift {
                Message::FindPrev
            } else {
                Message::FindNext
            });
        }
        Key::Named(keyboard::key::Named::Tab) if ctrl => {
            return Some(if shift {
                Message::PrevTab
            } else {
                Message::NextTab
            });
        }
        _ => {}
    }

    if alt && !ctrl {
        if let Key::Character(ch) = key {
            if ch.eq_ignore_ascii_case("z") {
                return Some(Message::ToggleWordWrap);
            }
        }
    }

    if ctrl && !alt {
        if let Key::Character(ch) = key {
            return match ch.to_ascii_lowercase().as_str() {
                "n" => Some(Message::NewTab),
                "o" => Some(Message::OpenFileDialog),
                "s" if shift => Some(Message::SaveFileAs),
                "s" => Some(Message::SaveFile),
                "w" => Some(Message::TabCloseRequested(Entity::default())),
                "q" => Some(Message::Quit),
                "z" if shift => Some(Message::Redo),
                "z" => Some(Message::Undo),
                "y" => Some(Message::Redo),
                "f" => Some(Message::OpenFind),
                "h" => Some(Message::OpenFindReplace),
                "i" => Some(Message::ToggleInspector),
                "," => Some(Message::OpenSettings),
                "=" | "+" => Some(Message::ZoomIn),
                "-" => Some(Message::ZoomOut),
                "0" => Some(Message::ZoomReset),
                _ => None,
            };
        }
    }

    None
}

fn build_key_binds() -> HashMap<KeyBind, MenuCmd> {
    let mut map = HashMap::new();
    macro_rules! bind {
        ([$($m:ident),* $(,)?], $k:expr, $a:ident) => {
            map.insert(
                KeyBind {
                    modifiers: vec![$(Modifier::$m),*],
                    key: $k,
                },
                MenuCmd::$a,
            );
        };
    }

    bind!([Ctrl], Key::Character("n".into()), NewTab);
    bind!([Ctrl], Key::Character("o".into()), OpenFile);
    bind!([Ctrl], Key::Character("s".into()), SaveFile);
    bind!([Ctrl, Shift], Key::Character("s".into()), SaveFileAs);
    bind!([Ctrl], Key::Character("w".into()), CloseTab);
    bind!([Ctrl], Key::Character("q".into()), Quit);
    bind!([Ctrl], Key::Character("z".into()), Undo);
    bind!([Ctrl], Key::Character("y".into()), Redo);
    bind!([Ctrl], Key::Character("f".into()), Find);
    bind!([Ctrl], Key::Character("h".into()), FindReplace);
    bind!([Ctrl], Key::Character("i".into()), ToggleInspector);
    bind!([Ctrl], Key::Character(",".into()), OpenSettings);
    bind!([Alt], Key::Character("z".into()), ToggleWordWrap);
    bind!([Ctrl], Key::Character("=".into()), ZoomIn);
    bind!([Ctrl], Key::Character("-".into()), ZoomOut);
    bind!([Ctrl], Key::Character("0".into()), ZoomReset);
    map.insert(
        KeyBind {
            modifiers: vec![],
            key: Key::Named(keyboard::key::Named::F3),
        },
        MenuCmd::FindNext,
    );
    map.insert(
        KeyBind {
            modifiers: vec![Modifier::Shift],
            key: Key::Named(keyboard::key::Named::F3),
        },
        MenuCmd::FindPrev,
    );

    map
}
