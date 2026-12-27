//! The menu bar of macOS. The system takes the keys of copy, paste, undo and quit from it. Without
//! one they do nothing, in pages neither: `wry` leaves the Command keys of its views to it.
//!
//! A smaller form of the menu bar in the branch `feat/1.0-b8` (commit 3d9ddcf).

use std::cell::RefCell;

use muda::accelerator::{Accelerator, Code, Modifiers};
use muda::{Menu, MenuItem, PredefinedMenuItem as Item, Submenu};

use crate::branding;

/// The id of "Quit" in the events of `muda`.
pub const QUIT_MENU_ID: &str = "app:quit";

thread_local! {
    /// A menu bar that is dropped goes from the screen.
    static SHOWN: RefCell<Option<Menu>> = const { RefCell::new(None) };
}

/// Show the menu bar, with the words that `text` gives for the keys of the language files.
pub fn set_menu_bar(text: &dyn Fn(&str) -> String) {
    match build(text) {
        Ok(menu) => {
            menu.init_for_nsapp();
            SHOWN.replace(Some(menu));
        }
        Err(e) => tracing::error!("no menu bar: {e}"),
    }
}

fn build(text: &dyn Fn(&str) -> String) -> muda::Result<Menu> {
    // Not the quit of the system: the windows are closed first, and the session is saved.
    let quit = MenuItem::with_id(
        QUIT_MENU_ID,
        text("menuBar.quit"),
        true,
        Some(Accelerator::new(Modifiers::META, Code::KeyQ)),
    );
    let app = Submenu::with_items(branding::APP_NAME, true, &[&quit])?;
    let edit = Submenu::with_items(
        text("menuBar.edit"),
        true,
        &[
            &Item::undo(Some(&text("contextMenu.undo"))),
            &Item::redo(Some(&text("menuBar.redo"))),
            &Item::separator(),
            &Item::cut(Some(&text("contextMenu.cut"))),
            &Item::copy(Some(&text("contextMenu.copy"))),
            &Item::paste(Some(&text("contextMenu.paste"))),
            &Item::select_all(Some(&text("contextMenu.selectAll"))),
        ],
    )?;
    Menu::with_items(&[&app, &edit])
}
