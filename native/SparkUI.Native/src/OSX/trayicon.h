//
//  trayicon.h
//  SparkUI.Native.OSX
//

#ifndef trayicon_h
#define trayicon_h

#include "common.h"

class SpkTrayIcon : public ComSingleObject<ISpkTrayIcon, &IID_ISpkTrayIcon>
{
private:
    NSStatusItem* _native;
    bool _isTemplateIcon;

public:
    FORWARD_IUNKNOWN()
    
    SpkTrayIcon();
    
    ~SpkTrayIcon ();
    
    virtual HRESULT SetIcon (void* data, size_t length) override;
    
    virtual HRESULT SetMenu (ISpkMenu* menu) override;
    
    virtual HRESULT SetIsVisible (bool isVisible) override;

    virtual HRESULT SetToolTipText (char* text) override;

    virtual HRESULT SetIsTemplateIcon (bool isTemplateIcon) override;
};

#endif /* trayicon_h */
