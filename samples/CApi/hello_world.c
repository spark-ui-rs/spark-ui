/* Hello, World! in C through the C ABI of spark-ui (docs/c-abi.md): a window with a text and a
 * button whose clicks change its text, the C version of samples/HelloWorld.Builders.
 *
 *   make -C samples/CApi run
 *
 * SPARK_UI_SMOKE_EXIT_MS=<n> closes the window after n milliseconds. */

#include <stdio.h>
#include <stdlib.h>

#include "sparkui.h"

static int64_t content_id;
static int64_t clicks;

/* The classes the program uses, registered by their entries before the application starts
 * (docs/c-abi.md, section 16): a library built without the tables of types knows only those, and
 * a statically linked program keeps only those and the units of the theme they need. */
static int64_t window_type, panel_type, text_type, button_type;

/* Ends the program with the message of the last failure. */
static void check(SparkStatus status, const char *what) {
    if (status != SPARK_OK) {
        fprintf(stderr, "%s failed (%d): %s\n", what, status, spark_last_error());
        exit(1);
    }
}

static SparkHandle create(int64_t type) {
    SparkHandle object = spark_create(type);
    if (object == 0) {
        fprintf(stderr, "spark_create(%lld) failed: %s\n", (long long)type, spark_last_error());
        exit(1);
    }
    return object;
}

static int64_t property(const char *name) {
    return spark_property_id(name, -1);
}

/* The handler of Click: the token is unused, the sender is the button. */
static int64_t on_click(int64_t token, SparkHandle sender, int64_t arg) {
    (void)token;
    (void)arg;
    char text[64];
    clicks += 1;
    snprintf(text, sizeof text, clicks == 1 ? "Clicked %lld time" : "Clicked %lld times", (long long)clicks);
    check(spark_set_str(sender, content_id, text, -1), "spark_set_str");
    return 0;
}

static int64_t on_start(int64_t token) {
    (void)token;
    content_id = property("Content");

    SparkHandle window = create(window_type);
    check(spark_set_str(window, property("Title"), "Hello, World!", -1), "Title");
    check(spark_set_f64(window, property("Width"), 400), "Width");
    check(spark_set_f64(window, property("Height"), 240), "Height");

    SparkHandle panel = create(panel_type);
    check(spark_set_str(panel, property("HorizontalAlignment"), "Center", -1), "HorizontalAlignment");
    check(spark_set_str(panel, property("VerticalAlignment"), "Center", -1), "VerticalAlignment");
    check(spark_set_f64(panel, property("Spacing"), 12), "Spacing");

    SparkHandle text = create(text_type);
    check(spark_set_str(text, property("Text"), "Hello, World!", -1), "Text");
    check(spark_set_f64(text, property("FontSize"), 28), "FontSize");

    SparkHandle button = create(button_type);
    check(spark_set_str(button, property("HorizontalAlignment"), "Center", -1), "HorizontalAlignment");
    check(spark_set_str(button, content_id, "Click me", -1), "Content");
    if (spark_subscribe(button, spark_event_id("Click", -1), on_click, 0) < 0) {
        check(spark_last_error_code(), "spark_subscribe");
    }

    check(spark_add_child(panel, text), "spark_add_child");
    check(spark_add_child(panel, button), "spark_add_child");
    check(spark_add_child(window, panel), "spark_add_child");
    check(spark_show(window), "spark_show");

    /* The window holds its tree, and the platform holds the open window. */
    spark_release(text);
    spark_release(button);
    spark_release(panel);
    spark_release(window);
    return 0;
}

int main(void) {
    if (spark_abi_version() != SPARK_ABI_VERSION) {
        fprintf(stderr, "the library implements ABI %d, this program needs %d\n", spark_abi_version(), SPARK_ABI_VERSION);
        return 1;
    }
    window_type = spark_type_window();
    panel_type = spark_type_stack_panel();
    text_type = spark_type_text_block();
    button_type = spark_type_button();
    SparkStatus status = spark_app_run(NULL, on_start, 0);
    if (status != SPARK_OK) {
        fprintf(stderr, "spark_app_run failed (%d): %s\n", status, spark_last_error());
        return 1;
    }
    printf("hello_world: the window closed after %lld clicks\n", (long long)clicks);
    return 0;
}
