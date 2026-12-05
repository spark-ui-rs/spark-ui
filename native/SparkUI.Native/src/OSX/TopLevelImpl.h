//
//  TopLevelImpl.h
//  SparkUI.Native.OSX
//
//  Created by Benedikt Stebner on 16.05.24.
//

#ifndef TopLevelImpl_h
#define TopLevelImpl_h

#include "rendertarget.h"
#include "INSWindowHolder.h"
#include "SpkTextInputMethod.h"
#include "AutoFitContentView.h"
#include <list>

class TopLevelImpl : public virtual ComObject,
                     public virtual ISpkTopLevel,
                     public INSViewHolder{
    
public:
    FORWARD_IUNKNOWN()
    BEGIN_INTERFACE_MAP()
    INTERFACE_MAP_ENTRY(ISpkTopLevel, IID_ISpkTopLevel)
    END_INTERFACE_MAP()
    
    virtual ~TopLevelImpl();
    
    TopLevelImpl(ISpkTopLevelEvents* events);
                         
    virtual SpkView *GetNSView() override;
                         
    virtual HRESULT SetCursor(ISpkCursor* cursor) override;
                         
    virtual HRESULT GetScaling(double*ret) override;
                         
    virtual HRESULT GetClientSize(SpkSize *ret) override;
                           
    virtual HRESULT GetInputMethod(ISpkTextInputMethod **ppv) override;
                           
    virtual HRESULT ObtainNSViewHandle(void** retOut) override;
                                                  
    virtual HRESULT ObtainNSViewHandleRetained(void** retOut) override;
                           
    virtual HRESULT CreateSoftwareRenderTarget(ISpkSoftwareRenderTarget** ret) override;
                                                  
    virtual HRESULT CreateMetalRenderTarget(ISpkMetalDevice* device, ISpkMetalRenderTarget** ret) override;
                           
    virtual HRESULT CreateGlRenderTarget(ISpkGlContext* context, ISpkGlSurfaceRenderTarget** ret) override;

    virtual HRESULT CreateNativeControlHost(ISpkNativeControlHost **retOut) override;
                         
    virtual HRESULT Invalidate() override;
                         
    virtual HRESULT PointToClient(SpkPoint point, SpkPoint *ret) override;

    virtual HRESULT PointToScreen(SpkPoint point, SpkPoint *ret) override;
     
    virtual HRESULT SetTransparencyMode(SpkWindowTransparencyMode mode) override;

    virtual HRESULT GetCurrentDisplayId (CGDirectDisplayID* ret) override;

    virtual HRESULT BeginDragAndDropOperation(
        SpkDragDropEffects effects,
        SpkPoint point,
        ISpkClipboardDataSource* source,
        ISpkDndResultCallback* callback,
        void* sourceHandle) override;

protected:
    NSCursor *cursor;
    virtual void UpdateAppearance();
                           
public:
    NSObject<IRenderTarget> *currentRenderTarget;
    ComPtr<SpkTextInputMethod> InputMethod;
    ComPtr<ISpkTopLevelEvents> TopLevelEvents;
    SpkView *View;
                         
    void UpdateCursor();
    virtual void SetClientSize(NSSize size);
};

#endif /* TopLevelImpl_h */
