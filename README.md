<div align="center">
  <h1>Dioxus Components</h1>
  <p><strong>Accessible, customizable components for Dioxus.</strong></p>
</div>

<div align="center">
  <!-- Crates version -->
  <a href="https://crates.io/crates/dioxus-primitives">
    <img src="https://img.shields.io/crates/v/dioxus-primitives.svg?style=flat-square"
    alt="Crates.io version" />
  </a>
  <!-- Downloads -->
  <a href="https://crates.io/crates/dioxus-primitives">
    <img src="https://img.shields.io/crates/d/dioxus-primitives.svg?style=flat-square"
      alt="Download" />
  </a>
  <!-- docs -->
  <a href="https://docs.rs/dioxus-primitives">
    <img src="https://img.shields.io/badge/docs-latest-blue.svg?style=flat-square"
      alt="docs.rs docs" />
  </a>
</div>

---

<br/>

Dioxus Components is a shadcn style component library for Dioxus built on top of the unstyled [Dioxus primitives](https://crates.io/crates/dioxus-primitives) library. The unstyled primitives serve as the foundation for building accessible and customizable UI components in Dioxus applications. The styled versions serve as a starting point to develop your own design system.

## Getting started

First, explore the [component gallery](https://dioxuslabs.github.io/dioxus-components/) to find the components you want to use.

Once you find a component, you can add it to your project with the Dioxus CLI. If you don't already have `dx` installed, you can do so with:

```
cargo install dioxus-cli
```

Then, you can add a component to your project with:

```
dx components add button
```

This will create a `components` folder in your project (if it doesn't already exist) and add the `Button` component files to it. If this is your first time adding a component, it will also prompt you to add a link to `/assets/dx-components.css` at the root of your app to provide the theme for your app.

### Using with Dioxus 0.7

The `main` branch targets Dioxus 0.8. Components compatible with Dioxus 0.7 live on the `v0.7` branch.

- **`dx 0.7.11+`**: defaults to the `v0.7` branch automatically.
- **`dx 0.7.0`–`0.7.10`**: pin the registry to `origin/v0.7` in `Dioxus.toml` (the `origin/` prefix is required on `0.7.0`–`0.7.10` and also works on `0.7.11+`):

```toml
[components.registry]
git = "https://github.com/dioxuslabs/components"
rev = "origin/v0.7"
```

Or pass the flags per command:

```sh
dx components add button --git https://github.com/dioxuslabs/components --rev origin/v0.7
```

If an older `dx` previously cached `main`, run `dx components clean` to clear the local cache.

### Using the components as a library

The styled components are also available as the `dioxus-components` library crate, if you would rather depend on them than copy their source. See [`components/README.md`](./components/README.md).

## Contributing

### Project structure

This repository contains these main crates:
- `dioxus-primitives`: The core unstyled component library.
- `dioxus-components` (in `components/`): The shadcn-styled components built on `dioxus-primitives`. Each component lives in `components/src/components/<name>/` with its `component.rs`, `style.css` and `component.json`. This is the registry `dx components add` copies from.
- `preview`: A library containing the Dioxus application that showcases the components from `dioxus-components`, with each component's docs and demo variants in `preview/src/components/<name>/`.
- `preview-web`: The binary that launches the preview on Web, Desktop, and Fullstack.
- `preview-native`: The binary that launches the preview on Dioxus Native.

### Adding new components

If you want to add a new component, you should:
1. If there is any new interaction logic or accessibility features required, implement an unstyled component in the `dioxus-primitives` crate. When adding components to the primitives library, ensure:
    - It adheres to the [WAI-ARIA Authoring Practices for accessibility](https://www.w3.org/WAI/standards-guidelines/aria/).
    - All styling can be modified via props. Every element should spread attributes and children from the props
2. In the `dioxus-components` crate, create a styled version of the component using shadcn styles in `components/src/components/<name>/` and add it to `components/src/components/mod.rs` and the root `component.json`. This is the styled version `dx components` will add to projects.
3. In the `preview` crate, add the component's `docs.md` and demo `variants` in `preview/src/components/<name>/` and register it in `preview/src/components/mod.rs`.
4. Add tests in `playwright` to ensure the component behaves as expected.

### Testing changes

The components use a combination of unit tests with cargo, css linting, and end-to-end tests with Playwright.

To run the unit tests for the `dioxus-primitives` crate, use:

```sh
cargo test -p dioxus-primitives
```

To run the CSS linting, use:

```sh
npm install
npx stylelint "preview/**/*.css" "components/**/*.css"
```

To run the Playwright end-to-end tests, use:

```sh
cd playwright
npm install
npx playwright test
```

### Running the preview

To test your changes, you can run the preview application. For a desktop build, use:

```sh
dx serve -p preview-web --desktop
```

or for the web build:

```sh
dx serve -p preview-web --web
```

For Dioxus Native, use the platform flag for your operating system:

```sh
dx serve -p preview-native --linux --renderer native
```

Replace `--linux` with `--macos` or `--windows` as appropriate.

## License

This project is dual licensed under the [MIT](./LICENSE-MIT) and [Apache 2.0](./LICENSE-APACHE) licenses.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in this repository, by you, shall be licensed as MIT or Apache 2.0, without any additional terms or conditions.
