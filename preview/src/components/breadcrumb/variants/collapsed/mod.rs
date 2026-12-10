use super::super::component::*;
use dioxus::prelude::*;

#[component]
pub fn Demo() -> Element {
    let base = router().prefix().unwrap_or_default();
    rsx! {
        Breadcrumb {
            ancestors: vec![
                BreadcrumbLink::new("Home", format!("{base}/")),
                BreadcrumbLink::new("Demos", format!("{base}/demos")),
                BreadcrumbLink::new("Email client", format!("{base}/dashboard/email-client")),
            ],
            current: "Inbox",
            max_items: 3,
        }
    }
}
