use super::{theme_name, NativeTheme};
use blitz_dom::{ns, Attribute, BaseDocument, LocalName, QualName};
use dioxus::native::{DioxusDocument, DocumentConfig, NodeHandle, NodeId, SubDocumentAttr};
use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[component]
pub(crate) fn BlockPreview(component: fn() -> Element) -> Element {
    let theme = use_context::<NativeTheme>();
    let mut frame = use_signal(|| None::<SubDocumentAttr>);

    rsx! {
        web-view {
            style: "display: block; box-sizing: border-box; width: 100%; height: 600px; border: 1px solid var(--primary-color-6); border-radius: 0.5em;",
            "__webview_document": frame(),
            onmounted: move |event| {
                let Some(handle) = event.data().downcast::<NodeHandle>().cloned() else {
                    return;
                };
                let config = {
                    let parent = handle.doc();
                    DocumentConfig {
                        net_provider: Some(parent.net_provider.clone()),
                        shell_provider: Some(parent.shell_provider.clone()),
                        html_parser_provider: Some(parent.html_parser_provider.clone()),
                        ..Default::default()
                    }
                };
                frame.set(Some(SubDocumentAttr::new(block_document(component, theme, config))));
            },
        }
    }
}

fn block_document(
    component: fn() -> Element,
    theme: NativeTheme,
    config: DocumentConfig,
) -> DioxusDocument {
    let vdom = VirtualDom::new_with_props(block, (component, theme));
    let mut doc = DioxusDocument::new(vdom, config);
    let head = doc.inner.borrow().query_selector("head").unwrap().unwrap();
    doc.vdom
        .provide_root_context::<Rc<dyn document::Document>>(Rc::new(BlockHead {
            inner: doc.inner.clone(),
            head,
        }));
    doc.initial_build();
    doc
}

fn block((component, dark): (fn() -> Element, NativeTheme)) -> Element {
    #[allow(non_snake_case)]
    let Comp = component;
    let theme = theme_name((dark.0)());
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/main.css") }
        document::Link { rel: "stylesheet", href: asset!("/assets/dx-components-theme.css") }
        div { class: "dx-native-preview", "data-theme": theme, Comp {} }
    }
}

struct BlockHead {
    inner: Rc<RefCell<BaseDocument>>,
    head: NodeId,
}

impl document::Document for BlockHead {
    fn eval(&self, script: String) -> document::Eval {
        document::Document::eval(&document::NoOpDocument, script)
    }

    fn create_head_element(
        &self,
        name: &str,
        attributes: &[(&str, String)],
        contents: Option<String>,
    ) {
        let mut document = self.inner.borrow_mut();
        let mut writer = document.mutate();
        let attrs = attributes
            .iter()
            .map(|(name, value)| Attribute {
                name: QualName::new(None, ns!(), LocalName::from(*name)),
                value: value.clone(),
            })
            .collect();
        let node =
            writer.create_element(QualName::new(None, ns!(html), LocalName::from(name)), attrs);
        writer.append_children(self.head, &[node]);
        if let Some(contents) = contents {
            let text = writer.create_text_node(&contents);
            writer.append_children(node, &[text]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blitz_dom::Document;

    #[test]
    fn sidebar_keyboard_listener_exits_when_eval_is_unsupported() {
        let shell = VirtualDom::new(VNode::empty);
        let dark = shell.in_scope(ScopeId::ROOT, || Signal::new(false));
        let mut frame = block_document(
            crate::components::sidebar::variants::main::Demo,
            NativeTheme(dark),
            DocumentConfig::default(),
        );
        frame.poll(None);
        assert!(frame
            .inner()
            .query_selector("[data-slot=sidebar-wrapper]")
            .unwrap()
            .is_some());
    }

    #[test]
    fn block_document_follows_the_shell_theme() {
        let shell = VirtualDom::new(VNode::empty);
        let mut dark = shell.in_scope(ScopeId::ROOT, || Signal::new(false));
        let mut frame = block_document(VNode::empty, NativeTheme(dark), DocumentConfig::default());
        assert!(frame
            .inner()
            .query_selector("[data-theme=light]")
            .unwrap()
            .is_some());
        assert!(frame
            .inner()
            .query_selector("head link[rel=stylesheet]")
            .unwrap()
            .is_some());

        dark.set(true);
        assert!(frame.poll(None));
        assert!(frame
            .inner()
            .query_selector("[data-theme=dark]")
            .unwrap()
            .is_some());
    }
}
