// Copyright 2026 EditCOSMIC Contributors
// SPDX-License-Identifier: MPL-2.0

mod app;
mod document;
mod find;
mod gutter;
mod settings;
mod style;
mod syntax;

use std::path::PathBuf;

use cosmic::app::Settings;
use cosmic::iced::Size;

fn main() -> cosmic::iced::Result {
    let files: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .filter(|a| a != "--")
        .map(PathBuf::from)
        .collect();

    let settings = Settings::default()
        .antialiasing(true)
        .size(Size::new(1080.0, 720.0))
        .size_limits(
            cosmic::iced::Limits::NONE
                .min_width(520.0)
                .min_height(360.0),
        );

    cosmic::app::run::<app::EditCosmicApp>(settings, app::Flags { files })
}
