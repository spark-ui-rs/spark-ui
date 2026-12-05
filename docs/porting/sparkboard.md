# SparkBoard on-screen keyboard

The reusable keyboard is isolated in [components/SparkBoard](../../components/SparkBoard/README.md).
Its independent workspace contains Core, Core.Spark markup integration, controls,
resources, the full sample, native launchers and tests. Applications use normal path dependencies; ControlCatalog demonstrates the public host and
input properties in its **Text → SparkBoard** page.

See the component's [integration boundaries](../../components/SparkBoard/docs/PORTING.md),
[dependencies](../../components/SparkBoard/docs/DEPENDENCIES.md) and
[validation record](../../components/SparkBoard/docs/VALIDATION.md).
No keyboard engine logic is added to framework controls or other ports. The
component can be moved out by removing the documented parent integration seams.
