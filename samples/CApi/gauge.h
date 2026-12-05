/* A control written in C through the C ABI of spark-ui (docs/c-abi.md, section 15): Gauge, a bar
 * that shows a level from 0 to 1 and takes the level a click gives it. One registered class on the
 * base Control, one registered property (Level, a number that affects the render), and the
 * callbacks of the class: create (the data of an instance), measure, arrange, render and pointer.
 * Used by gauge.c (a window with gauges) and by abi_test.c (its tests). */

#ifndef SPARK_UI_SAMPLE_GAUGE_H
#define SPARK_UI_SAMPLE_GAUGE_H

#include <stdlib.h>

#include "sparkui.h"

/* The data of one gauge: its brushes and the size it was arranged at. */
typedef struct {
    int64_t track;
    int64_t fill;
    double width;
    double height;
} Gauge;

static int64_t gauge_class;
static int64_t gauge_level;

static inline void gauge_release(void *data) {
    free(data);
}

static inline SparkStatus gauge_create(void *class_data, SparkHandle self) {
    (void)class_data;
    Gauge *gauge = calloc(1, sizeof *gauge);
    if (gauge == NULL) return SPARK_ERROR;
    gauge->track = spark_draw_brush(0xFFE0E0E0);
    gauge->fill = spark_draw_brush(0xFF2E7D32);
    return spark_object_set_data(self, gauge, gauge_release);
}

/* A gauge wants 160 by 16, or less where less is available. */
static inline SparkStatus gauge_measure(void *data, SparkHandle self, double available_width,
                                        double available_height, double *width, double *height) {
    (void)data;
    (void)self;
    *width = available_width < 160 ? available_width : 160;
    *height = available_height < 16 ? available_height : 16;
    return 0;
}

/* It takes the size it is given, and keeps it for the render and the pointer. */
static inline SparkStatus gauge_arrange(void *data, SparkHandle self, double final_width,
                                        double final_height, double *width, double *height) {
    (void)self;
    Gauge *gauge = data;
    gauge->width = final_width;
    gauge->height = final_height;
    *width = final_width;
    *height = final_height;
    return 0;
}

/* The track, and the filled part of the level over it. */
static inline SparkStatus gauge_render(void *data, SparkHandle self, int64_t context) {
    Gauge *gauge = data;
    double level = spark_get_f64_or(self, gauge_level, 0);
    double radius = gauge->height / 2;
    SparkStatus status = spark_draw_rect(context, 0, 0, gauge->width, gauge->height, radius, radius, gauge->track, 0);
    if (status != SPARK_OK) return status;
    return spark_draw_rect(context, 0, 0, gauge->width * level, gauge->height, radius, radius, gauge->fill, 0);
}

/* A press sets the level where it is; a status of 1 marks the event as handled. */
static inline SparkStatus gauge_pointer(void *data, SparkHandle self, int32_t kind, double x, double y,
                                        int64_t modifiers) {
    (void)y;
    (void)modifiers;
    Gauge *gauge = data;
    if (kind != SPARK_POINTER_PRESSED || gauge->width <= 0) return 0;
    double level = x / gauge->width;
    level = level < 0 ? 0 : level > 1 ? 1 : level;
    SparkStatus status = spark_set_f64(self, gauge_level, level);
    return status == SPARK_OK ? 1 : status;
}

/* Registers the class and its property once; the type ID of the class, or a negative status. */
static inline int64_t gauge_register(void) {
    if (gauge_class > 0) return gauge_class;
    int64_t class_id = spark_class_register("Gauge", -1, SPARK_BASE_CONTROL);
    if (class_id < 0) return class_id;
    gauge_level = spark_property_register(class_id, "Level", -1, SPARK_SIGNAL_F64, 0.5, NULL,
                                          SPARK_PROPERTY_AFFECTS_RENDER);
    if (gauge_level < 0) return gauge_level;
    spark_class_on_create(class_id, gauge_create);
    spark_class_on_measure(class_id, gauge_measure);
    spark_class_on_arrange(class_id, gauge_arrange);
    spark_class_on_render(class_id, gauge_render);
    spark_class_on_pointer(class_id, gauge_pointer);
    gauge_class = class_id;
    return class_id;
}

#endif
