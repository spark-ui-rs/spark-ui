#import <Foundation/Foundation.h>
#import <AppKit/AppKit.h>
#include "WindowProtocol.h"
#include "WindowBaseImpl.h"
#include "SpkAccessibility.h"

@interface SpkWindow : NSWindow <SpkWindowProtocol, NSWindowDelegate, SpkAccessibility>
-(SpkWindow* _Nonnull) initWithParent: (WindowBaseImpl* _Nonnull) parent contentRect: (NSRect)contentRect styleMask: (NSWindowStyleMask)styleMask;
-(SpkView* _Nullable) view;
@end

@interface SpkPanel : NSPanel <SpkWindowProtocol, NSWindowDelegate, SpkAccessibility>
-(SpkPanel* _Nonnull) initWithParent: (WindowBaseImpl* _Nonnull) parent contentRect: (NSRect)contentRect styleMask: (NSWindowStyleMask)styleMask;
@end
