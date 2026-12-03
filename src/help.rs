//! Built-in Git guide window (port of `HelpForm.cs` + `HelpVisual.cs`).

use gpui_kit::prelude::*;
use gpui_kit::*;
use gpui_kit::{InteractiveElement, ParentElement, StatefulInteractiveElement, Styled};

use crate::theme::*;
use crate::ui::*;

#[path = "help_data.rs"]
pub(crate) mod help_data;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    H1,
    H2,
    P,
    M,
    Bul,
    Code,
    Note,
    Warn,
    Think,
    Spacer,
}

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub style: Style,
    pub text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visual {
    SaveGame,
    FourPlaces,
    Loop,
    Badges,
    Staging,
    Timeline,
    Branches,
    Conflict,
    Remote,
    Rewind,
    Console,
    Keys,
    Question,
    Shield,
    Command,
    CommandIndex,
}

#[derive(Clone, Copy, Debug)]
pub struct Chapter {
    pub number: i32,
    pub title: &'static str,
    pub caption: &'static str,
    pub visual: Visual,
    pub blocks: &'static [Block],
}

pub struct HelpView {
    pub language: String,
    pub current: usize,
    pub body_scroll: ScrollHandle,
    pub chapter_scroll: ScrollHandle,
    pub main: Option<WeakEntity<crate::app::EchoApp>>,
    search: TextEdit,
    focus_handle: FocusHandle,
}

impl HelpView {
    pub fn new(
        language: String,
        main: Option<WeakEntity<crate::app::EchoApp>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let language = if language == "ru" { "ru".to_string() } else { "en".to_string() };
        window.set_window_title(&help_title(language == "ru"));
        let view = Self {
            language,
            current: 0,
            body_scroll: ScrollHandle::new(),
            chapter_scroll: ScrollHandle::new(),
            main,
            search: TextEdit::default(),
            focus_handle: cx.focus_handle(),
        };
        window.focus(&view.focus_handle, cx);
        view
    }

    fn chapters(&self) -> &'static [Chapter] {
        if self.language == "ru" {
            help_data::RUSSIAN
        } else {
            help_data::ENGLISH
        }
    }

    fn set_language(&mut self, lang: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.language = lang.to_string();
        self.current = 0;
        self.search.clear();
        self.body_scroll = ScrollHandle::new();
        self.chapter_scroll = ScrollHandle::new();
        window.set_window_title(&help_title(lang == "ru"));
        window.focus(&self.focus_handle, cx);
        if let Some(main) = &self.main {
            let _ = main.update(cx, |app, _cx| app.help_lang = lang.to_string());
        }
    }

    fn search_query(&self) -> String {
        self.search.text.trim().to_string()
    }

    fn scroll_to_search_match(&self, query: &str) {
        if query.is_empty() {
            return;
        }
        let Some(chapter) = self.chapters().get(self.current) else { return };
        let first = first_matching_block(chapter, query).unwrap_or(0);
        self.body_scroll.scroll_to_top_of_item(first);
    }

    fn apply_search(&mut self) {
        self.chapter_scroll = ScrollHandle::new();
        let query = self.search_query();
        if query.is_empty() {
            self.body_scroll = ScrollHandle::new();
            return;
        }
        let matches = matching_chapters(self.chapters(), &query);
        if !matches.is_empty() && !matches.contains(&self.current) {
            self.current = matches[0];
            self.body_scroll = ScrollHandle::new();
        }
        self.scroll_to_search_match(&query);
    }

    fn step_chapter(&mut self, delta: i32, cx: &mut Context<Self>) {
        let visible = matching_chapters(self.chapters(), &self.search_query());
        if visible.is_empty() {
            return;
        }
        let pos = visible.iter().position(|&i| i == self.current);
        let next = match pos {
            Some(pos) => (pos as i32 + delta).clamp(0, visible.len() as i32 - 1) as usize,
            None if delta < 0 => visible.len() - 1,
            None => 0,
        };
        let target = visible[next];
        if target == self.current {
            return;
        }
        self.current = target;
        self.body_scroll = ScrollHandle::new();
        self.scroll_to_search_match(&self.search_query());
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let ks = &event.keystroke;
        let key = ks.key.as_str();
        if ks.modifiers.control && key == "f" {
            self.search.select_all();
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }
        match key {
            "escape" => {
                if self.search.text.is_empty() {
                    window.remove_window();
                } else {
                    self.search.clear();
                    self.body_scroll = ScrollHandle::new();
                    self.chapter_scroll = ScrollHandle::new();
                    cx.notify();
                }
            }
            "up" => self.step_chapter(-1, cx),
            "down" => self.step_chapter(1, cx),
            _ => {
                let before = self.search.text.clone();
                TextEdit::edit_key_pub(&mut self.search, ks, cx);
                if before != self.search.text {
                    self.apply_search();
                    cx.notify();
                }
            }
        }
    }

    fn search_box(&self, ru: bool, cx: &mut Context<Self>) -> Div {
        let active = !self.search.text.is_empty();
        div()
            .relative()
            .w_full()
            .h(px(30.0))
            .flex_none()
            .px(px(9.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .rounded(px(5.0))
            .bg(rgb(c_surface2()))
            .border_1()
            .border_color(rgb(if active { c_accent_deep() } else { c_border() }))
            .when(!active, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(9.0))
                        .text_size(UI)
                        .text_color(rgb(c_faint()))
                        .child(if ru { "Поиск по справке…" } else { "Search the guide…" }),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(edit_line(&self.search, "", true, UI_FAMILY, UI, c_text())),
            )
            .when(active, |d| {
                d.child(
                    div()
                        .flex_none()
                        .w(px(16.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(UI_SMALL)
                        .text_color(rgb(c_faint()))
                        .hover(|s| s.text_color(rgb(c_text())))
                        .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                            this.search.clear();
                            this.body_scroll = ScrollHandle::new();
                            this.chapter_scroll = ScrollHandle::new();
                            cx.notify();
                        }))
                        .child("\u{00d7}"),
                )
            })
    }

    fn body_block(&self, block: &Block) -> Div {
        match block.style {
            Style::H1 => div()
                .w_full()
                .pb(px(8.0))
                .font_family(UI_SEMI_FAMILY)
                .text_size(HELP_H1)
                .text_color(rgb(c_accent()))
                .child(block.text),
            Style::H2 => div()
                .w_full()
                .pt(px(11.0))
                .pb(px(4.0))
                .font_family(UI_SEMI_FAMILY)
                .text_size(HELP_H2)
                .text_color(rgb(c_text()))
                .child(block.text),
            Style::P => div()
                .w_full()
                .pb(px(6.0))
                .text_size(HELP_BODY)
                .text_color(rgb(c_text()))
                .line_height(px(20.0))
                .child(block.text),
            Style::M => div()
                .w_full()
                .pb(px(5.0))
                .text_size(HELP_SMALL)
                .text_color(rgb(c_muted()))
                .line_height(px(18.7))
                .child(block.text),
            Style::Bul => div()
                .w_full()
                .pl(px(18.0))
                .pb(px(4.0))
                .text_size(HELP_BODY)
                .line_height(px(20.0))
                .flex()
                .text_color(rgb(c_text()))
                .child(div().w(px(18.0)).flex_none().text_color(rgb(c_accent())).child("\u{2022}"))
                .child(div().flex_1().min_w(px(0.0)).child(block.text)),
            Style::Code => {
                let normalized = block.text.replace("\r\n", "\n");
                let mut col = div()
                    .w_full()
                    .pl(px(9.0))
                    .pb(px(4.0))
                    .font_family(MONO_FAMILY)
                    .text_size(HELP_CODE)
                    .text_color(rgb(c_green()))
                    .line_height(px(17.3))
                    .flex()
                    .flex_col();
                for line in normalized.split('\n') {
                    col = col.child(div().whitespace_nowrap().child(line.to_string()));
                }
                col
            }
            Style::Note => div()
                .w_full()
                .pl(px(9.0))
                .pb(px(7.0))
                .text_size(HELP_SMALL)
                .text_color(rgb(c_yellow()))
                .line_height(px(20.0))
                .child(block.text),
            Style::Warn => div()
                .w_full()
                .pl(px(9.0))
                .pb(px(7.0))
                .text_size(HELP_SMALL)
                .text_color(rgb(c_red()))
                .line_height(px(20.0))
                .child(block.text),
            Style::Think => div()
                .w_full()
                .pl(px(9.0))
                .pb(px(7.0))
                .text_size(HELP_SMALL)
                .text_color(rgb(c_purple()))
                .line_height(px(20.0))
                .child(block.text),
            Style::Spacer => div().h(px(8.0)).w_full(),
        }
    }
}

fn help_title(ru: bool) -> String {
    format!("{} - {}", if ru { "Справка по Git" } else { "Git guide" }, crate::settings::NAME)
}

/// Case-insensitive search where every word in the query must occur.
pub(crate) fn matches_query(text: &str, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }
    let text = text.to_lowercase();
    query.split_whitespace().all(|term| text.contains(&term.to_lowercase()))
}

pub(crate) fn chapter_match_count(chapter: &Chapter, query: &str) -> usize {
    if query.trim().is_empty() {
        return chapter.blocks.len();
    }
    let mut count = 0;
    if matches_query(chapter.title, query) {
        count += 1;
    }
    if matches_query(chapter.caption, query) {
        count += 1;
    }
    count + chapter.blocks.iter().filter(|block| matches_query(block.text, query)).count()
}

pub(crate) fn matching_chapters(chapters: &[Chapter], query: &str) -> Vec<usize> {
    if query.trim().is_empty() {
        return (0..chapters.len()).collect();
    }
    chapters
        .iter()
        .enumerate()
        .filter(|(_, chapter)| chapter_match_count(chapter, query) > 0)
        .map(|(i, _)| i)
        .collect()
}

pub(crate) fn first_matching_block(chapter: &Chapter, query: &str) -> Option<usize> {
    if query.trim().is_empty() {
        return None;
    }
    chapter.blocks.iter().position(|block| matches_query(block.text, query))
}

impl Render for HelpView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chapters = self.chapters();
        if self.current >= chapters.len() {
            self.current = 0;
        }
        let query = self.search_query();
        let visible = matching_chapters(chapters, &query);
        if !visible.is_empty() && !visible.contains(&self.current) {
            self.current = visible[0];
        }
        let chapter = &chapters[self.current];
        let ru = self.language == "ru";
        let searching = !query.is_empty();
        let first_match = if searching { first_matching_block(chapter, &query) } else { None };
        let body_scroll = self.body_scroll.clone();
        let chapter_scroll = self.chapter_scroll.clone();

        let mut body = div()
            .id("help-body")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&body_scroll)
            .flex()
            .flex_col()
            .px(px(28.0))
            .py(px(6.0));
        for (i, block) in chapter.blocks.iter().enumerate() {
            body = body.child(
                self.body_block(block).when(first_match == Some(i), |d| {
                    d.bg(hsla_of(c_accent(), 0.06)).rounded(px(4.0))
                }),
            );
        }

        let mut list = div().relative().w_full().flex().flex_col();
        for &i in &visible {
            let c = &chapters[i];
            let selected = i == self.current;
            let label = format!("{}. {}", c.number, c.title);
            let count = if searching { chapter_match_count(c, &query) } else { 0 };
            let idx = i;
            list = list.child(
                div()
                    .px(px(6.0))
                    .w_full()
                    .child(
                        div()
                            .id(("help-chapter", i))
                            .h(px(33.0))
                            .w_full()
                            .rounded(px(5.0))
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .px(px(9.0))
                            .text_size(UI)
                            .text_color(rgb(if selected { c_text() } else { c_muted() }))
                            .when(selected, |d| d.bg(rgb(c_selection())))
                            .hover(|s| s.bg(rgb(c_surface2())))
                            .on_mouse_up(MouseButton::Left, cx.listener(move |this, _, _, cx| {
                                this.current = idx;
                                this.body_scroll = ScrollHandle::new();
                                this.scroll_to_search_match(&this.search_query());
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .whitespace_nowrap()
                                    .overflow_hidden()
                                    .text_ellipsis()
                                    .child(label),
                            )
                            .when(searching, |d| {
                                d.child(
                                    div()
                                        .flex_none()
                                        .text_size(UI_SMALL)
                                        .text_color(rgb(c_faint()))
                                        .child(count.to_string()),
                                )
                            }),
                    ),
            );
        }
        if visible.is_empty() {
            list = list.child(
                div()
                    .px(px(15.0))
                    .pt(px(4.0))
                    .text_size(UI_SMALL)
                    .text_color(rgb(c_faint()))
                    .line_height(px(18.0))
                    .child(if ru { "Попробуйте другое слово." } else { "Try another word." }),
            );
        }

        let heading = if searching {
            if visible.is_empty() {
                (if ru { "НЕТ СОВПАДЕНИЙ" } else { "NO MATCHES" }).to_string()
            } else if ru {
                format!("СОВПАДЕНИЙ: {}", visible.len())
            } else {
                format!("{} MATCHES", visible.len())
            }
        } else {
            (if ru { "ГЛАВЫ" } else { "CHAPTERS" }).to_string()
        };

        let current_pos = visible.iter().position(|&i| i == self.current);
        let can_prev = current_pos.map(|pos| pos > 0).unwrap_or(false);
        let can_next = current_pos.map(|pos| pos + 1 < visible.len()).unwrap_or(false);

        let step = if ru {
            format!("Глава {}  ·  всего {}", chapter.number, chapters.len())
        } else {
            format!("Chapter {}  ·  {} chapters", chapter.number, chapters.len())
        };

        let visual = paint_visual(chapter.visual, ru);

        // Lay the language switch out from the right edge like the original:
        // 18 px padding, [Russian] 6 px [English] 12 px [LANGUAGE] 78 px.
        let ru_w = button_width(window, "Русский", true);
        let en_w = button_width(window, "English", true);
        let ru_right = 18.0;
        let en_right = ru_right + ru_w + 6.0;
        let lang_right = en_right + en_w + 12.0;
        let text_right = lang_right + 78.0 + 12.0;

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c_bg()))
            .font_family(UI_FAMILY)
            .text_size(UI)
            .text_color(rgb(c_text()))
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| {
                this.on_key(ev, window, cx);
            }))
            // header
            .child(
                div()
                    .relative()
                    .h(px(88.0))
                    .w_full()
                    .flex_none()
                    .bg(rgb(c_surface()))
                    .border_b_1()
                    .border_color(rgb(c_border()))
                    .child(
                        div()
                            .absolute()
                            .left(px(18.0))
                            .top(px(25.0))
                            .child(app_logo(38.0, 8.0, window.scale_factor())),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(70.0))
                            .right(px(text_right))
                            .top(px(13.0))
                            .h(px(28.0))
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(UI_TITLE)
                            .child(if ru { "Руководство по Git" } else { "Git guide" }),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(70.0))
                            .right(px(text_right))
                            .top(px(44.0))
                            .h(px(22.0))
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_muted()))
                            .child(if ru {
                                "Простыми словами: что такое Git, что нажимать и что делать, когда всё сломалось."
                            } else {
                                "Plain words: what Git is, what to click, and what to do when something breaks."
                            }),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(lang_right))
                            .top(px(31.0))
                            .w(px(78.0))
                            .h(px(26.0))
                            .flex()
                            .items_center()
                            .justify_end()
                            .font_family(UI_SEMI_FAMILY)
                            .text_size(UI_SEMI_SMALL)
                            .text_color(rgb(c_faint()))
                            .child("LANGUAGE"),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(en_right))
                            .top(px(31.0))
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                this.set_language("en", window, cx);
                                cx.notify();
                            }))
                            .child(button("help-lang-en", 
                                "English",
                                if self.language == "en" { BtnKind::Primary } else { BtnKind::Ghost },
                                true,
                                true,
                                Some(26.0),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(ru_right))
                            .top(px(31.0))
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, window, cx| {
                                this.set_language("ru", window, cx);
                                cx.notify();
                            }))
                            .child(button("help-lang-ru", 
                                "Русский",
                                if self.language == "ru" { BtnKind::Primary } else { BtnKind::Ghost },
                                true,
                                true,
                                Some(26.0),
                            )),
                    ),
            )
            // main
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        div()
                            .w(px(266.0))
                            .h_full()
                            .flex_none()
                            .bg(rgb(c_surface()))
                            .border_r_1()
                            .border_color(rgb(c_border()))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(px(34.0))
                                    .pl(px(16.0))
                                    .pt(px(12.0))
                                    .font_family(UI_SEMI_FAMILY)
                                    .text_size(UI_SEMI_SMALL)
                                    .text_color(rgb(c_faint()))
                                    .child(heading),
                            )
                            .child(
                                div()
                                    .px(px(12.0))
                                    .pb(px(9.0))
                                    .child(self.search_box(ru, cx)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .relative()
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .id("help-chapters")
                                            .size_full()
                                            .overflow_y_scroll()
                                            .track_scroll(&chapter_scroll)
                                            .child(list),
                                    ),
                            ),
                    )
                    .child(div().flex_1().min_w_0().h_full().child(body))
                    .child(
                        div()
                            .relative()
                            .w(px(356.0))
                            .h_full()
                            .flex_none()
                            .bg(rgb(c_surface()))
                            .border_l_1()
                            .border_color(rgb(c_border()))
                            .child(
                                div()
                                    .absolute()
                                    .left(px(18.0))
                                    .top(px(14.0))
                                    .w(px(320.0))
                                    .h(px(20.0))
                                    .font_family(UI_SEMI_FAMILY)
                                    .text_size(UI_SEMI_SMALL)
                                    .text_color(rgb(c_faint()))
                                    .child(if ru { "КАРТИНКА" } else { "VISUAL" }),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(12.0))
                                    .right(px(12.0))
                                    .top(px(40.0))
                                    .bottom(px(106.0))
                                    .child(visual),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(20.0))
                                    .right(px(20.0))
                                    .bottom(px(4.0))
                                    .h(px(96.0))
                                    .flex()
                                    .items_center()
                                    .text_size(UI)
                                    .text_color(rgb(c_muted()))
                                    .child(div().w_full().min_w(px(0.0)).child(chapter.caption)),
                            ),
                    ),
            )
            // footer
            .child(
                div()
                    .relative()
                    .occlude()
                    .h(px(64.0))
                    .w_full()
                    .flex_none()
                    .bg(rgb(c_surface()))
                    .border_t_1()
                    .border_color(rgb(c_border()))
                    .child(
                        div()
                            .absolute()
                            .left(px(18.0))
                            .top(px(16.0))
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.step_chapter(-1, cx);
                            }))
                            .child(button("help-prev", 
                                if ru { "◀  Назад" } else { "◀  Previous" },
                                BtnKind::Ghost,
                                false,
                                can_prev,
                                Some(32.0),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(150.0))
                            .top(px(16.0))
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _, _, cx| {
                                this.step_chapter(1, cx);
                            }))
                            .child(button("help-next", 
                                if ru { "Дальше  ▶" } else { "Next  ▶" },
                                BtnKind::Primary,
                                false,
                                can_next,
                                Some(32.0),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(300.0))
                            .top(px(21.0))
                            .text_size(UI_SMALL)
                            .text_color(rgb(c_faint()))
                            .child(step),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(18.0))
                            .top(px(16.0))
                            .on_mouse_up(MouseButton::Left, cx.listener(|_this, _, window, _cx| {
                                window.remove_window();
                            }))
                            .child(button("help-close", 
                                if ru { "Закрыть" } else { "Close" },
                                BtnKind::Ghost,
                                false,
                                true,
                                Some(32.0),
                            )),
                    ),
            )
    }
}

// ---------------------------------------------------------------- visuals

const VW: f32 = 320.0;
const VH: f32 = 400.0;

#[derive(Clone, Copy)]
enum VFont {
    Semi,
    Big,
    Small,
    Body,
    Mono,
}

impl VFont {
    fn parts(self) -> (&'static str, Pixels, FontWeight) {
        match self {
            VFont::Semi => (UI_SEMI_FAMILY, UI_SEMI, FontWeight::SEMIBOLD),
            VFont::Big => (UI_SEMI_FAMILY, px(77.3333), FontWeight::SEMIBOLD),
            VFont::Small => (UI_FAMILY, UI_SMALL, FontWeight::NORMAL),
            VFont::Body => (UI_FAMILY, UI, FontWeight::NORMAL),
            VFont::Mono => (MONO_FAMILY, MONO_SMALL, FontWeight::NORMAL),
        }
    }
}

#[derive(Clone, Copy)]
enum Align {
    Center,
    Near,
}

fn hsl(color: u32) -> Hsla {
    rgb(color).into()
}

fn pick<'a>(ru: bool, en: &'a str, ru_s: &'a str) -> &'a str {
    if ru { ru_s } else { en }
}

/// GDI+ style painter for one visual, working in the original 320x400 space.
struct Pen<'a> {
    window: &'a mut Window,
    cx: &'a mut App,
    sc: f32,
    ox: f32,
    oy: f32,
}

impl<'a> Pen<'a> {
    fn p(&self, x: f32, y: f32) -> Point<Pixels> {
        point(px(self.ox + x * self.sc), px(self.oy + y * self.sc))
    }

    fn d(&self, v: f32) -> Pixels {
        px(v * self.sc)
    }

    fn rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        fill: Option<Hsla>,
        stroke: Option<Hsla>,
    ) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.window.paint_quad(PaintQuad {
            bounds: Bounds { origin: self.p(x, y), size: size(self.d(w), self.d(h)) },
            corner_radii: Corners::all(self.d(radius)),
            background: fill.unwrap_or_else(transparent_black).into(),
            border_widths: Edges::all(if stroke.is_some() { self.d(1.0) } else { px(0.0) }),
            border_color: stroke.unwrap_or_else(transparent_black),
            border_style: BorderStyle::default(),
        });
    }

    fn poly(&mut self, pts: &[(f32, f32)], color: Hsla) {
        if pts.len() < 3 {
            return;
        }
        let mut b = PathBuilder::default();
        b.move_to(self.p(pts[0].0, pts[0].1));
        for pt in &pts[1..] {
            b.line_to(self.p(pt.0, pt.1));
        }
        b.close();
        if let Ok(path) = b.build() {
            self.window.paint_path(path, color);
        }
    }

    fn line(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, width: f32, color: Hsla) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.001 {
            return;
        }
        let nx = -dy / len * width / 2.0;
        let ny = dx / len * width / 2.0;
        self.poly(
            &[
                (x1 + nx, y1 + ny),
                (x2 + nx, y2 + ny),
                (x2 - nx, y2 - ny),
                (x1 - nx, y1 - ny),
            ],
            color,
        );
    }

    fn dot(&mut self, x: f32, y: f32, r: f32, color: Hsla) {
        self.rect(x - r, y - r, r * 2.0, r * 2.0, r, Some(color), None);
    }

    fn arrow(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, color: Hsla) {
        self.line(x1, y1, x2, y2, 2.0, color);
        let a = (y2 - y1).atan2(x2 - x1);
        let s = 8.0;
        let p1 = (x2 - s * (a - 0.55).cos(), y2 - s * (a - 0.55).sin());
        let p2 = (x2 - s * (a + 0.55).cos(), y2 - s * (a + 0.55).sin());
        self.poly(&[(x2, y2), p1, p2], color);
    }

    fn ellipse(&mut self, x: f32, y: f32, w: f32, h: f32, color: Hsla) {
        let n = 64;
        let cx = x + w / 2.0;
        let cy = y + h / 2.0;
        let mut pts = Vec::with_capacity(n);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            pts.push((cx + w / 2.0 * a.cos(), cy + h / 2.0 * a.sin()));
        }
        self.poly(&pts, color);
    }

    fn ellipse_ring(&mut self, x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Hsla) {
        let n = 64;
        let cx = x + w / 2.0;
        let cy = y + h / 2.0;
        let rx = w / 2.0;
        let ry = h / 2.0;
        let ix = (rx - thickness).max(0.2);
        let iy = (ry - thickness).max(0.2);
        let mut pts = Vec::with_capacity(n * 2);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
        }
        for i in (0..n).rev() {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            pts.push((cx + ix * a.cos(), cy + iy * a.sin()));
        }
        self.poly(&pts, color);
    }

    fn bezier(
        &mut self,
        p0: (f32, f32),
        p1: (f32, f32),
        p2: (f32, f32),
        p3: (f32, f32),
        width: f32,
        color: Hsla,
    ) {
        let steps = 64;
        let mut prev = p0;
        self.dot(p0.0, p0.1, width / 2.0, color);
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let mt = 1.0 - t;
            let x = mt * mt * mt * p0.0
                + 3.0 * mt * mt * t * p1.0
                + 3.0 * mt * t * t * p2.0
                + t * t * t * p3.0;
            let y = mt * mt * mt * p0.1
                + 3.0 * mt * mt * t * p1.1
                + 3.0 * mt * t * t * p2.1
                + t * t * t * p3.1;
            self.line(prev.0, prev.1, x, y, width, color);
            self.dot(x, y, width / 2.0, color);
            prev = (x, y);
        }
    }

    fn text(
        &mut self,
        text: &str,
        font: VFont,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: u32,
        align: Align,
    ) {
        if text.is_empty() || w <= 0.0 {
            return;
        }
        let (family, base, weight) = font.parts();
        let size = f32::from(base) * self.sc;
        if size <= 0.5 {
            return;
        }
        let gpui_font = Font {
            family: family.into(),
            weight,
            ..Default::default()
        };
        let ts = self.window.text_system().clone();
        let max_w = w * self.sc;
        let mut lines: Vec<String> = Vec::new();
        for raw in text.split('\n') {
            let mut cur = String::new();
            for word in raw.split(' ') {
                let candidate = if cur.is_empty() {
                    word.to_string()
                } else {
                    format!("{cur} {word}")
                };
                let run = TextRun {
                    len: candidate.len(),
                    font: gpui_font.clone(),
                    color: hsl(color),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                };
                let shaped = ts.shape_line(candidate.clone().into(), px(size), &[run], None);
                if f32::from(shaped.width()) > max_w && !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                    cur = word.to_string();
                } else {
                    cur = candidate;
                }
            }
            lines.push(cur);
        }
        let line_h = size * 1.34;
        let block_h = line_h * lines.len() as f32;
        let top = self.oy + y * self.sc + (h * self.sc - block_h) / 2.0;
        let text_align = match align {
            Align::Center => TextAlign::Center,
            Align::Near => TextAlign::Left,
        };
        for (i, line) in lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let run = TextRun {
                len: line.len(),
                font: gpui_font.clone(),
                color: hsl(color),
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let shaped = ts.shape_line(line.clone().into(), px(size), &[run], None);
            let origin = point(
                px(self.ox + x * self.sc),
                px(top + i as f32 * line_h),
            );
            let _ = shaped.paint(
                origin,
                px(line_h),
                text_align,
                Some(px(max_w)),
                self.window,
                self.cx,
            );
        }
    }

    fn labeled_box(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        title: &str,
        sub: &str,
        accent: u32,
    ) {
        self.rect(x, y, w, h, 10.0, Some(hsl(c_surface2())), Some(hsl(accent)));
        if sub.is_empty() {
            self.text(title, VFont::Semi, x + 5.0, y + 4.0, w - 10.0, h - 8.0, c_text(), Align::Center);
        } else {
            self.text(title, VFont::Semi, x + 5.0, y + 7.0, w - 10.0, 22.0, c_text(), Align::Center);
            self.text(sub, VFont::Small, x + 6.0, y + 29.0, w - 12.0, h - 34.0, c_muted(), Align::Center);
        }
    }
}

fn paint_visual(kind: Visual, ru: bool) -> impl IntoElement {
    canvas(
        move |bounds, _window, _cx| bounds,
        move |bounds, _bounds, window, cx| {
            window.paint_quad(PaintQuad {
                bounds,
                corner_radii: Corners::all(px(0.0)),
                background: rgb(c_bg()).into(),
                border_widths: Edges::all(px(0.0)),
                border_color: transparent_black(),
                border_style: BorderStyle::default(),
            });
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            let sc = f32::min((w - 8.0) / VW, (h - 8.0) / VH);
            if sc <= 0.01 {
                return;
            }
            let ox = f32::from(bounds.origin.x) + (w - VW * sc) / 2.0;
            let oy = f32::from(bounds.origin.y) + (h - VH * sc) / 2.0;
            let mut pen = Pen { window, cx, sc, ox, oy };
            draw_visual(&mut pen, kind, ru);
        },
    )
    .size_full()
}

fn draw_visual(p: &mut Pen, kind: Visual, ru: bool) {
    match kind {
        Visual::SaveGame => draw_save_game(p, ru),
        Visual::FourPlaces => draw_four_places(p, ru),
        Visual::Loop => draw_loop(p, ru),
        Visual::Badges => draw_badges(p, ru),
        Visual::Staging => draw_staging(p, ru),
        Visual::Timeline => draw_timeline(p, ru),
        Visual::Branches => draw_branches(p, ru),
        Visual::Conflict => draw_conflict(p, ru),
        Visual::Remote => draw_remote(p, ru),
        Visual::Rewind => draw_rewind(p, ru),
        Visual::Console => draw_console(p, ru),
        Visual::Keys => draw_keys(p, ru),
        Visual::Question => draw_question(p, ru),
        Visual::Shield => draw_shield(p, ru),
        Visual::Command => draw_command(p, ru),
        Visual::CommandIndex => draw_command_index(p, ru),
    }
}

fn draw_save_game(p: &mut Pen, ru: bool) {
    p.text(
        pick(ru, "Git is a save button", "Git — это кнопка сохранения"),
        VFont::Semi,
        10.0,
        4.0,
        300.0,
        28.0,
        c_text(),
        Align::Center,
    );
    p.rect(10.0, 150.0, 108.0, 86.0, 8.0, Some(hsl(c_surface2())), Some(hsl(c_yellow())));
    p.rect(10.0, 134.0, 54.0, 22.0, 5.0, Some(hsl(c_surface2())), Some(hsl(c_yellow())));
    p.text(
        pick(ru, "FILES", "ФАЙЛЫ"),
        VFont::Semi,
        10.0,
        158.0,
        108.0,
        30.0,
        c_yellow(),
        Align::Center,
    );
    p.text(
        pick(ru, "your folder", "ваша папка"),
        VFont::Small,
        10.0,
        190.0,
        108.0,
        22.0,
        c_muted(),
        Align::Center,
    );
    p.arrow(120.0, 186.0, 172.0, 186.0, hsl(c_accent()));
    p.text(
        pick(ru, "commit", "коммит"),
        VFont::Small,
        112.0,
        152.0,
        68.0,
        22.0,
        c_accent(),
        Align::Center,
    );
    for i in 0..3 {
        let y = 58.0 + i as f32 * 78.0;
        let title = if ru {
            format!("СОХР. {}", i + 1)
        } else {
            format!("SAVE {}", i + 1)
        };
        p.labeled_box(180.0, y, 128.0, 64.0, &title, "", c_green());
    }
    p.text(
        pick(ru, "history", "история"),
        VFont::Small,
        180.0,
        298.0,
        128.0,
        22.0,
        c_muted(),
        Align::Center,
    );
    p.text(
        pick(ru, "A commit is a photo of the folder.", "Коммит — это фотография папки."),
        VFont::Body,
        14.0,
        330.0,
        292.0,
        46.0,
        c_text(),
        Align::Center,
    );
}

fn draw_four_places(p: &mut Pen, ru: bool) {
    let titles = [
        pick(ru, "Working folder", "Рабочая папка"),
        pick(ru, "Staging", "Индекс"),
        pick(ru, "Local history", "Локальная история"),
        pick(ru, "Remote (GitHub)", "Удалённый (GitHub)"),
    ];
    let subs = [
        pick(ru, "files you edit", "файлы, которые вы правите"),
        pick(ru, "waiting room", "комната ожидания"),
        pick(ru, "photo album on your PC", "фотоальбом на вашем ПК"),
        pick(ru, "copy in the cloud", "копия в облаке"),
    ];
    let colors = [c_accent(), c_yellow(), c_green(), c_purple()];
    for i in 0..4 {
        let y = 8.0 + i as f32 * 94.0;
        p.labeled_box(32.0, y, 256.0, 66.0, titles[i], subs[i], colors[i]);
        if i < 3 {
            p.arrow(160.0, y + 66.0, 160.0, y + 94.0, hsl(c_border()));
        }
    }
}

fn draw_loop(p: &mut Pen, ru: bool) {
    let steps = [
        pick(ru, "Pull", "Pull"),
        pick(ru, "Change files", "Изменить файлы"),
        pick(ru, "Look at the diff", "Посмотреть diff"),
        pick(ru, "Stage all", "Stage all"),
        pick(ru, "Commit, then Push", "Commit, затем Push"),
    ];
    for (i, step) in steps.iter().enumerate() {
        let y = 8.0 + i as f32 * 76.0;
        p.rect(22.0, y + 10.0, 30.0, 30.0, 15.0, Some(hsl(c_accent_deep())), None);
        p.text(
            &(i + 1).to_string(),
            VFont::Semi,
            22.0,
            y + 10.0,
            30.0,
            30.0,
            c_text(),
            Align::Center,
        );
        let accent = if i == steps.len() - 1 { c_accent() } else { c_border() };
        p.labeled_box(62.0, y, 204.0, 50.0, step, "", accent);
        if i < steps.len() - 1 {
            p.arrow(164.0, y + 50.0, 164.0, y + 76.0, hsl(c_border()));
        }
    }
    let last = 8.0 + 4.0 * 76.0 + 25.0;
    p.line(268.0, last, 298.0, last, 2.0, hsl(c_border()));
    p.line(298.0, last, 298.0, 33.0, 2.0, hsl(c_border()));
    p.arrow(298.0, 33.0, 268.0, 33.0, hsl(c_border()));
    p.text(
        pick(ru, "repeat", "повтор"),
        VFont::Small,
        240.0,
        40.0,
        54.0,
        20.0,
        c_faint(),
        Align::Near,
    );
}

fn draw_badges(p: &mut Pen, ru: bool) {
    let letters = ["M", "A", "D", "R", "U", "?"];
    let labels = [
        pick(ru, "modified", "изменён"),
        pick(ru, "added", "добавлен"),
        pick(ru, "deleted", "удалён"),
        pick(ru, "renamed", "переименован"),
        pick(ru, "conflict", "конфликт"),
        pick(ru, "new / untracked", "новый / не отслеживается"),
    ];
    let colors = [c_yellow(), c_green(), c_red(), c_purple(), c_red(), c_accent()];
    for i in 0..6 {
        let y = 8.0 + i as f32 * 62.0;
        let c = colors[i];
        p.rect(18.0, y, 46.0, 40.0, 8.0, Some(hsla_of(c, 38.0 / 255.0)), Some(hsl(c)));
        p.text(letters[i], VFont::Semi, 18.0, y, 46.0, 40.0, c, Align::Center);
        p.text(labels[i], VFont::Body, 78.0, y, 224.0, 40.0, c_text(), Align::Near);
    }
}

fn draw_staging(p: &mut Pen, ru: bool) {
    p.labeled_box(
        42.0,
        8.0,
        236.0,
        76.0,
        pick(ru, "Working folder", "Рабочая папка"),
        pick(ru, "your files", "ваши файлы"),
        c_accent(),
    );
    p.arrow(160.0, 84.0, 160.0, 122.0, hsl(c_yellow()));
    p.text(
        pick(ru, "Stage", "Stage"),
        VFont::Small,
        170.0,
        90.0,
        80.0,
        22.0,
        c_yellow(),
        Align::Near,
    );
    p.labeled_box(
        42.0,
        126.0,
        236.0,
        84.0,
        pick(ru, "Staging: waiting room", "Индекс: комната ожидания"),
        pick(ru, "what the next commit will contain", "то, что попадёт в следующий коммит"),
        c_yellow(),
    );
    p.arrow(160.0, 210.0, 160.0, 252.0, hsl(c_green()));
    p.text(
        pick(ru, "Commit", "Commit"),
        VFont::Small,
        170.0,
        218.0,
        80.0,
        22.0,
        c_green(),
        Align::Near,
    );
    p.labeled_box(
        42.0,
        256.0,
        236.0,
        76.0,
        pick(ru, "History", "История"),
        pick(ru, "saved photos", "сохранённые фотографии"),
        c_green(),
    );
    p.arrow(120.0, 250.0, 120.0, 218.0, hsl(c_faint()));
    p.text(
        pick(ru, "Unstage", "Unstage"),
        VFont::Small,
        18.0,
        224.0,
        90.0,
        22.0,
        c_faint(),
        Align::Near,
    );
}

fn draw_timeline(p: &mut Pen, ru: bool) {
    p.text(
        pick(ru, "save points", "точки сохранения"),
        VFont::Semi,
        10.0,
        4.0,
        300.0,
        24.0,
        c_text(),
        Align::Center,
    );
    p.line(24.0, 200.0, 296.0, 200.0, 2.0, hsl(c_border()));
    let marks = ["1", "2", "3", "4"];
    let msgs = [
        pick(ru, "Start", "Начало"),
        pick(ru, "Fix bug", "Исправить"),
        pick(ru, "Add page", "Добавить"),
        pick(ru, "Now", "Сейчас"),
    ];
    for i in 0..4 {
        let x = 46.0 + i as f32 * 78.0;
        p.dot(x, 200.0, 6.0, hsl(if i == 3 { c_green() } else { c_accent() }));
        let label = format!("{}{}", pick(ru, "Save ", "Сохр. "), marks[i]);
        p.text(&label, VFont::Small, x - 34.0, 160.0, 68.0, 24.0, c_muted(), Align::Center);
        p.text(msgs[i], VFont::Body, x - 40.0, 214.0, 80.0, 40.0, c_text(), Align::Center);
    }
    p.text("HEAD", VFont::Small, 262.0, 22.0, 54.0, 22.0, c_green(), Align::Center);
    p.line(308.0, 46.0, 308.0, 184.0, 2.0, hsl(c_green()));
    p.arrow(308.0, 184.0, 292.0, 196.0, hsl(c_green()));
    p.text(
        pick(ru, "Older saves are always kept.", "Старые сохранения всегда остаются."),
        VFont::Small,
        20.0,
        290.0,
        280.0,
        30.0,
        c_faint(),
        Align::Center,
    );
}

fn draw_branches(p: &mut Pen, ru: bool) {
    p.line(24.0, 300.0, 296.0, 300.0, 2.5, hsl(c_accent()));
    p.bezier(
        (100.0, 300.0),
        (128.0, 180.0),
        (190.0, 180.0),
        (226.0, 300.0),
        2.5,
        hsl(c_purple()),
    );

    for (x, y, c) in [
        (46.0, 300.0, c_accent()),
        (100.0, 300.0, c_accent()),
        (166.0, 300.0, c_accent()),
        (226.0, 300.0, c_accent()),
        (292.0, 300.0, c_green()),
        (150.0, 223.0, c_purple()),
        (190.0, 190.0, c_purple()),
        (206.0, 240.0, c_purple()),
    ] {
        p.dot(x, y, 6.0, hsl(c));
    }

    p.text("main", VFont::Semi, 24.0, 314.0, 100.0, 24.0, c_accent(), Align::Near);
    p.text(
        pick(ru, "feature", "ветка"),
        VFont::Semi,
        150.0,
        120.0,
        100.0,
        24.0,
        c_purple(),
        Align::Near,
    );
    p.text(
        pick(ru, "try something", "попробовать"),
        VFont::Small,
        120.0,
        145.0,
        130.0,
        22.0,
        c_muted(),
        Align::Near,
    );
    p.text(
        pick(ru, "merge", "слияние"),
        VFont::Small,
        232.0,
        275.0,
        70.0,
        22.0,
        c_green(),
        Align::Near,
    );
}

fn draw_conflict(p: &mut Pen, ru: bool) {
    p.labeled_box(
        14.0,
        18.0,
        136.0,
        82.0,
        pick(ru, "Your line", "Ваша строка"),
        pick(ru, "current", "текущая"),
        c_accent(),
    );
    p.labeled_box(
        170.0,
        18.0,
        136.0,
        82.0,
        pick(ru, "Their line", "Их строка"),
        pick(ru, "incoming", "входящая"),
        c_red(),
    );
    p.arrow(82.0, 100.0, 118.0, 150.0, hsl(c_accent()));
    p.arrow(238.0, 100.0, 202.0, 150.0, hsl(c_red()));
    p.labeled_box(
        66.0,
        154.0,
        188.0,
        92.0,
        pick(ru, "CONFLICT", "КОНФЛИКТ"),
        pick(ru, "Git stops and asks you", "Git останавливается и\nспрашивает"),
        c_red(),
    );
    p.text(
        "<<<<<<<   =======   >>>>>>>",
        VFont::Mono,
        12.0,
        268.0,
        296.0,
        26.0,
        c_yellow(),
        Align::Center,
    );
    p.text(
        pick(ru, "Nobody is in trouble. Choose a side.", "Никто не провинился. Просто выберите сторону."),
        VFont::Small,
        12.0,
        308.0,
        296.0,
        46.0,
        c_muted(),
        Align::Center,
    );
}

fn draw_remote(p: &mut Pen, ru: bool) {
    p.labeled_box(
        14.0,
        116.0,
        108.0,
        104.0,
        pick(ru, "This PC", "Этот ПК"),
        pick(ru, "your repo", "ваш\nрепозиторий"),
        c_accent(),
    );
    cloud(p, 190.0, 92.0, 116.0, 70.0, c_accent());
    p.text("GitHub", VFont::Semi, 190.0, 62.0, 116.0, 24.0, c_text(), Align::Center);

    p.arrow(128.0, 158.0, 184.0, 158.0, hsl(c_green()));
    p.text("push", VFont::Small, 130.0, 128.0, 56.0, 22.0, c_green(), Align::Center);
    p.arrow(184.0, 186.0, 128.0, 186.0, hsl(c_yellow()));
    p.text("pull", VFont::Small, 130.0, 190.0, 56.0, 22.0, c_yellow(), Align::Center);

    p.text(
        pick(ru, "Fetch checks. Pull takes. Push sends.", "Fetch проверяет. Pull забирает. Push отправляет."),
        VFont::Small,
        12.0,
        268.0,
        296.0,
        46.0,
        c_muted(),
        Align::Center,
    );
}

fn cloud(p: &mut Pen, x: f32, y: f32, w: f32, h: f32, c: u32) {
    let fill = hsl(c_surface2());
    let stroke = hsl(c);
    let shapes = [
        (x + 2.0, y + 18.0, w * 0.48, h * 0.58),
        (x + w * 0.24, y + 2.0, w * 0.5, h * 0.76),
        (x + w * 0.5, y + 20.0, w * 0.48, h * 0.56),
    ];
    for (sx, sy, sw, sh) in shapes {
        p.ellipse(sx, sy, sw, sh, fill);
    }
    p.rect(x + w * 0.18, y + h * 0.52, w * 0.64, h * 0.34, 0.0, Some(fill), None);
    for (sx, sy, sw, sh) in shapes {
        p.ellipse_ring(sx, sy, sw, sh, 2.0, stroke);
    }
    p.line(x + w * 0.18, y + h * 0.86, x + w * 0.82, y + h * 0.86, 2.0, stroke);
}

fn draw_rewind(p: &mut Pen, ru: bool) {
    p.text(
        pick(ru, "the time machine", "машина времени"),
        VFont::Semi,
        10.0,
        4.0,
        300.0,
        24.0,
        c_text(),
        Align::Center,
    );
    p.arrow(278.0, 52.0, 52.0, 52.0, hsl(c_yellow()));
    p.text("reflog", VFont::Small, 120.0, 20.0, 80.0, 22.0, c_yellow(), Align::Center);

    p.labeled_box(14.0, 96.0, 86.0, 106.0, pick(ru, "Save 1", "Сохр. 1"), pick(ru, "old", "старое"), c_border());
    p.labeled_box(116.0, 96.0, 86.0, 106.0, pick(ru, "Save 2", "Сохр. 2"), pick(ru, "older", "старее"), c_border());
    p.labeled_box(
        218.0,
        96.0,
        86.0,
        106.0,
        pick(ru, "Save 3", "Сохр. 3"),
        pick(ru, "current", "текущее"),
        c_green(),
    );

    p.arrow(206.0, 232.0, 206.0, 268.0, hsl(c_red()));
    p.text(
        pick(ru, "Discard = shred", "Discard = уничтожить"),
        VFont::Small,
        120.0,
        270.0,
        180.0,
        22.0,
        c_red(),
        Align::Center,
    );
    p.text(
        pick(ru, "Unstage is safe.", "Unstage безопасен."),
        VFont::Small,
        20.0,
        304.0,
        280.0,
        22.0,
        c_muted(),
        Align::Center,
    );
}

fn draw_console(p: &mut Pen, ru: bool) {
    p.rect(14.0, 18.0, 292.0, 330.0, 10.0, Some(hsl(c_console_bg())), Some(hsl(c_border())));
    p.ellipse(30.0, 34.0, 10.0, 10.0, hsl(c_red()));
    p.ellipse(46.0, 34.0, 10.0, 10.0, hsl(c_yellow()));
    p.ellipse(62.0, 34.0, 10.0, 10.0, hsl(c_green()));

    p.text("$ git status", VFont::Mono, 28.0, 66.0, 264.0, 22.0, c_green(), Align::Near);
    p.text("On branch main", VFont::Mono, 28.0, 94.0, 264.0, 22.0, c_muted(), Align::Near);
    p.text("nothing to commit", VFont::Mono, 28.0, 118.0, 264.0, 22.0, c_muted(), Align::Near);
    p.text("$ git log --oneline", VFont::Mono, 28.0, 154.0, 264.0, 22.0, c_green(), Align::Near);
    p.text("a1b2c3d  Add page", VFont::Mono, 28.0, 182.0, 264.0, 22.0, c_text(), Align::Near);
    p.text("e4f5g6h  Fix bug", VFont::Mono, 28.0, 206.0, 264.0, 22.0, c_text(), Align::Near);
    p.text("$ _", VFont::Mono, 28.0, 248.0, 264.0, 22.0, c_green(), Align::Near);
    p.text(
        pick(ru, "Copy commands here. Read them first.", "Копируйте команды сюда. Но сначала читайте."),
        VFont::Small,
        24.0,
        292.0,
        272.0,
        38.0,
        c_muted(),
        Align::Center,
    );
}

fn draw_keys(p: &mut Pen, ru: bool) {
    p.labeled_box(16.0, 18.0, 136.0, 104.0, "F1", pick(ru, "this guide", "эта справка"), c_accent());
    p.labeled_box(168.0, 18.0, 136.0, 104.0, "F5", pick(ru, "refresh", "обновить"), c_green());
    p.labeled_box(16.0, 142.0, 136.0, 104.0, "Ctrl+Enter", pick(ru, "commit", "коммит"), c_yellow());
    p.labeled_box(168.0, 142.0, 136.0, 104.0, "Ctrl+O", pick(ru, "open a repo", "открыть репо"), c_purple());
    p.text(
        pick(ru, "You do not need more.", "Больше не нужно."),
        VFont::Small,
        20.0,
        272.0,
        280.0,
        30.0,
        c_muted(),
        Align::Center,
    );
}

fn draw_question(p: &mut Pen, ru: bool) {
    p.rect(34.0, 24.0, 252.0, 142.0, 26.0, Some(hsl(c_surface2())), Some(hsl(c_accent())));
    p.text(
        "?",
        VFont::Big,
        34.0,
        24.0,
        252.0,
        142.0,
        c_accent(),
        Align::Center,
    );
    p.poly(&[(120.0, 164.0), (174.0, 164.0), (142.0, 214.0)], hsl(c_surface2()));
    p.text(
        pick(ru, "Read first. Click later.", "Сначала прочитайте. Потом нажимайте."),
        VFont::Body,
        16.0,
        222.0,
        288.0,
        30.0,
        c_muted(),
        Align::Center,
    );
    p.labeled_box(14.0, 278.0, 90.0, 62.0, pick(ru, "Why?", "Почему?"), "", c_border());
    p.labeled_box(114.0, 278.0, 90.0, 62.0, pick(ru, "Where?", "Где?"), "", c_border());
    p.labeled_box(214.0, 278.0, 90.0, 62.0, pick(ru, "What now?", "Что делать?"), "", c_border());
}

fn draw_shield(p: &mut Pen, ru: bool) {
    let pts = [
        (160.0, 18.0),
        (262.0, 58.0),
        (246.0, 210.0),
        (160.0, 292.0),
        (74.0, 210.0),
        (58.0, 58.0),
    ];
    p.poly(&pts, hsl(c_green()));
    let cx = pts.iter().map(|q| q.0).sum::<f32>() / pts.len() as f32;
    let cy = pts.iter().map(|q| q.1).sum::<f32>() / pts.len() as f32;
    let inner: Vec<(f32, f32)> = pts
        .iter()
        .map(|q| {
            let dx = q.0 - cx;
            let dy = q.1 - cy;
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let k = (len - 3.0).max(0.0) / len;
            (cx + dx * k, cy + dy * k)
        })
        .collect();
    p.poly(&inner, hsl(c_surface2()));

    p.line(112.0, 148.0, 146.0, 184.0, 9.0, hsl(c_green()));
    p.line(146.0, 184.0, 212.0, 102.0, 9.0, hsl(c_green()));
    p.dot(112.0, 148.0, 4.5, hsl(c_green()));
    p.dot(146.0, 184.0, 4.5, hsl(c_green()));
    p.dot(212.0, 102.0, 4.5, hsl(c_green()));

    p.text(
        pick(ru, "commit often", "коммитьте часто"),
        VFont::Small,
        50.0,
        304.0,
        220.0,
        22.0,
        c_green(),
        Align::Center,
    );
    p.text(
        pick(ru, "pull before push", "pull перед push"),
        VFont::Small,
        50.0,
        328.0,
        220.0,
        22.0,
        c_muted(),
        Align::Center,
    );
    p.text(
        pick(ru, "no force push", "без force push"),
        VFont::Small,
        50.0,
        352.0,
        220.0,
        22.0,
        c_muted(),
        Align::Center,
    );
}

fn draw_command(p: &mut Pen, ru: bool) {
    p.rect(14.0, 18.0, 292.0, 330.0, 10.0, Some(hsl(c_console_bg())), Some(hsl(c_border())));
    p.ellipse(30.0, 34.0, 10.0, 10.0, hsl(c_red()));
    p.ellipse(46.0, 34.0, 10.0, 10.0, hsl(c_yellow()));
    p.ellipse(62.0, 34.0, 10.0, 10.0, hsl(c_green()));

    p.text("$ git help -a", VFont::Mono, 28.0, 60.0, 264.0, 22.0, c_green(), Align::Near);
    p.text(
        pick(ru, "everyday commands", "каждодневные команды"),
        VFont::Small,
        28.0,
        88.0,
        264.0,
        22.0,
        c_muted(),
        Align::Near,
    );

    let cmds = [
        "status",
        "add -A",
        "commit -m",
        "log --oneline",
        "switch -c",
        "pull --rebase",
        "push",
    ];
    for (i, cmd) in cmds.iter().enumerate() {
        let y = 118.0 + i as f32 * 28.0;
        p.text(
            &format!("git {cmd}"),
            VFont::Mono,
            36.0,
            y,
            244.0,
            22.0,
            c_text(),
            Align::Near,
        );
    }

    p.text(
        pick(ru, "Read first. Then press Enter.", "Сначала прочитайте. Потом Enter."),
        VFont::Small,
        24.0,
        316.0,
        272.0,
        26.0,
        c_faint(),
        Align::Center,
    );
}

fn draw_command_index(p: &mut Pen, ru: bool) {
    p.text(
        pick(ru, "a few of the commands", "несколько команд"),
        VFont::Small,
        16.0,
        12.0,
        288.0,
        22.0,
        c_muted(),
        Align::Center,
    );

    let chips = [
        "status", "add", "commit", "log", "diff", "switch", "merge", "fetch", "pull", "push", "reset",
        "stash",
    ];
    let colors = [
        c_accent(), c_green(), c_yellow(), c_purple(), c_accent(), c_yellow(), c_purple(), c_green(), c_yellow(), c_accent(), c_red(), c_purple(),
    ];
    for (i, chip) in chips.iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let x = 16.0 + col as f32 * 96.0;
        let y = 48.0 + row as f32 * 60.0;
        let c = colors[i];
        p.rect(x, y, 88.0, 42.0, 8.0, Some(hsla_of(c, 30.0 / 255.0)), Some(hsl(c)));
        p.text(
            &format!("git {chip}"),
            VFont::Mono,
            x + 4.0,
            y + 4.0,
            80.0,
            34.0,
            c,
            Align::Center,
        );
    }

    p.text(
        pick(ru, "git help -a lists every command.", "git help -a покажет все команды."),
        VFont::Small,
        16.0,
        306.0,
        288.0,
        30.0,
        c_faint(),
        Align::Center,
    );
}
