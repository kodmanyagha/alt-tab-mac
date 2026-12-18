// SPDX-License-Identifier: GPL-3.0-or-later

mod checker;
mod latest_release;

pub use checker::{
    UpdateStatus, available_update, check_now, is_checking, last_status, open_download_page, start_automatic_checks,
};
