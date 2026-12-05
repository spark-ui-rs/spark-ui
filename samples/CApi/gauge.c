/* A window with gauges, a control written in C (gauge.h, docs/c-abi.md, section 15): a click on
 * a gauge sets its level.
 *
 *   make -C samples/CApi run-gauge
 *
 * SPARK_UI_SMOKE_EXIT_MS=<n> closes the window after n milliseconds; SPARK_UI_SAMPLE_SCRIPT=1 lays
 * the window out, checks the gauges and prints what it found. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "gauge.h"

static void check(SparkStatus status, const char *what) {
    if (status < 0) {
        fprintf(stderr, "%s failed (%d): %s\n", what, status, spark_last_error());
        exit(1);
    }
}

static SparkHandle create(int64_t type_id) {
    SparkHandle object = spark_create(type_id);
    if (object == 0) {
        fprintf(stderr, "spark_create failed: %s\n", spark_last_error());
        exit(1);
    }
    return object;
}

/* The classes of the program, registered by their entries before the application starts
 * (docs/c-abi.md, section 16). */
static int64_t window_type, panel_type;

static int64_t on_start(int64_t token) {
    (void)token;
    check((SparkStatus)gauge_register(), "gauge_register");
    SparkHandle window = create(window_type);
    check(spark_set_str(window, spark_property_id("Title", -1), "Gauges", -1), "Title");
    check(spark_set_f64(window, spark_property_id("Width", -1), 320), "Width");
    check(spark_set_f64(window, spark_property_id("Height", -1), 200), "Height");
    SparkHandle panel = create(panel_type);
    check(spark_set_f64(panel, spark_property_id("Spacing", -1), 12), "Spacing");
    check(spark_set_str(panel, spark_property_id("Margin", -1), "24", -1), "Margin");
    SparkHandle gauges[3];
    for (int n = 0; n < 3; n++) {
        gauges[n] = create(gauge_class);
        check(spark_set_f64(gauges[n], gauge_level, 0.25 * (n + 1)), "Level");
        check(spark_add_child(panel, gauges[n]), "spark_add_child");
    }
    check(spark_add_child(window, panel), "spark_add_child");
    check(spark_show(window), "spark_show");
    if (getenv("SPARK_UI_SAMPLE_SCRIPT") != NULL) {
        check(spark_layout_measure(window, 320, 200), "measure");
        double width = spark_layout_desired_width(gauges[0]);
        double level = spark_get_f64_or(gauges[1], gauge_level, -1);
        int ok = width == 160 && level == 0.5;
        printf("script: a gauge measures %.0f wide, the second shows %.2f: %s\n", width, level, ok ? "ok" : "FAILED");
        if (!ok) exit(1);
    }
    for (int n = 0; n < 3; n++) spark_release(gauges[n]);
    spark_release(panel);
    spark_release(window);
    return 0;
}

int main(void) {
    window_type = spark_type_window();
    panel_type = spark_type_stack_panel();
    SparkStatus status = spark_app_run(NULL, on_start, 0);
    if (status != SPARK_OK) {
        fprintf(stderr, "spark_app_run failed (%d): %s\n", status, spark_last_error());
        return 1;
    }
    return 0;
}
