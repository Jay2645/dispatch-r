//! Puts the shop in the web page's list of jobs. In the shop, a person looks
//! after the layout's cars and locomotives.

use dispatchrr_web_shell::frame::{Job, JobGroup};
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::message;

use crate::FindPage;

/// Opens the Find page. The shop has no other screens yet. The caller has to
/// share a [`LayoutItems`](crate::LayoutItems) as a
/// [Dioxus](https://dioxuslabs.com/) context.
pub const SHOP: Job = Job {
    view: View {
        name: "shop",
        draw: FindPage,
    },
    group: JobGroup::BehindTheScenes,
    is_common: true,
    label: || message("inventory-shop"),
    short_label: || message("inventory-shop"),
    summary: || message("inventory-shop-summary"),
    icon: "M4 5h16v6H4zM4 13h16v6H4zM10 8h4M10 16h4",
};
