# spark-ui

[![CI](https://github.com/spark-ui-rs/spark-ui/actions/workflows/ci.yml/badge.svg)](https://github.com/spark-ui-rs/spark-ui/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

spark-ui is a cross-platform UI framework for Rust. It brings a complete control library, a styled property system with data binding, control themes for three design languages and a GPU composition renderer, and it runs on macOS, Windows and Linux from one code base. An interface is written declaratively in Rust: builders for every control, an `rsx!` macro, fine-grained signals in the manner of SolidJS and Leptos, and React-like components with hooks and a reconciler. It can also be written in XAML that is compiled to Rust when the application is built. Both drive the same controls, themes and bindings and can be mixed in one application.

> **Status: 0.5.0.** `0.5.0` is the current release. It adds compiled `{x:Bind}` with compiled bindings by default, custom effects as runtime shaders on Skia and Vello, the portable media crates (video and camera), smaller executables (theme trimming on by default, builds without unwinding), idiomatic Rust types under the .NET-named API, and faster starts and frames for large trees; the Spark Studio crates ship with it ([CHANGELOG.md](CHANGELOG.md)). The framework runs on macOS, Windows and Linux (X11). The Wayland platform is built and tested on its own and is not selected by platform detection. Continuous integration covers macOS, Windows x64 and Linux under Xvfb, not a range of real devices. Within 0.5 the public API is kept; 0.6.0 may change it. See [Project status](#project-status).

Text is shaped with HarfBuzz. The default renderer is Vello; with the feature `skia`, Skia draws the text with the platform's text rendering settings: the contrast and gamma of ClearType on Windows, greyscale antialiasing on a high-density display, and colour emoji (`docs/porting/text-rendering.md`).

## Highlights

- **Declarative Rust UI, React-like.** `spark-ui-view` writes user interfaces in plain Rust: builders generated for every control and an `rsx!` macro for the tree; fine-grained signals, memos and effects for state; function components with hooks (`use_signal`, `use_effect`, `use_memo`, `use_context`, `use_future`) and a reconciler that patches the controls when a component runs again; keyed lists, error boundaries, suspense and a router; hot reload and an inspector ([below](#declarative-rust-ui), [compared with React](docs/declarative-ui-react.md)).
- **Or in XAML, compiled.** Markup is compiled to Rust source by the build script of a crate, with compiled bindings (`{x:Bind}`) and themes trimmed to what an application uses; it can also be loaded at run time. Rust and XAML views interoperate.
- **A complete control library.** Buttons, text input, items controls with virtualization, menus, the colour picker, navigation, pages, dialogs, the TreeDataGrid, rich text and media, with automation peers for the accessibility APIs of the platforms.
- **Themes for three design languages.** WinUI 3, Fluent and Simple, for every control, with light and dark variants, on a styling system of selectors, styles, control themes, resources and transitions.
- **GPU rendering.** A compositor with a render loop on its own thread, dirty-region tracking, server-side visuals and composition animations and effects as shaders. Vello is the default renderer; Skia, an optional feature behind the same contracts, renders through Graphite on Metal, Ganesh on OpenGL, ANGLE and Vulkan, or in software; HarfBuzz shapes text.
- **A full object model.** Styled and direct properties with value priorities, inheritance, coercion and change notification; logical and visual trees; routed events; layout; input, focus and gestures.
- **Data binding and MVVM.** Compiled and reflection-style binding paths, converters, multi-bindings, data validation and templates, with ReactiveUI and Rx as crates of the workspace.
- **A visual designer.** [Spark Studio](docs/designer/README.md) is a native designer built on the framework: an artboard with synchronized XAML, layers, editable properties, layout tools, preview stages, prototype flows and keyframe animation, on portable crates for lossless document editing, history, language services and collaboration. Run `cargo run -p spark-studio`.
- **Developer tools.** F12 opens the [developer tools](#developer-tools) on a running application: its trees, the properties of a control and where their values come from, its layout and styles, and the routed events.
- **Small and measured.** Themes and type tables are trimmed to what an application uses, shipped builds abort instead of unwinding, and frame cost, start time and size are held by a local performance gate ([binary size](docs/binary-size.md), [performance notes](docs/porting/desktop-performance.md)).
- **Safe Rust.** The controls, markup, XAML and theme crates contain no `unsafe` code. It is confined to a small part of the object model core and to the rendering, text shaping, platform and interop backends.

## Project status

The state per subsystem is tracked in [docs/porting/CRITICAL-PATH.md](docs/porting/CRITICAL-PATH.md). The checks that still need real hardware or a person at the screen are listed in [docs/porting/manual-verification.md](docs/porting/manual-verification.md). The projects it credits are named in [NOTICE.md](NOTICE.md).

### Framework

| Area | State |
|---|---|
| Property system, trees, layout, input, styling, resources | Complete, with the test suites of the model it follows |
| Data binding, animation, transitions | Complete |
| Media, text layout, fonts | Complete |
| Portable video, camera and shared textures | Shared frame leases and the video and camera controls; no native provider is in this repository |
| Compositor and render loop | Complete, including composition animations, custom visuals and the import of external GPU objects; the render loop runs on its own thread on the desktop |
| Controls | The control set, including items controls, text input, menus, pages, the colour picker, the managed dialogs and automation peers |
| XAML | The run-time loader with its test suites, and compilation of markup to Rust source in build scripts (used by the themes and the dialogs); hot reload and parts of the build integration are open |
| Themes | Fluent, Simple and WinUI 3, for every control (WinUI 3: [progress](docs/porting/winui-theme/PROGRESS.md), [deviations](docs/porting/winui-theme/DEVIATIONS.md), [comparison with native WinUI 3](docs/porting/winui-theme-gallery.md)) |
| Skia and HarfBuzz backends | Complete; Skia is an optional feature (`skia`) beside the default Vello renderer |
| Developer tools | `spark-ui-diagnostics`, attached with F12, with the TreeDataGrid as the property grid |
| Behaviors | The object model of Xaml.Behaviors, the classic triggers and actions, custom behaviors and animations (`spark-ui-xaml-interactivity`, `spark-ui-xaml-interactions`, `spark-ui-xaml-interactions-custom` and `spark-ui-xaml-behaviors-animations`, [plan and progress](docs/porting/behaviors.md)) |
| Vello backend | The default renderer, in CPU mode; the hybrid and GPU modes are the features `vello-hybrid` and `vello-gpu`; open work in [vello-backend.md](docs/porting/vello-backend.md), section 13 |

### Platforms

| Platform | What works | Verified |
|---|---|---|
| macOS | Windows, input, input methods, clipboard, drag and drop, menus, tray icon, storage pickers, native control host, accessibility; Metal (default), OpenGL (with Skia built with `--cfg spark_skia_apple_ganesh`) and software rendering | CI; the storage pickers and a screen reader not exercised |
| Windows | Windows, input, input methods and the input pane, clipboard and drag and drop over OLE, file dialogs, tray icon, native control host, extended client area, UI Automation; rendering in software, through ANGLE, WGL, DirectComposition, Windows.UI.Composition (with blur, acrylic and Mica) and a DXGI swap chain; Vulkan behind the feature `vulkan` | CI (x64); screen readers and the look of acrylic and Mica not verified |
| Linux, X11 | Windows, input, input methods (XIM, IBus, Fcitx), clipboard, drag and drop, desktop portals, GTK file dialogs, menus and tray icon over D-Bus, session management, native control host, accessibility over AT-SPI; rendering in software, through GLX, EGL and Vulkan | CI under Xvfb; no screen reader |
| Linux, Wayland | Opt-in, as upstream (platform detection chooses X11): toplevels with server-side or drawn decorations, popups, pointer, keyboard, touch and text input, clipboard and drag and drop, fractional scaling; rendering through shared memory, EGL or a dmabuf swap chain | CI builds it and runs its own tests; not verified against a compositor |
| Headless | Windows without a screen for tests (`spark-ui-headless`) | Tests |

## Requirements

- Rust 1.89 or later.
- Python 3 for the maintenance scripts (not needed to build).
- The first build builds HarfBuzz from source with a C++ compiler; it can take a while. The feature `skia` also downloads a prebuilt Skia for the target, or builds it from source where no prebuilt binary matches (Vulkan on Windows); build it through `scripts/ci/skia_pin.py fetch`, which verifies the archive first.

Per platform:

| Platform | Needs | Details |
|---|---|---|
| macOS | macOS 11 or later and the Xcode command line tools (the platform compiles an Objective-C++ library) | [apple-opengl.md](docs/porting/apple-opengl.md) for the OpenGL configuration |
| Windows | x64 or ARM64, the MSVC build tools; `libclang` for ANGLE (the feature `angle`, which the feature `skia` turns on); the feature `vulkan` builds Skia from source | [win32-platform.md](docs/porting/win32-platform.md) |
| Linux | The development packages of fontconfig and FreeType; the system libraries (Xlib, GTK, GLib, EGL, Vulkan, `libwayland-client`, `libxkbcommon`, `libdrm`, `libgbm`) are opened at run time, none is linked | [x11-platform.md](docs/porting/x11-platform.md), [wayland-platform.md](docs/porting/wayland-platform.md) |

## Installation

spark-ui is a set of crates that are released together at one version. A desktop application names the base library, the controls, the desktop entry point and a theme:

```toml
[dependencies]
spark-ui-base = { git = "https://github.com/spark-ui-rs/spark-ui" }
spark-ui-controls = { git = "https://github.com/spark-ui-rs/spark-ui" }
spark-ui-desktop = { git = "https://github.com/spark-ui-rs/spark-ui" }
spark-ui-themes-fluent = { git = "https://github.com/spark-ui-rs/spark-ui" }
```

The WinUI 3 theme is the crate `spark-ui-themes-winui` (`WinUITheme`), used in place of `spark-ui-themes-fluent` or beside it; the facade crate has it as the feature `winui-theme`.

An application can also name one dependency instead: the facade crate `spark-ui` (`spark_ui` in code). It re-exports the common crates under short names (`spark_ui::base`, `spark_ui::controls`, ...) with a prelude of the types of a minimal application; its default features are the desktop platforms and the Fluent theme, and further features add the Simple theme, XAML loading at run time, the colour picker, the TreeDataGrid, the dialogs, the WinUI 3 theme, the Skia and Vello backends, the headless platform and the graphics contracts. In the repository it is used already: `cargo run -p spark-ui --example hello`.

The libraries for MVVM applications (Rx, ReactiveUI and their integration with the controls) are crates of the workspace as well: `spark-ui-reactiveui-controls` beside the crates above.

The declarative API (`spark-ui-view` with `spark-ui-view-macros`, [docs/declarative-ui.md](docs/declarative-ui.md)) and the developer tools (`spark-ui-diagnostics`) are crates of the workspace too: `spark-ui-view` and `spark-ui-diagnostics` beside the crates above (the facade has the developer tools as its feature `diagnostics`).

The crates of a release depend on one another at exactly its version, so name the same revision (a tag or a commit) for every spark-ui crate, as above. The crates are not published to a registry. The release process is described in [docs/release.md](docs/release.md) and the changes of each release in [CHANGELOG.md](CHANGELOG.md).

The Wayland platform is not part of platform detection; it is named by its own crate beside the others: `spark-ui-wayland`.

Markup is loaded at run time with `spark-ui-markup-xaml-loader` (the feature `xaml` of the facade), or compiled by the build script of the application with `spark-ui-build` (a build dependency) against `spark-ui-markup-xaml`. The code the markup compiler writes names the crates it calls by their own names, so an application that compiles its markup depends on those crates directly, beside or instead of the facade.

### Crates

<!-- crates-table:begin (generated by scripts/release/readme-crates-table.sh; do not edit) -->



<!-- crates-table:end -->

No crate is published to a registry yet; the crates are the directories under `src`.

The native on-screen keyboard is included as the self-contained [SparkBoard component](components/SparkBoard/README.md).

## Getting started

Clone the repository and build the workspace:

```sh
git clone https://github.com/spark-ui-rs/spark-ui.git
cd spark-ui
cargo build $(cat scripts/ci/workspace-args.txt)
```

Run the examples:

```sh
# A minimal application through the facade crate and its prelude, with the Fluent theme
cargo run -p spark-ui --example hello

# The same with the crates named one by one
cargo run -p spark-ui-desktop --example hello_window

# Themed controls, Simple theme (add -- --fluent for the Fluent theme)
cargo run -p spark-ui-themes-simple --example themed_window

# The visual designer
cargo run -p spark-studio
```

Run the tests:

```sh
cargo test $(cat scripts/ci/workspace-args.txt)
```

### A minimal application

An application is a class derived from `Application` that creates its main window when the framework has finished initialising. With the facade crate everything it names comes from `spark_ui::prelude`:

```rust
use spark_ui::prelude::*;
use std::rc::Rc;

#[repr(C)]
pub struct App {
    base: Application,
}

spark_class!(App: Application);
spark_impl_classes!(App: SparkObjectImpl);

impl NewApplication for App {
    fn new_application() -> Ref<Self> {
        instantiate(Self { base: Application::construct() })
    }
}

impl ApplicationImpl for App {
    fn initialize(this: &Self) {
        Self::parent_initialize(this);
        this.styles().add(FluentTheme::new().as_style());
    }

    fn on_framework_initialization_completed(this: &Self) {
        let lifetime = this.application_lifetime();
        if let Some(desktop) =
            lifetime.as_ref().and_then(|lifetime| lifetime.as_classic_desktop_style_application_lifetime())
        {
            desktop.set_main_window(Some(create_main_window()));
        }
        Self::parent_on_framework_initialization_completed(this);
    }
}

fn create_main_window() -> Ref<Window> {
    let text = TextBlock::new();
    text.set_text(Some("Hello from SparkUI"));
    text.set_font_size(24.0);

    let button = Button::new();
    button.set_content(Some(Rc::new("Click me".to_string())));
    button.click(|_, _| println!("Button clicked"));

    let panel = StackPanel::new();
    panel.set_spacing(12.0);
    panel.children().add(text);
    panel.children().add(button);

    let window = Window::new();
    window.set_title(Some("Hello".to_string()));
    window.set_content(Some(Control::boxed(panel)));
    window
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let exit_code = AppBuilder::configure::<App>()
        .use_platform_detect()
        .start_with_classic_desktop_lifetime(&args);
    std::process::ExitCode::from(exit_code as u8)
}
```

The complete programs are [`hello.rs`](src/SparkUI/examples/hello.rs) (the facade) and [`hello_window.rs`](src/SparkUI.Desktop/examples/hello_window.rs) (the crates one by one). The API is still changing; those examples are kept building and are the authoritative reference.

### Declarative Rust UI

`spark-ui-view` writes user interfaces in Rust, on the same controls, themes, styles and bindings as markup. A component can run once and let its properties follow signals (the model of SolidJS and Leptos), or run again when its state changes and let a reconciler patch the controls (the model of React):

```rust
use spark_ui_base::layout::Orientation;
use spark_ui_view::prelude::*;

#[component(rerender)]
fn Counter() -> Element {
    let count = use_signal(|| 0);
    rsx! {
        StackPanel { orientation: Orientation::Horizontal, spacing: 8.0,
            TextBlock { text: format!("Clicked {} times", count.get()) }
            Button { class: "accent", on_click: move |_| count.update(|c| *c += 1), "Click" }
        }
    }
}

fn main() {
    spark_ui_view::launch(|| rsx! { Window { title: "Counter", Counter {} } });
}
```

| The gallery of the API (light and dark, a TreeDataGrid and a colour view from their builders) | CRUD of 7GUIs as a component with hooks |
|---|---|
| ![The gallery of the API](docs/images/declarative-ui/view-gallery.png) | ![CRUD with hooks](docs/images/seven-guis/hooks-crud.png) |

| Area | What it gives | API |
|---|---|---|
| Builders | A builder per control and setter per property and routed event, generated from the sources of the controls; the TreeDataGrid, the colour picker, the dialogs and the ReactiveUI controls behind features | `button()`, `stack_panel().child(..)`, `.set(property, value)`, `.bind(property, binding)` |
| Markup in Rust | Elements, attributes, attached properties, text, conditions and loops | `rsx! { Grid { Grid.row: 1, Button { on_click: f, "Go" } } }` |
| Fine-grained state | Signals, memos, effects and owners; a property follows a signal or a closure; two-way values | `signal`, `memo`, `effect`, `text: count`, `text: name.two_way()` |
| Children that follow state | Keyed lists, conditions, computed children | `for_each`, `show`, `show_else`, `dynamic` |
| Components | Run once, or run again; a component that runs again with comparable parameters is memoized by default (its parent's run skips it when they are equal) | `#[component]`, `#[component(rerender)]`, `#[component(rerender, always)]`, `rerender(..)` |
| Hooks and context | State and effects of a component that runs again; values provided to the components below | `use_signal`, `use_memo`, `use_effect`, `use_effect_with`, `use_hook`, `provide_context`, `use_context` |
| Reconciler | Siblings matched by key and by place, equal values left alone, handlers swapped in place, values following the same signal kept, keyed lists reordered with the fewest moves | automatic |
| XAML together | A component in XAML, XAML (run time or compiled) in a component, the data context of a view model | `ComponentHost`, `register_component`, `use_xaml`, `use_data_context` |
| Virtualized lists | Data templates whose items are components, recycled as the list scrolls | `template(\|item: T\| ..)` |
| Styles and themes | Styles with XAML selectors, the theme variant and resources followed live | `style("Button.accent").set(..)`, `styles: [..]`, `use_theme_variant`, `use_resource_as`, `ThemeVariantScope` |
| Motion | Transitions and key-frame animations of the port | `transition(property, ms(200))`, `transitions([..])`, `animation(..)`, `use_animation` |
| Popups | A popup's child and a context menu as elements | `Popup { .. }`, `context_menu: rsx! { ContextMenu { .. } }` |
| Tools | Hot reload of the literals of `rsx!`, diagnostics (keys, runaway components), an inspector of components on Shift+F12 | feature `hot-reload`, `set_diagnostics_handler`, `open_inspector` |
| Asynchronous data | A future run by a component on the dispatcher of the thread, started again when its dependencies change; its state shown pending, ready or failed; a timer for debouncing | `use_future(deps, \|deps\| future)`, `suspense(..)`, `AsyncState`, `sleep` |
| Error boundaries | A panic of a component below shows a fallback instead of ending the application; the child can be mounted again | `error_boundary(\|\| child, \|info\| fallback)`, `info.reset()` |
| Navigation | A router of views modelled on the routing of ReactiveUI: a stack of paths, routes with parameters | `router("/", vec![route("/people/:id", \|m\| ..)])`, `use_router().navigate(..)`, `navigate_back`, `navigate_and_reset` |

For React developers, in short:

| React | spark-ui |
|---|---|
| JSX | `rsx!`, or the builders |
| function component | `#[component(rerender)]`, or `#[component]` that runs once |
| `useState`, `useReducer` | `use_signal` (a `Copy` signal: `get`, `set`, `update`) |
| `useEffect`, `useLayoutEffect` | `use_effect_with(deps, ..)` with `on_cleanup`; `use_effect` follows the signals it reads |
| `useMemo`, `useCallback` | `use_memo` (follows signals, no dependency list); handlers need no memoizing |
| `useContext` | `provide_context`, `use_context::<T>()` |
| `React.memo`, `key` | the default for comparable parameters (`always` opts out), `key: ..` |
| portals | `Popup` with a child element |
| react-window | a virtualized `ListBox` with `item_template: template(..)` |
| Fast Refresh, React DevTools | feature `hot-reload` (literals), the inspector (Shift+F12) |
| error boundaries, `Suspense` with data, React Router | `error_boundary`, `use_future` with `suspense`, `router` with `route` |
| no counterpart | a property that follows a signal updates without running anything; typed setters checked at compile time; two-way values; XAML and components inside each other |

The design is in [docs/declarative-ui.md](docs/declarative-ui.md), and the comparison with React in [docs/declarative-ui-react.md](docs/declarative-ui-react.md).

### Markup

Views can also be written in XAML, which the build compiles to Rust. spark-ui uses its own XML namespace:

```xml
<Window xmlns="https://github.com/spark-ui-rs"
        xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
        Title="Hello">
  <StackPanel Margin="16" Spacing="8">
    <TextBlock Text="{Binding Greeting}" />
    <Button Content="Click" Command="{Binding ClickCommand}" />
  </StackPanel>
</Window>
```

### MVVM with ReactiveUI

spark-ui has ports of System.Reactive, Splat and ReactiveUI (`spark-ui-reactive`, `spark-ui-splat` and `spark-ui-reactiveui`, with the change sets of ReactiveUI), and an integration of ReactiveUI with the controls (`spark-ui-reactiveui-controls`) that is set up with `use_reactive_ui` on the application builder. Only the integration depends on the user interface, so view models can be tested without a window.

### Developer tools

AI agents can inspect and drive a running application through the optional [MCP server](docs/mcp.md): visual, logical and automation trees, properties, styles, resources, input, screenshots and condition waits.

Press F12 in a window of an application that attaches the developer tools to inspect it: its logical and visual trees, and a combined tree (the default view) that shows the parts of each template greyed out below the element, the properties of the selected control with where each value comes from and an editor for it, the styles and setters that apply, its layout, and the routed events as they travel. The tools are `spark-ui-diagnostics`, the developer tools, in the WinUI 3 theme with TreeDataGrids for the trees and the property grid: a header in the title bar with a command bar for the common commands, a button that collapses the tree pane, and the views in a tab view.

Attach them once the application is set up or use the feature `diagnostics` of the facade:

```rust
use spark_ui_diagnostics::DevToolsExtensions;

let builder = builder.after_setup(|builder| {
    #[cfg(debug_assertions)]
    if let Some(application) = builder.instance() {
        application.attach_dev_tools();
    }
});
```

Remote inspection and automation are available through the opt-in [Chrome DevTools Protocol endpoint](docs/devtools-cdp.md).

Connect Chrome DevTools through `chrome://inspect`, or use a Playwright CDP session. The facade
feature is `devtools`; `spark-ui-inspect` provides the shared inspection core. See the guide for
supported commands and limitations.

## Repository layout

| Path | Contents |
|---|---|
| `components/SparkBoard` | Detachable native on-screen keyboard, standalone sample and tests |
| `src` | The crates of the framework, one directory per crate (`src/SparkUI.Base`, `src/SparkUI.Controls`, `src/Markup/...`, `src/Skia/...`, `src/Windows/...`, ...) |
| `native/SparkUI.Native` | The Objective-C++ library of the macOS platform |
| `external/XamlX` | The XAML compiler front end (`xamlx`) |
| `samples` | The sample applications: the desktop and tool samples (Spark Studio, the dock, hot reload) and the support crates they share |
| `tests` | Test crates: the XAML suites, the render tests, the leak tests, the benchmarks, the Windows integration tests |
| `docs` | The guides (declarative UI, themes, bindings, MVVM, size, performance); under `docs/porting` the design and verification documents of each platform and subsystem |
| `scripts` | Code generators, the status tooling, the release scripts and the build and run scripts of each platform |

## Documentation

Using the framework:

- [Declarative Rust UI](docs/declarative-ui.md): `spark-ui-view`, its builders, `rsx!`, signals, components, hooks, the reconciler, XAML interoperation, tools and the phases of the work; [compared with React](docs/declarative-ui-react.md).
- [XAML design](docs/porting/xaml.md): the markup pipeline, the run-time loader and the compiler of markup to Rust.
- [x:Bind](docs/porting/x-bind.md): compiled `{x:Bind}`, one core for spark-ui XAML in the run-time loader and the Rust emitter, its lifecycle, hot reload and the migration from `{Binding}` and the former WinUI adapter.
- [Compiled XAML themes](docs/xaml-themes.md): how themes are compiled and trimmed, and the rules for writing or porting theme markup without reflection, extra size or start-up cost (compiled bindings, units, tables).
- [Developer tools](docs/porting/tracking/diagnostics/TRACKING.md): the developer tools attached with F12, member by member.
- [Binary size](docs/binary-size.md): what an executable is made of, the `dist` profile to ship with, and the settings that make it smaller.
- [Build performance](docs/build-performance.md): measured Cargo-compatible build options, compiler caching, browser work reuse, and reproducible CI comparisons.
- [Compiler cache (sccache)](docs/compiler-cache.md): installing and enabling sccache, cache location and size, what it caches, and its interplay with incremental compilation.
- Platforms: [Windows](docs/porting/win32-platform.md), [Linux on X11](docs/porting/x11-platform.md) with [AT-SPI](docs/porting/atspi.md), [Wayland](docs/porting/wayland-platform.md), [OpenGL on macOS](docs/porting/apple-opengl.md), [Vulkan](docs/porting/vulkan.md).
- Rendering: [render thread](docs/porting/render-thread.md), [Vello backend](docs/porting/vello-backend.md), [render tests](docs/porting/render-tests.md).
- [Versions and packaging](docs/release.md): the version scheme, the manifest metadata, the notices and the native build requirements; [changelog](CHANGELOG.md).

Design, state and compatibility:

- [Critical path](docs/porting/CRITICAL-PATH.md): the state of each subsystem and what is open.
- [Porting guide](docs/porting/PORTING-GUIDE.md): the class model, naming and mapping rules, and the conventions every ported file follows.
- [Tracking](docs/porting/TRACKING.md) and [what is left](docs/porting/REMAINING.md): generated per-file, per-type and per-member status.
- [Deviations](docs/porting/DEVIATIONS.md): every place where spark-ui differs from the projects it follows, and why.
- [Idiomatic Rust under the .NET-named API](docs/idiomatic-rust.md): the names that stay .NET-like, the std and chosen-crate types that replace the ports of `System.*` types, the deprecation policy for 0.5 and the inventory of the work (#423).
- [Windows Calculator framework gaps](docs/porting/winui-calculator-gaps.md): the inventory, design and plan of VisualStateManager with state triggers and storyboards, ListView and GridView, SwipeControl, Pivot and system high contrast, the framework features the Calculator port found missing.
- [WinUI Charts port](docs/porting/winui-charts.md): the published-contract boundary, native implementation, complete source/test mapping, and adaptations.

## Contributing

Please open an issue to discuss a change before sending a pull request. Contributions follow the conventions of the code base (the class model, naming and mapping rules of the [guide](docs/porting/PORTING-GUIDE.md)), come with tests, record a change of behaviour that the framework shares with a reference implementation in [DEVIATIONS.md](docs/porting/DEVIATIONS.md), and keep `cargo test $(cat scripts/ci/workspace-args.txt)` green. A large change can be sent as a [stack of pull requests](docs/stacked-pull-requests.md).

## License

spark-ui is licensed under the [MIT License](LICENSE).

## Credits

spark-ui builds on the work of other open source projects, and some files are carried under their original licenses. Their attributions and license texts are in [NOTICE.md](NOTICE.md) and the component-level notices it refers to.

### Experimental hot reload

The development reload engine and sample are described in
[Hot reload development engine](docs/development/hot-reload.md), including the
supported edits and release gates. Runtime XAML reload preserves supported live
components through transactional adapters.
