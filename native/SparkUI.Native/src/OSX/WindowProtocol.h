#pragma once

#import <AppKit/AppKit.h>

@class SpkMenu;
struct ISpkAutomationPeer;

@protocol SpkWindowProtocol
-(void) pollModalSession: (NSModalSession _Nonnull) session;
-(bool) shouldTryToHandleEvents;
-(void) setEnabled: (bool) enable;
-(void) showAppMenuOnly;
-(void) showWindowMenuWithAppMenu;
-(void) applyMenu:(SpkMenu* _Nullable)menu;
-(ISpkAutomationPeer* _Nullable) automationPeer;

-(double) getExtendedTitleBarHeight;
-(void) setIsExtended:(bool)value;
-(void) setStandardButtonsTitleBarHeight:(double)height;
-(void) layoutStandardButtons;
-(void) disconnectParent;
-(bool) isDialog;

-(void) setCanBecomeKeyWindow:(bool)value;
@end
