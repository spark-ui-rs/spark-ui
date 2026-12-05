#pragma once

#import <Cocoa/Cocoa.h>
#include "SpkAccessibility.h"
NS_ASSUME_NONNULL_BEGIN

class ISpkAutomationPeer;

@interface SpkAccessibilityElement : NSAccessibilityElement <SpkAccessibility>
+ (id _Nullable) acquire:(ISpkAutomationPeer *) peer;
@end

NS_ASSUME_NONNULL_END
