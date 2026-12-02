use blitz_dom::{ns, Attribute, BaseDocument, LocalName, QualName};
use dioxus::native::{DioxusDocument, DocumentConfig, NodeHandle, NodeId, SubDocumentAttr};
use dioxus::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

#[component]
pub(crate) fn BlockPreview(component: fn() -> Element) -> Element {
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
                frame.set(Some(SubDocumentAttr::new(block_document(component, config))));
            },
        }
    }
}

fn block_document(component: fn() -> Element, config: DocumentConfig) -> DioxusDocument {
    let vdom = VirtualDom::new_with_props(block, component);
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

fn block(component: fn() -> Element) -> Element {
    #[allow(non_snake_case)]
    let Comp = component;
    rsx! {
        document::Link { rel: "stylesheet", href: asset!("/assets/main.css") }
        document::Link { rel: "stylesheet", href: asset!("/assets/dx-components-theme.css") }
        Comp {}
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
        let mut frame = block_document(
            crate::components::sidebar::variants::main::Demo,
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
    fn block_document_loads_its_own_preview_stylesheets_without_an_override() {
        let frame = block_document(VNode::empty, DocumentConfig::default());
        let document = frame.inner();
        assert_eq!(
            document
                .query_selector_all("head link[rel=stylesheet]")
                .unwrap()
                .len(),
            2
        );
        assert!(document.query_selector("[data-theme]").unwrap().is_none());
    }
}
