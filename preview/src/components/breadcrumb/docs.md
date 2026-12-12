Breadcrumb shows a page's location in a hierarchy. Pass ancestor links in path order and the current page label separately. The current page is announced to assistive technology and does not link to itself.

```rust
Breadcrumb {
    ancestors: vec![
        BreadcrumbLink::new("Home", "/"),
        BreadcrumbLink::new("Library", "/library"),
        BreadcrumbLink::new("Music", "/library/music"),
    ],
    current: "Albums",
    max_items: 3,
}
```

By default, up to four items fit before the path collapses. The limit includes the current page and, when needed, the overflow button. A minimum of three slots keeps the root, overflow button, and current page visible. Extra slots show the nearest ancestors. With no ancestors, only the current page is displayed.

Hidden ancestors remain ordinary links inside a non-modal popover. Use Tab to move through them or Escape to close the popover. Set `aria_label` to name the navigation landmark and `overflow_label` to translate the button's accessible name.
