#include "common.h"

extern SpkDragDropEffects ConvertDragDropEffects(NSDragOperation nsop)
{
    int effects = 0;
    if((nsop & NSDragOperationCopy) != 0)
        effects |= (int)SpkDragDropEffects::Copy;
    if((nsop & NSDragOperationMove) != 0)
        effects |= (int)SpkDragDropEffects::Move;
    if((nsop & NSDragOperationLink) != 0)
        effects |= (int)SpkDragDropEffects::Link;
    return (SpkDragDropEffects)effects;
};

extern NSString* GetSpkCustomDataType()
{
    static NSString* result = nil;
    
    if (result == nil)
    {
        const size_t bufferSize = 256;
        char buffer[bufferSize];
        snprintf(buffer, bufferSize, "net.sparkui.inproc.uti.n%in", getpid());
        result = [NSString stringWithUTF8String:buffer];
    }
    
    return result;
}

@interface SpkDndSource : NSObject<NSDraggingSource>

@end

@implementation SpkDndSource
{
    NSDragOperation _operation;
    ComPtr<ISpkDndResultCallback> _cb;
    void* _sourceHandle;
};

- (NSDragOperation)draggingSession:(nonnull NSDraggingSession *)session sourceOperationMaskForDraggingContext:(NSDraggingContext)context
{
    return _operation;
}

- (SpkDndSource*) initWithOperation: (NSDragOperation)operation
                        andCallback: (ISpkDndResultCallback*) cb
                    andSourceHandle: (void*) handle
{
    self = [super init];
    _operation = operation;
    _cb = cb;
    _sourceHandle = handle;
    return self;
}

- (void)draggingSession:(NSDraggingSession *)session
           endedAtPoint:(NSPoint)screenPoint
              operation:(NSDragOperation)operation
{
    if(_cb != nil)
    {
        auto cb = _cb;
        _cb = nil;
        cb->OnDragAndDropComplete(ConvertDragDropEffects(operation));
    }
    if(_sourceHandle != nil)
    {
        FreeSpkGCHandle(_sourceHandle);
        _sourceHandle = nil;
    }
}

- (void*) gcHandle
{
    return _sourceHandle;
}

@end

extern NSObject<NSDraggingSource>* CreateDraggingSource(NSDragOperation op, ISpkDndResultCallback* cb, void* handle)
{
    return [[SpkDndSource alloc] initWithOperation:op andCallback:cb andSourceHandle:handle];
};

extern void* GetSpkDataObjectHandleFromDraggingInfo(NSObject<NSDraggingInfo>* info)
{
    id obj = [info draggingSource];
    if(obj == nil)
        return nil;
    if([obj isKindOfClass: [SpkDndSource class]])
    {
        auto src = (SpkDndSource*)obj;
        return [src gcHandle];
    }
    return nil;
}
