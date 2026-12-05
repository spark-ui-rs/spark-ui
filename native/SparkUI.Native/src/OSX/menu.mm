

#include "common.h"
#include "menu.h"
#include "KeyTransform.h"
#include <CoreFoundation/CoreFoundation.h>
#include <Carbon/Carbon.h> /* For kVK_ constants, and TIS functions. */

@implementation SpkMenu
{
    bool _isReparented;
    NSObject<NSMenuDelegate>* _wtf;
}

- (id) initWithDelegate: (NSObject<NSMenuDelegate>*)del
{
    self = [super init];
    self.delegate = del;
    _wtf = del;
    _isReparented = false;
    return self;
}

- (bool)hasGlobalMenuItem
{
    return _isReparented;
}

- (void)setHasGlobalMenuItem:(bool)value
{
    _isReparented = value;
}

@end

@implementation SpkMenuItem
{
    ComObjectWeakPtr<SpkAppMenuItem> _item;
}

- (id) initWithSpkAppMenuItem: (SpkAppMenuItem*)menuItem
{
    if(self != nil)
    {
        _item = menuItem;
        self = [super initWithTitle:@""
                             action:@selector(didSelectItem:)
                      keyEquivalent:@""];
        
        [self setEnabled:YES];
        
        [self setTarget:self];
    }
    
    return self;
}

- (BOOL)validateMenuItem:(NSMenuItem *)menuItem
{
    if([self submenu] != nil)
    {
        return YES;
    }
    auto item = _item.tryGet();
    if(item == nullptr)
        return NO;
    
    return item->EvaluateItemEnabled();
}

- (void)didSelectItem:(nullable id)sender
{
    auto item = _item.tryGet();
    if(item == nullptr)
        return;
    item->RaiseOnClicked();
}
@end

SpkAppMenuItem::SpkAppMenuItem(bool isSeparator)
{
    _isCheckable = false;

    if(isSeparator)
    {
        _native = [NSMenuItem separatorItem];
    }
    else
    {
        _native = [[SpkMenuItem alloc] initWithSpkAppMenuItem: this];
    }
    
    _callback = nullptr;
}

NSMenuItem* SpkAppMenuItem::GetNative()
{
    return _native;
}

HRESULT SpkAppMenuItem::SetSubMenu (ISpkMenu* menu)
{
    START_COM_CALL;

    @autoreleasepool
    {
        if(menu != nullptr)
        {
            auto nsMenu = dynamic_cast<SpkAppMenu*>(menu)->GetNative();

            [_native setSubmenu: nsMenu];

            // Parity with -[NSMenu setSubmenu:forItem:]: without submenuAction: a click is dispatched to
            // didSelectItem: and dismisses the menu instead of opening the submenu.
            [_native setTarget: nil];
            [_native setAction: @selector(submenuAction:)];
        }
        else
        {
            [_native setSubmenu: nullptr];

            // The item is reused, so put its own action back.
            [_native setTarget: _native];
            [_native setAction: @selector(didSelectItem:)];
        }

        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetTitle (char* utf8String)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        if (utf8String != nullptr)
        {
            [_native setTitle:[NSString stringWithUTF8String:(const char*)utf8String]];
        }
        
        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetToolTip (char* utf8String)
{
    START_COM_CALL;

    @autoreleasepool
    {
        if (utf8String != nullptr)
        {
            [_native setToolTip:[NSString stringWithUTF8String:(const char*)utf8String]];
        }

        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetGesture (SpkKey key, SpkInputModifiers modifiers)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        if(key != SpkKeyNone)
        {
            NSEventModifierFlags flags = 0;
            
            if (modifiers & Control)
                flags |= NSEventModifierFlagControl;
            if (modifiers & Shift)
                flags |= NSEventModifierFlagShift;
            if (modifiers & Alt)
                flags |= NSEventModifierFlagOption;
            if (modifiers & Windows)
                flags |= NSEventModifierFlagCommand;
            
            auto menuChar = MenuCharFromVirtualKey(key);
            
            if (menuChar != 0)
            {
                auto keyString = [NSString stringWithCharacters:&menuChar length:1];
                
                [_native setKeyEquivalent: keyString];
                [_native setKeyEquivalentModifierMask:flags];
                
                return S_OK;
            }
        }
        
        // Nothing matched... clear.
        [_native setKeyEquivalent: @""];
        [_native setKeyEquivalentModifierMask: 0];
        
        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetAction (ISpkPredicateCallback* predicate, ISpkActionCallback* callback)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        _predicate = predicate;
        _callback = callback;
        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetIsChecked (bool isChecked)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        [_native setState:(isChecked && _isCheckable ? NSOnState : NSOffState)];
        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetIsVisible (bool isVisible)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        [_native setHidden:!isVisible];
        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetToggleType(SpkMenuItemToggleType toggleType)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        switch(toggleType)
        {
            case SpkMenuItemToggleType::None:
                [_native setOnStateImage: [NSImage imageNamed:@"NSMenuCheckmark"]];
                
                _isCheckable = false;
                break;
                
            case SpkMenuItemToggleType::CheckMark:
                [_native setOnStateImage: [NSImage imageNamed:@"NSMenuCheckmark"]];
                
                _isCheckable = true;
                break;
                
            case SpkMenuItemToggleType::Radio:
                [_native setOnStateImage: [NSImage imageNamed:@"NSMenuItemBullet"]];
                
                _isCheckable = true;
                break;
        }
        
        return S_OK;
    }
}

HRESULT SpkAppMenuItem::SetIcon(void *data, size_t length)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        if(data != nullptr)
        {
            NSData *imageData = [NSData dataWithBytes:data length:length];
            NSImage *image = [[NSImage alloc] initWithData:imageData];
            
            NSSize originalSize = [image size];
             
            NSSize size;
            size.height = floor([[NSFont menuFontOfSize:0] pointSize] * 1.333333);
            
            auto scaleFactor = size.height / originalSize.height;
            size.width = floor(originalSize.width * scaleFactor);
            
            [image setSize: size];
            [_native setImage:image];
        }
        else
        {
            [_native setImage:nullptr];
        }
        return S_OK;
    }
}

bool SpkAppMenuItem::EvaluateItemEnabled()
{
    if(_predicate != nullptr)
    {
        auto result = _predicate->Evaluate ();
        
        return result;
    }
    
    return false;
}

void SpkAppMenuItem::RaiseOnClicked()
{
    if(_callback != nullptr)
    {
        _callback->Run();
    }
}

SpkAppMenu::SpkAppMenu(ISpkMenuEvents* events)
{
    _baseEvents = events;
    _delegate = [[SpkMenuDelegate alloc] initWithParent: this];
    _native = [[SpkMenu alloc] initWithDelegate: _delegate];
}

SpkAppMenu::~SpkAppMenu()
{
    [_delegate parentDestroyed];
}


SpkMenu* SpkAppMenu::GetNative()
{
    return _native;
}

void SpkAppMenu::RaiseNeedsUpdate()
{
    if(_baseEvents != nullptr)
    {
        _baseEvents->NeedsUpdate();
    }
}

void SpkAppMenu::RaiseOpening()
{
    if(_baseEvents != nullptr)
    {
        _baseEvents->Opening();
    }
}

void SpkAppMenu::RaiseClosed()
{
    if(_baseEvents != nullptr)
    {
        _baseEvents->Closed();
    }
}


HRESULT SpkAppMenu::InsertItem(int index, ISpkMenuItem *item)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        if([_native hasGlobalMenuItem])
        {
            index++;
        }
        
        auto spkMenuItem = dynamic_cast<SpkAppMenuItem*>(item);
        
        if(spkMenuItem != nullptr)
        {
            [_native insertItem: spkMenuItem->GetNative() atIndex:index];
        }
        
        return S_OK;
    }
}

HRESULT SpkAppMenu::RemoveItem (ISpkMenuItem* item)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        auto spkMenuItem = dynamic_cast<SpkAppMenuItem*>(item);
        
        if(spkMenuItem != nullptr)
        {
            [_native removeItem:spkMenuItem->GetNative()];
        }
        
        return S_OK;
    }
}

HRESULT SpkAppMenu::SetTitle (char* utf8String)
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        if (utf8String != nullptr)
        {
            [_native setTitle:[NSString stringWithUTF8String:(const char*)utf8String]];
        }
        
        return S_OK;
    }
}

HRESULT SpkAppMenu::Clear()
{
    START_COM_CALL;
    
    @autoreleasepool
    {
        [_native removeAllItems];
        return S_OK;
    }
}

@implementation SpkMenuDelegate
{
    SpkAppMenu* _parent;
}
- (id) initWithParent:(SpkAppMenu *)parent
{
    self = [super init];
    _parent = parent;
    return self;
}

- (void) parentDestroyed
{
    _parent = nullptr;
}

- (BOOL)menu:(NSMenu *)menu updateItem:(NSMenuItem *)item atIndex:(NSInteger)index shouldCancel:(BOOL)shouldCancel
{
    if(shouldCancel)
        return NO;
    return YES;
}

- (NSInteger)numberOfItemsInMenu:(NSMenu *)menu
{
    return [menu numberOfItems];
}

- (void)menuNeedsUpdate:(NSMenu *)menu
{
    if(_parent)
        _parent->RaiseNeedsUpdate();
}

- (void)menuWillOpen:(NSMenu *)menu
{
    if(_parent)
        _parent->RaiseOpening();
}

- (void)menuDidClose:(NSMenu *)menu
{
    if(_parent)
        _parent->RaiseClosed();
}

@end

extern ISpkMenu* CreateAppMenu(ISpkMenuEvents* cb)
{
    @autoreleasepool
    {
        return new SpkAppMenu(cb);
    }
}

extern ISpkMenuItem* CreateAppMenuItem()
{
    @autoreleasepool
    {
        return new SpkAppMenuItem(false);
    }
}

extern ISpkMenuItem* CreateAppMenuItemSeparator()
{
    @autoreleasepool
    {
        return new SpkAppMenuItem(true);
    }
}

static ComStaticPtr<SpkAppMenu> s_appMenu;
static NSMenuItem* s_appMenuItem = nullptr;

extern void SetAppMenu(ISpkMenu *menu)
{
    s_appMenu.set(dynamic_cast<SpkAppMenu*>(menu));
    
    if(s_appMenu != nullptr)
    {
        auto currentMenu = [s_appMenuItem menu];
        
        if (currentMenu != nullptr)
        {
            [currentMenu removeItem:s_appMenuItem];
        }
        
        s_appMenuItem = [s_appMenu->GetNative() itemAtIndex:0];
        
        if (currentMenu == nullptr)
        {
            currentMenu = [s_appMenuItem menu];
        }
        
        [[s_appMenuItem menu] removeItem:s_appMenuItem];
        
        [currentMenu insertItem:s_appMenuItem atIndex:0];
        
        if([s_appMenuItem submenu] == nullptr)
        {
            [s_appMenuItem setSubmenu:[NSMenu new]];
        }
    }
    else
    {
        s_appMenuItem = nullptr;
    }
}

extern void SetServicesMenu (ISpkMenu* menu)
{
    auto nativeMenu = dynamic_cast<SpkAppMenu*>(menu);
    [NSApplication sharedApplication].servicesMenu = nativeMenu->GetNative();
}

extern SpkAppMenu* GetAppMenu ()
{
    return s_appMenu.getRaw();
}

extern NSMenuItem* GetAppMenuItem ()
{
    return s_appMenuItem;
}


