#pragma once
#import <Foundation/Foundation.h>

#import <AppKit/AppKit.h>
#include "common.h"
#include "TopLevelImpl.h"
#include "KeyTransform.h"

@class SpkAccessibilityElement;
@protocol IRenderTarget;

@interface SpkView : NSView<NSTextInputClient, NSTextContent, NSDraggingDestination, SpkTextInputMethodDelegate, CALayerDelegate>
@property (copy, nullable) NSTextContentType contentType;
-(SpkView* _Nonnull) initWithParent: (TopLevelImpl* _Nonnull) parent;
-(NSEvent* _Nonnull) lastMouseDownEvent;
-(SpkPoint) translateLocalPoint:(SpkPoint)pt;
-(void) onClosed;
-(void) setModifiers:(NSEventModifierFlags)modifierFlags;

-(SpkPlatformResizeReason) getResizeReason;
-(void) setResizeReason:(SpkPlatformResizeReason)reason;
-(void) setRenderTarget:(NSObject<IRenderTarget>* _Nonnull)target;
-(void) raiseAccessibilityChildrenChanged;
@end
