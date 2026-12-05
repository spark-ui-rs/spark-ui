//
//  SpkString.m
//  SparkUI.Native.OSX
//

#include "common.h"
#include <vector>

class SpkStringImpl : public virtual ComSingleObject<ISpkString, &IID_ISpkString>
{
private:
    int _length;
    const char* _cstring;
    
public:
    FORWARD_IUNKNOWN()
    
    SpkStringImpl(NSString* string)
    { 
        auto cstring = [string cStringUsingEncoding:NSUTF8StringEncoding];
        _length = (int)[string lengthOfBytesUsingEncoding:NSUTF8StringEncoding];
        
        _cstring = (const char*)malloc(_length + 5);
        
        memset((void*)_cstring, 0, _length + 5);
        memcpy((void*)_cstring, (void*)cstring, _length);
    }
    
    SpkStringImpl(void*ptr, int len)
    {
        _length = len;
        _cstring = (const char*)malloc(_length);
        memcpy((void*)_cstring, ptr, len);
    }
    
    virtual ~SpkStringImpl()
    {
        free((void*)_cstring);
    }
    
    virtual HRESULT Pointer(void**retOut) override
    {
        START_COM_CALL;
        
        @autoreleasepool
        {
            if(retOut == nullptr)
            {
                return E_POINTER;
            }
            
            *retOut = (void*)_cstring;
            
            return S_OK;
        }
    }
    
    virtual HRESULT Length(int*retOut) override
    {
        START_COM_CALL;
        
        @autoreleasepool
        {
            if(retOut == nullptr)
            {
                return E_POINTER;
            }
            
            *retOut = _length;
            
            return S_OK;
        }
    }
};

class SpkStringArrayImpl : public virtual ComSingleObject<ISpkStringArray, &IID_ISpkStringArray>
{
private:
    std::vector<ComPtr<SpkStringImpl>> _list;
public:
    FORWARD_IUNKNOWN()
    SpkStringArrayImpl(NSArray<NSString*>* array)
    {
        for(int c = 0; c < [array count]; c++)
        {
            _list.push_back(comnew<SpkStringImpl>([array objectAtIndex:c]));
        }
    }
    
    SpkStringArrayImpl(NSArray<NSURL*>* array)
    {
        for(int c = 0; c < [array count]; c++)
        {
            auto s = comnew<SpkStringImpl>([array objectAtIndex:c].absoluteString);
            _list.push_back(s);
        }
    }
    
    SpkStringArrayImpl(NSString* string)
    {
        _list.push_back(comnew<SpkStringImpl>(string));
    }
    
    virtual unsigned int GetCount() override
    {
        return (unsigned int)_list.size();
    }
    
    virtual HRESULT Get(unsigned int index, ISpkString**ppv) override
    {
        START_COM_CALL;
        
        @autoreleasepool
        {
            if(_list.size() <= index)
                return E_INVALIDARG;
            *ppv = _list[index].getRetainedReference();
            return S_OK;
        }
    }
};

ISpkString* CreateSpkString(NSString* string)
{
    return new SpkStringImpl(string);
}


ISpkStringArray* CreateSpkStringArray(NSArray<NSString*> * array)
{
    return new SpkStringArrayImpl(array);
}

ISpkStringArray* CreateSpkStringArray(NSArray<NSURL*> * array)
{
    return new SpkStringArrayImpl(array);
}

ISpkStringArray* CreateSpkStringArray(NSString* string)
{
    return new SpkStringArrayImpl(string);
}

ISpkString* CreateByteArray(void* data, int len)
{
    return new SpkStringImpl(data, len);
}

NSString* GetNSStringAndRelease(ISpkString* s)
{
    NSString* result = nil;
    
    if (s != nullptr)
    {
        char* p;
        if (s->Pointer((void**)&p) == S_OK && p != nullptr)
            result = [NSString stringWithUTF8String:p];
        
        s->Release();
    }
    
    return result;
}

NSString* GetNSStringWithoutRelease(ISpkString* s)
{
    NSString* result = nil;
    
    if (s != nullptr)
    {
        char* p;
        if (s->Pointer((void**)&p) == S_OK && p != nullptr)
            result = [NSString stringWithUTF8String:p];
    }
    
    return result;
}

NSArray<NSString*>* GetNSArrayOfStringsAndRelease(ISpkStringArray* array)
{
    auto output = [NSMutableArray array];
    if (array)
    {
        ISpkString* arrayItem;
        for (int i = 0; i < array->GetCount(); i++)
        {
            if (array->Get(i, &arrayItem) == 0) {
                NSString* ext = GetNSStringAndRelease(arrayItem);
                [output addObject:ext];
            }
        }
        array->Release();
    }
    return output;
}
