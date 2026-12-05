//
//  SpkTextInputMethod.h
//  SparkUI.Native.OSX
//
//  Created by Benedikt Stebner on 22.11.22.
//

#ifndef SpkTextInputMethod_h
#define SpkTextInputMethod_h

#import <Foundation/Foundation.h>

#include "com.h"
#include "comimpl.h"
#include "spark-native.h"
#import "SpkTextInputMethodDelegate.h"

class SpkTextInputMethod: public virtual ComObject, public virtual ISpkTextInputMethod, public virtual ISpkTextInputMethodOptions{
private:
    id<SpkTextInputMethodDelegate> _inputMethodDelegate;
public:
    FORWARD_IUNKNOWN()
    
    BEGIN_INTERFACE_MAP()
    INTERFACE_MAP_ENTRY(ISpkTextInputMethod, IID_ISpkTextInputMethod)
    INTERFACE_MAP_ENTRY(ISpkTextInputMethodOptions, IID_ISpkTextInputMethodOptions)
    END_INTERFACE_MAP()
    
    virtual ~SpkTextInputMethod();
    
    SpkTextInputMethod(id<SpkTextInputMethodDelegate> inputMethodDelegate);
    
    bool IsActive ();
    
    HRESULT SetClient (ISpkTextInputMethodClient* client) override;
    
    virtual void Reset () override;
    
    virtual void SetCursorRect (SpkRect rect) override;
    
    virtual void SetSurroundingText (char* text, int start, int end) override;
    
    virtual void SetSelectionInSurroundingText (int start, int end) override;

    virtual void SetContentType (SpkTextInputContentType contentType) override;
    
public:
    ComPtr<ISpkTextInputMethodClient> Client;
};
#endif /* SpkTextInputMethod_h */
