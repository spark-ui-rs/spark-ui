//
//  menu.h
//  SparkUI.Native.OSX
//

#ifndef menu_h
#define menu_h

#include "common.h"

class SpkAppMenuItem;
class SpkAppMenu;

@interface SpkMenu : NSMenu
- (id) initWithDelegate: (NSObject<NSMenuDelegate>*) del;
- (void) setHasGlobalMenuItem: (bool) value;
- (bool) hasGlobalMenuItem;
@end

@interface SpkMenuItem : NSMenuItem
- (id) initWithSpkAppMenuItem: (SpkAppMenuItem*)menuItem;
- (void)didSelectItem:(id)sender;
@end

class SpkAppMenuItem : public ComSingleObject<ISpkMenuItem, &IID_ISpkMenuItem>
{
private:
    NSMenuItem* _native; // here we hold a pointer to an SpkMenuItem
    ComPtr<ISpkActionCallback> _callback;
    ComPtr<ISpkPredicateCallback> _predicate;
    bool _isCheckable;
    
public:
    FORWARD_IUNKNOWN()
    
    SpkAppMenuItem(bool isSeparator);
    
    NSMenuItem* GetNative();
    
    virtual HRESULT SetSubMenu (ISpkMenu* menu) override;
    
    virtual HRESULT SetTitle (char* utf8String) override;

    virtual HRESULT SetToolTip (char* utf8String) override;

    virtual HRESULT SetGesture (SpkKey key, SpkInputModifiers modifiers) override;
    
    virtual HRESULT SetAction (ISpkPredicateCallback* predicate, ISpkActionCallback* callback) override;
    
    virtual HRESULT SetIsChecked (bool isChecked) override;

    virtual HRESULT SetIsVisible (bool isVisible) override;
        
    virtual HRESULT SetToggleType (SpkMenuItemToggleType toggleType) override;
    
    virtual HRESULT SetIcon (void* data, size_t length) override;
    
    bool EvaluateItemEnabled();
    
    void RaiseOnClicked();
};

class SpkAppMenu;

@interface SpkMenuDelegate : NSObject<NSMenuDelegate>
- (id) initWithParent: (SpkAppMenu*) parent;
- (void) parentDestroyed;
@end


class SpkAppMenu : public ComSingleObject<ISpkMenu, &IID_ISpkMenu>
{
private:
    SpkMenu* _native;
    ComPtr<ISpkMenuEvents> _baseEvents;
    SpkMenuDelegate* _delegate;
    
public:
    FORWARD_IUNKNOWN()
    
    SpkAppMenu(ISpkMenuEvents* events);

    SpkMenu* GetNative();
    
    void RaiseNeedsUpdate ();
    void RaiseOpening();
    void RaiseClosed();
    
    virtual HRESULT InsertItem (int index, ISpkMenuItem* item) override;
    
    virtual HRESULT RemoveItem (ISpkMenuItem* item) override;
    
    virtual HRESULT SetTitle (char* utf8String) override;
    
    virtual HRESULT Clear () override;
    virtual ~SpkAppMenu() override;
};



#endif

