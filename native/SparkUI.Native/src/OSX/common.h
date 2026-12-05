#ifndef common_h
#define common_h
#include "comimpl.h"
#include "spark-native.h"
#include <stdio.h>
#import <Foundation/Foundation.h>
#import <AppKit/AppKit.h>
#include <pthread.h>
#include "noarc.h"

extern ISpkPlatformThreadingInterface* CreatePlatformThreading();
extern void FreeSpkGCHandle(void* handle);
extern void PostDispatcherCallback(ISpkActionCallback* cb);
extern ISpkTopLevel* CreateSpkTopLevel(ISpkTopLevelEvents* events);
extern ISpkWindow* CreateSpkWindow(ISpkWindowEvents*events);
extern ISpkPopup* CreateSpkPopup(ISpkWindowEvents*events);
extern ISpkStorageProvider* CreateStorageProvider();
extern ISpkScreens* CreateScreens(ISpkScreenEvents* cb);
extern ISpkClipboard* CreateClipboard(NSPasteboard* pb);
extern NSObject<NSDraggingSource>* CreateDraggingSource(NSDragOperation op, ISpkDndResultCallback* cb, void* handle);
extern void* GetSpkDataObjectHandleFromDraggingInfo(NSObject<NSDraggingInfo>* info);
extern NSString* GetSpkCustomDataType();
extern SpkDragDropEffects ConvertDragDropEffects(NSDragOperation nsop);
extern ISpkCursorFactory* CreateCursorFactory();
extern ISpkGlDisplay* GetGlDisplay();
extern ISpkMetalDisplay* GetMetalDisplay();
extern ISpkMenu* CreateAppMenu(ISpkMenuEvents* events);
extern ISpkTrayIcon* CreateTrayIcon();
extern ISpkMenuItem* CreateAppMenuItem();
extern ISpkMenuItem* CreateAppMenuItemSeparator();
extern ISpkApplicationCommands* CreateApplicationCommands();
extern ISpkPlatformBehaviorInhibition* CreatePlatformBehaviorInhibition();
extern ISpkNativeControlHost* CreateNativeControlHost(NSView* parent);
extern ISpkPlatformSettings* CreatePlatformSettings();
extern ISpkPlatformRenderTimer* CreatePlatformRenderTimer();
extern ISpkNativeObjectsMemoryManagement* CreateMemoryManagementHelper();
extern void SetAppMenu(ISpkMenu *menu);
extern void SetServicesMenu (ISpkMenu* menu);
class SpkAppMenu;
extern SpkAppMenu* GetAppMenu ();
extern NSMenuItem* GetAppMenuItem ();
extern void SetDockMenu(NSMenu* menu);

extern void InitializeSpkApp(ISpkApplicationEvents* events, bool disableAppDelegate);
extern void ReleaseSpkAppEvents();
extern NSApplicationActivationPolicy SpkDesiredActivationPolicy;
extern NSPoint ToNSPoint (SpkPoint p);
extern NSRect ToNSRect (SpkRect r);
extern SpkPoint ToSpkPoint (NSPoint p);
extern SpkPoint ConvertPointY (SpkPoint p);
extern NSSize ToNSSize (SpkSize s);
extern SpkSize FromNSSize (NSSize s);
extern ISpkMTLSharedEvent* ImportMTLSharedEvent(void* object);
#ifdef DEBUG
#define NSDebugLog(...) NSLog(__VA_ARGS__)
#else
#define NSDebugLog(...) (void)0
#endif

template<typename T> inline T* objc_cast(id from) {
    if(from == nil)
        return nil;
    if ([from isKindOfClass:[T class]]) {
        return static_cast<T*>(from);
    }
    return nil;
}

template<typename T> class ObjCWrapper {
public:
    T* Value;
    ObjCWrapper(T* value)
    {
        Value = value;
    }
    operator T*() const
    {
        return Value;
    }
    T* operator->() const
    {
        return Value;
    }
    ~ObjCWrapper()
    {
        Value = nil;
    }
};

@interface ActionCallback : NSObject
- (ActionCallback*) initWithCallback: (ISpkActionCallback*) callback;
- (void) action;
@end

@implementation NSScreen (SpkNSScreen)
- (CGDirectDisplayID)av_displayId
{
    return [self.deviceDescription[@"NSScreenNumber"] unsignedIntValue];
}
@end

class SpkInsidePotentialDeadlock
{
public:
    static bool IsInside();
    SpkInsidePotentialDeadlock();
    ~SpkInsidePotentialDeadlock();
};


class SpkApplicationCommands : public ComSingleObject<ISpkApplicationCommands, &IID_ISpkApplicationCommands>
{
public:
    FORWARD_IUNKNOWN()
    
    virtual HRESULT UnhideApp() override;
    virtual HRESULT HideApp() override;
    virtual HRESULT ShowAll() override;
    virtual HRESULT HideOthers() override;
    virtual HRESULT ShowAboutPanel(const char* applicationName, const char* version) override;
};
#define NSApp [NSApplication sharedApplication]

#define START_COM_ARP_CALL START_ARP_CALL; START_COM_CALL

#endif
