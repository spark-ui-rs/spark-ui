#ifndef SPARK_NATIVE_OSX_RESIZESCOPE_H
#define SPARK_NATIVE_OSX_RESIZESCOPE_H

#include "spark-native.h"

@class SpkView;

class ResizeScope
{
public:
    ResizeScope(SpkView* _Nonnull view, SpkPlatformResizeReason reason);

    ~ResizeScope();
private:
    SpkView* _Nonnull _view;
    SpkPlatformResizeReason _restore;
};

#endif //SPARK_NATIVE_OSX_RESIZESCOPE_H
