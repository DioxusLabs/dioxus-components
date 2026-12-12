use dioxus::prelude::*;
use dioxus_primitives::dioxus_attributes::attributes;
use dioxus_primitives::popover::{PopoverContent, PopoverRoot, PopoverTrigger};

#[css_module("/src/components/breadcrumb/style.css")]
struct Styles;

/// An ancestor in the path. Links are ordered from the root to the immediate parent.
#[derive(Clone, PartialEq)]
pub struct BreadcrumbLink {
    pub label: String,
    pub href: String,
}

impl BreadcrumbLink {
    pub fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: href.into(),
        }
    }
}

/// Displays the current page and links to its ancestors.
/// `max_items` includes the current page and the overflow button when present.
#[component]
pub fn Breadcrumb(
    current: String,
    #[props(default)] ancestors: Vec<BreadcrumbLink>,
    #[props(default = 4)] max_items: usize,
    #[props(default = "More pages".into())] overflow_label: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    // Reserve slots for the root, overflow button and current page.
    let limit = max_items.max(3);
    let collapsed_end = if ancestors.len() >= limit {
        ancestors.len() - (limit - 3)
    } else {
        0
    };
    let (collapsed, visible) = ancestors.split_at(collapsed_end);

    rsx! {
        nav { aria_label: "Breadcrumb", ..attributes,
            ol { class: Styles::dx_breadcrumb_list, role: "list",
                if let Some((root, hidden)) = collapsed.split_first() {
                    li { a { href: root.href.clone(), "{root.label}" } }
                    li {
                        Overflow { label: overflow_label, links: hidden.to_vec() }
                    }
                }
                for link in visible {
                    li { a { href: link.href.clone(), "{link.label}" } }
                }
                li { span { aria_current: "page", "{current}" } }
            }
        }
    }
}

#[component]
fn Overflow(label: String, links: Vec<BreadcrumbLink>) -> Element {
    let mut open = use_signal(|| false);
    let mut trigger = use_signal(|| None::<std::rc::Rc<MountedData>>);

    let trigger_attributes = attributes!(button {
        "aria-label": label,
        "aria-expanded": open(),
        "aria-haspopup": "dialog",
        onmounted: move |event: MountedEvent| trigger.set(Some(event.data())),
    });

    rsx! {
        PopoverRoot {
            class: Styles::dx_breadcrumb_overflow,
            is_modal: false,
            open: open(),
            on_open_change: move |value| open.set(value),
            PopoverTrigger {
                attributes: trigger_attributes,
                span { aria_hidden: "true", "⋯" }
            }
            PopoverContent {
                class: Styles::dx_breadcrumb_panel.to_string(),
                ol { role: "list",
                    onkeydown: move |event: KeyboardEvent| {
                        if event.key() == Key::Named(NamedKey::Escape) {
                            event.stop_propagation();
                            open.set(false);
                            let button = trigger.peek().clone();
                            spawn(async move {
                                if let Some(button) = button {
                                    let _ = button.set_focus(true).await;
                                }
                            });
                        }
                    },
                    for (index, link) in links.into_iter().enumerate() {
                        li { a {
                            href: link.href,
                            onmounted: move |event| async move {
                                if index == 0 {
                                    let _ = event.set_focus(true).await;
                                }
                            },
                            onclick: move |_| open.set(false),
                            "{link.label}"
                        } }
                    }
                }
            }
        }
    }
}
