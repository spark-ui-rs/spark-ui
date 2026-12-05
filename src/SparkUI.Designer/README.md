# spark-ui designer

`spark-ui-designer` is the embeddable visual XAML designer of Spark Studio: a native workspace with a design surface, a source editor, property and layout tools, a component browser, preview stages and an animation timeline, over one transactional document.

## Embedding the workspace

```rust
use spark_ui_controls::Control;
use spark_ui_designer::DesignerWorkspace;

let workspace = DesignerWorkspace::new(
    r#"<StackPanel xmlns="https://github.com/spark-ui-rs">
  <Button Content="Confirm"/>
</StackPanel>"#,
)?;
// The workspace is a control: put it in a window or any content host.
window.set_content(Some(Control::boxed(&workspace.control())));
# Ok::<(), String>(())
```

`DesignerWorkspace::with_uri` keeps the original URI of the document, so that includes and relative resource references resolve as in the application.

## Sessions

`DesignerSession` is the transaction boundary on the UI thread that the source editor, the visual tools and automation share. It previews the document in a `ContentControl` that the caller gives it, and it can be used without the workspace for a custom designer. Neither the session nor the workspace starts a window, a server or a background transport.

The document engine is `spark-ui-designer-core`; the project model, the tools, the language services, the animation timeline and collaboration are the crates `spark-ui-designer-project`, `spark-ui-designer-tools`, `spark-ui-designer-language`, `spark-ui-designer-animation` and `spark-ui-designer-collaboration`. The `mcp` feature adds the automation of the designer through `spark-ui-mcp`. The default feature `collaboration-client` adds sharing a document in a room of the collaboration host (`spark_ui_designer::sharing`, the Share panel of the workspace); a browser host turns the default features off, because the HTTPS client of the host has no TLS random source on `wasm32-unknown-emscripten`, and the workspace then hides its Share button.

The `spark_ui` facade has this crate as its feature `designer`.

## Validation

```sh
cargo test -p spark-ui-designer
```
