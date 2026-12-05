#pragma once
#import <Cocoa/Cocoa.h>
#import "spark-native.h"

// Defines the interface between SpkAutomationNode and objects which implement
// NSAccessibility such as SpkAccessibilityElement or SpkWindow.
@protocol SpkAccessibility <NSAccessibility>
@required
- (void) raiseChildrenChanged;
- (void) raiseFocusChanged;
- (void) raisePropertyChanged:(SpkAutomationProperty)property;
@end
