#ifndef SPARK_NATIVE_OSX_WINDOWBASEIMPL_H
#define SPARK_NATIVE_OSX_WINDOWBASEIMPL_H

#include "rendertarget.h"
#include "INSWindowHolder.h"
#include "SpkTextInputMethod.h"
#include "TopLevelImpl.h"
#include <list>

@class SpkMenu;
@protocol SpkWindowProtocol;

class WindowBaseImpl : public virtual TopLevelImpl,
                       public virtual ISpkWindowBase,
                       public virtual ISpkWindowBlurMaterial,
                       public INSWindowHolder {

public:
    FORWARD_IUNKNOWN()

    BEGIN_INTERFACE_MAP()
        INHERIT_INTERFACE_MAP(TopLevelImpl)
        INTERFACE_MAP_ENTRY(ISpkWindowBase, IID_ISpkWindowBase)
        INTERFACE_MAP_ENTRY(ISpkWindowBlurMaterial, IID_ISpkWindowBlurMaterial)
    END_INTERFACE_MAP()

    virtual ~WindowBaseImpl();

    WindowBaseImpl(ISpkWindowBaseEvents *events, bool usePanel = false);

    virtual HRESULT ObtainNSWindowHandle(void **ret) override;

    virtual HRESULT ObtainNSWindowHandleRetained(void **ret) override;

    virtual NSWindow *GetNSWindow() override;

    virtual HRESULT Show(bool activate, bool isDialog) override;

    virtual bool IsShown ();

    virtual bool ShouldTakeFocusOnShow();

    virtual HRESULT Hide() override;

    virtual HRESULT Activate() override;

    virtual HRESULT SetTopMost(bool value) override;

    virtual HRESULT Close() override;

    virtual HRESULT GetFrameSize(SpkSize *ret) override;

    virtual HRESULT SetMinMaxSize(SpkSize minSize, SpkSize maxSize) override;

    virtual HRESULT Resize(double x, double y, SpkPlatformResizeReason reason) override;

    virtual HRESULT SetMainMenu(ISpkMenu *menu) override;

    virtual HRESULT BeginMoveDrag() override;

    virtual HRESULT BeginResizeDrag(__attribute__((unused)) SpkWindowEdge edge) override;

    virtual HRESULT GetPosition(SpkPoint *ret) override;

    virtual HRESULT SetPosition(SpkPoint point) override;

    virtual HRESULT SetFrameThemeVariant(SpkPlatformThemeVariant variant) override;

    virtual HRESULT SetTransparencyMode(SpkWindowTransparencyMode mode) override;
    virtual HRESULT SetBlurMaterial(int material, int appearance) override;
                           
    virtual bool IsModal();

    id<SpkWindowProtocol> GetWindowProtocol ();
                           
    virtual void BringToFront ();

    virtual bool CanZoom() { return false; }
                           
    virtual HRESULT SetParent(ISpkWindowBase* parent) override;

    void UpdateWindowLevel();

protected:
    virtual NSWindowLevel GetBaseWindowLevel();

    virtual NSWindowStyleMask CalculateStyleMask() = 0;
    virtual void UpdateAppearance() override;
    virtual void SetClientSize(NSSize size) override;

private:
    void CreateNSWindow (bool isDialog);
    void CleanNSWindow ();

    bool hasPosition;
    NSSize lastSize;
    NSSize lastMinSize;
    NSSize lastMaxSize;
    SpkMenu* lastMenu;
    bool _inResize;

protected:
    AutoFitContentView *StandardContainer;
    SpkPoint lastPositionSet;
    bool _shown;
    bool _isTopmost = false;
    std::list<ComObjectWeakPtr<WindowBaseImpl>> _children;

public:
    ComObjectWeakPtr<WindowBaseImpl> Parent = nullptr;
    NSWindow * Window;
    ComPtr<ISpkWindowBaseEvents> BaseEvents;
};

#endif //SPARK_NATIVE_OSX_WINDOWBASEIMPL_H
