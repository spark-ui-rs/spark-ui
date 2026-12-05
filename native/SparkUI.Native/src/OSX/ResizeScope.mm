#import <AppKit/AppKit.h>
#include "ResizeScope.h"
#include "SpkView.h"

ResizeScope::ResizeScope(SpkView *view, SpkPlatformResizeReason reason) {
    _view = view;
    _restore = [view getResizeReason];
    [view setResizeReason:reason];
}

ResizeScope::~ResizeScope() {
    [_view setResizeReason:_restore];
}
