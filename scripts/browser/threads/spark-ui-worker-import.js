// Linked into the script of a module built with threads (`scripts/build-browser.sh --threads`,
// emcc's --extern-pre-js): the top of the script, outside the factory function of the module, next
// to the imports the wasm-bindgen glue writes there.
//
// The script of the module is loaded once more in every web worker that runs a thread, and each
// worker has its own copy of sparkui.js. This import gives the code of spark-ui-worker-attach.js,
// which is linked inside the factory function, the `SparkExports` of the copy of the thread it
// runs in. It is a static import, so it is resolved before the script runs: nothing has to wait
// for it. See docs/porting/browser-render-worker.md, section 3 and "B2.1".
import { SparkExports as __spark_ui_SparkExports } from './sparkui.js';

// Tells a host page that the module it imported was built with threads, before the page creates
// it: such a page has to be cross-origin isolated first (`ensureCrossOriginIsolated` of
// spark-ui-threads.js). The script of a module built without threads has no such export, so a page
// that serves both builds reads it from the namespace of the script:
//
//   import createRuntime, * as moduleScript from "./<application>.js";
//   if (moduleScript.spark-uiThreads === true) { ... }
export const spark_uiThreads = true;
