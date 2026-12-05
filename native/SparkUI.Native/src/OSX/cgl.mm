#include "common.h"
#include <dlfcn.h>

static CGLContextObj CreateCglContext(CGLContextObj share)
{
    int attributes[] = {
        kCGLPFAAccelerated,
        kCGLPFAOpenGLProfile, (CGLPixelFormatAttribute)kCGLOGLPVersion_3_2_Core,
        kCGLPFADepthSize, 8,
        kCGLPFAStencilSize, 8,
        kCGLPFAColorSize, 32,
        0
    };
    
    CGLPixelFormatObj pix;
    CGLError errorCode;
    GLint num; // stores the number of possible pixel formats
    errorCode = CGLChoosePixelFormat( (CGLPixelFormatAttribute*)attributes, &pix, &num );
    if(errorCode != 0)
        return nil;
    CGLContextObj ctx = nil;
    errorCode = CGLCreateContext(pix, share, &ctx );
    CGLDestroyPixelFormat( pix );
    if(errorCode != 0)
        return nil;
    return ctx;
};



class SpkGlContext : public virtual ComSingleObject<ISpkGlContext, &IID_ISpkGlContext>
{
    // Debug
    int _usageCount = 0;
public:
    CGLContextObj Context;
    int SampleCount = 0, StencilBits = 0;
    FORWARD_IUNKNOWN()
    
    class SavedGlContext : public virtual ComUnknownObject
    {
        CGLContextObj _savedContext;
        ComPtr<SpkGlContext> _parent;
    public:
        SavedGlContext(CGLContextObj saved, SpkGlContext* parent)
        {
            _savedContext = saved;
            _parent = parent;
            _parent->_usageCount++;
        }
        
        ~SavedGlContext()
        {
            if(_parent->Context == CGLGetCurrentContext())
                CGLSetCurrentContext(_savedContext);
            _parent->_usageCount--;
            CGLUnlockContext(_parent->Context);
        }
    };
    
    SpkGlContext(CGLContextObj context)
    {
        Context = context;
        if (getenv("SPARK_UI_CGL_LIFETIME_DIAGNOSTICS"))
            fprintf(stderr, "CGL_CONTEXT_CREATE %p\n", Context);
        CGLPixelFormatObj fmt = CGLGetPixelFormat(context);
        CGLDescribePixelFormat(fmt, 0, kCGLPFASamples, &SampleCount);
        CGLDescribePixelFormat(fmt, 0, kCGLPFAStencilSize, &StencilBits);
        
    }
    
    virtual HRESULT LegacyMakeCurrent() override
    {
        START_COM_CALL;
        
        if(CGLSetCurrentContext(Context) != 0)
            return E_FAIL;
        return S_OK;
    }
    
    virtual HRESULT MakeCurrent(IUnknown** ppv) override
    {
        START_COM_CALL;
        
        CGLContextObj saved = CGLGetCurrentContext();
        CGLLockContext(Context);
        if(CGLSetCurrentContext(Context) != 0)
        {
            CGLUnlockContext(Context);
            return E_FAIL;
        }
        *ppv = new SavedGlContext(saved, this);
        
        return S_OK;
    }
    
    virtual int GetSampleCount() override
    {
        return SampleCount;
    }
    
    virtual int GetStencilSize() override
    {
        return StencilBits;
    }
    
    virtual void* GetNativeHandle() override
    {
        return Context;
    }
    
    int texImageIOSurface2D(int target, int internal_format,
                                int width, int height, int format, int type, void* ioSurface, int plane) override
    {
        return CGLTexImageIOSurface2D(Context, target, internal_format, width, height, format, type, (IOSurfaceRef)ioSurface, plane);
    }
    
    bool GetIOKitRegistryId(uint64_t *value) override {
        if (@available(macOS 10.13, *))
        {
            
            GLint rendererId;
            if(CGLGetParameter(Context, kCGLCPCurrentRendererID, &rendererId) != 0)
                return false;
            
            GLint rendererCount = 0;
            CGLRendererInfoObj rendererInfo;
            
            if(CGLQueryRendererInfo(0xFFFFFFFF, &rendererInfo, &rendererCount))
                return false;
            
            @try
            {
                for(auto i = 0; i < rendererCount; i++)
                {
                    GLint thisRendererID;
                    
                    CGLDescribeRenderer(rendererInfo, i, kCGLRPRendererID, &thisRendererID);
                    if(thisRendererID == rendererId)
                    {
                        GLint gpuIDLow  = 0;
                        GLint gpuIDHigh = 0;
                        
                        if(CGLDescribeRenderer(rendererInfo, i, kCGLRPRegistryIDLow, &gpuIDLow))
                            return false;
                        
                        if(CGLDescribeRenderer(rendererInfo, i, kCGLRPRegistryIDHigh, &gpuIDHigh))
                            return false;
                        
                        *value = ((uint64_t)(uint32_t)gpuIDHigh << 32) | (uint32_t)gpuIDLow;
                        return true;
                    }
                }
                return false;
                
            }
            @finally
            {
                CGLDestroyRendererInfo(rendererInfo);
            }
        }
        else
            return false;
    }
    
    
    ~SpkGlContext()
    {
        if (getenv("SPARK_UI_CGL_LIFETIME_DIAGNOSTICS"))
            fprintf(stderr, "CGL_CONTEXT_DESTROY %p\n", Context);
        CGLReleaseContext(Context);
    }
};

class SpkGlDisplay : public virtual ComSingleObject<ISpkGlDisplay, &IID_ISpkGlDisplay>
{
    void* _libgl;
    
public:
    FORWARD_IUNKNOWN()
    
    SpkGlDisplay()
    {
        _libgl = dlopen("/System/Library/Frameworks/OpenGL.framework/Versions/A/Libraries/libGL.dylib", RTLD_LAZY);
    }
    
    virtual void* GetProcAddress(char* proc)  override
    {
        return dlsym(_libgl, proc);
    }
    
    virtual HRESULT CreateContext(ISpkGlContext* share, ISpkGlContext**ppv) override
    {
        START_COM_CALL;
        
        CGLContextObj shareContext = nil;
        if(share != nil)
        {
            SpkGlContext* shareCtx = dynamic_cast<SpkGlContext*>(share);
            if(shareCtx != nil)
                shareContext = shareCtx->Context;
        }
        CGLContextObj ctx = ::CreateCglContext(shareContext);
        if(ctx == nil)
            return E_FAIL;
        *ppv = new SpkGlContext(ctx);
        return S_OK;
    }
    
    virtual HRESULT WrapContext(void* native, ISpkGlContext**ppv) override
    {
        START_COM_CALL;
        
        if(native == nil)
            return E_INVALIDARG;
        *ppv = new SpkGlContext((CGLContextObj) native);
        return S_OK;
    }
    
    virtual void LegacyClearCurrentContext() override
    {
        CGLSetCurrentContext(nil);
    }
};

static ComStaticPtr<SpkGlDisplay> GlDisplay(comnew<SpkGlDisplay>());


extern ISpkGlDisplay* GetGlDisplay()
{
    return GlDisplay;
};

