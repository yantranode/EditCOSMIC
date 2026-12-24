// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

//! Fast, viewport-culled line number gutter widget synchronized with `TextEditor`.

use cosmic::iced::advanced::layout::{self, Layout};
use cosmic::iced::advanced::renderer::{self, Quad, Renderer as _};
use cosmic::iced::advanced::text::{self, Renderer as _, Text};
use cosmic::iced::advanced::widget::{tree, Tree, Widget};
use cosmic::iced::advanced::{Clipboard, Shell};
use cosmic::iced::alignment::{Horizontal, Vertical};
use cosmic::iced::event::Event;
use cosmic::iced::font::Font;
use cosmic::iced::mouse;
use cosmic::iced::widget::text::LineHeight;
use cosmic::iced::{Border, Element, Length, Pixels, Point, Rectangle, Size};
use crate::style::PaperPalette;
use cosmic::Theme;

pub struct LineGutter<Message> {
    line_count: usize,
    active_line: usize,
    highlight_current_line: bool,
    font_size: f32,
    line_height_px: f32,
    top_padding: f32,
    bottom_padding: f32,
    font: Font,
    on_select_line: Option<Box<dyn Fn(usize) -> Message>>,
}

impl<Message> LineGutter<Message> {
    pub fn new(
        line_count: usize,
        active_line: usize,
        highlight_current_line: bool,
        font_size: f32,
        line_height_px: f32,
        top_padding: f32,
        bottom_padding: f32,
        font: Font,
    ) -> Self {
        Self {
            line_count: line_count.max(1),
            active_line,
            highlight_current_line,
            font_size,
            line_height_px,
            top_padding,
            bottom_padding,
            font,
            on_select_line: None,
        }
    }

    pub fn on_select_line(mut self, f: impl Fn(usize) -> Message + 'static) -> Self {
        self.on_select_line = Some(Box::new(f));
        self
    }

    fn width_for_digits(&self) -> f32 {
        let digits = self.line_count.ilog10() as usize + 1;
        let min_digits = digits.max(2);
        let char_w = (self.font_size * 0.60).max(6.5);
        (min_digits as f32) * char_w + 22.0
    }
}

impl<Message> Widget<Message, Theme, cosmic::Renderer> for LineGutter<Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::stateless()
    }

    fn state(&self) -> tree::State {
        tree::State::None
    }

    fn size(&self) -> Size<Length> {
        Size {
            width: Length::Fixed(self.width_for_digits()),
            height: Length::Shrink,
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &cosmic::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let w = self.width_for_digits();
        let h = self.top_padding + (self.line_count as f32) * self.line_height_px + self.bottom_padding;
        let size = limits.resolve(Length::Fixed(w), Length::Fixed(h), Size::new(w, h));
        layout::Node::new(size)
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut cosmic::Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let p = PaperPalette::from_theme(theme);

        let bg = p.canvas;
        let divider = p.hairline;
        let fg_muted = p.text.scale_alpha(0.28);
        let fg_active = p.text.scale_alpha(0.82);
        let active_strip = p.text.scale_alpha(0.035);

        // Gutter background.
        renderer.fill_quad(
            Quad {
                bounds,
                border: Border::default(),
                shadow: Default::default(),
                snap: true,
            },
            bg,
        );

        // Subtle vertical separator on the right edge.
        renderer.fill_quad(
            Quad {
                bounds: Rectangle {
                    x: bounds.x + bounds.width - 1.0,
                    y: bounds.y,
                    width: 1.0,
                    height: bounds.height,
                },
                border: Border::default(),
                shadow: Default::default(),
                snap: true,
            },
            divider,
        );

        // Determine visible line range so we only draw lines intersecting `viewport`.
        let vis_top = (viewport.y - bounds.y - self.top_padding).max(0.0);
        let vis_bottom = (viewport.y + viewport.height - bounds.y - self.top_padding).max(0.0);

        let first_line = (vis_top / self.line_height_px).floor() as usize;
        let last_line = ((vis_bottom / self.line_height_px).ceil() as usize + 1)
            .min(self.line_count);

        let num_font_size = (self.font_size - 2.0).max(9.5);
        let text_width = (bounds.width - 10.0).max(12.0);

        for line in first_line..last_line {
            let y = bounds.y + self.top_padding + (line as f32) * self.line_height_px;
            let is_active = self.highlight_current_line && line == self.active_line;

            if is_active {
                renderer.fill_quad(
                    Quad {
                        bounds: Rectangle {
                            x: bounds.x,
                            y,
                            width: (bounds.width - 1.0).max(0.0),
                            height: self.line_height_px,
                        },
                        border: Border::default(),
                        shadow: Default::default(),
                        snap: true,
                    },
                    active_strip,
                );
            }

            let text = Text {
                content: (line + 1).to_string(),
                bounds: Size::new(text_width, self.line_height_px),
                size: Pixels(num_font_size),
                line_height: LineHeight::Absolute(Pixels(self.line_height_px)),
                font: self.font,
                align_x: Horizontal::Right.into(),
                align_y: Vertical::Center,
                shaping: text::Shaping::Basic,
                wrapping: text::Wrapping::None,
                ellipsize: text::Ellipsize::None,
            };

            let pos = Point::new(bounds.x + text_width, y + self.line_height_px * 0.5);
            renderer.fill_text(
                text,
                pos,
                if is_active { fg_active } else { fg_muted },
                *viewport,
            );
        }
    }

    fn update(
        &mut self,
        _tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &cosmic::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        if let Some(callback) = &self.on_select_line {
            if let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event {
                let bounds = layout.bounds();
                if let Some(pos) = cursor.position_in(bounds) {
                    let rel_y = (pos.y - self.top_padding).max(0.0);
                    let line = ((rel_y / self.line_height_px).floor() as usize)
                        .min(self.line_count.saturating_sub(1));
                    shell.publish(callback(line));
                }
            }
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &cosmic::Renderer,
    ) -> mouse::Interaction {
        if self.on_select_line.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}

impl<'a, Message: 'a> From<LineGutter<Message>> for Element<'a, Message, Theme, cosmic::Renderer> {
    fn from(gutter: LineGutter<Message>) -> Self {
        Element::new(gutter)
    }
}
