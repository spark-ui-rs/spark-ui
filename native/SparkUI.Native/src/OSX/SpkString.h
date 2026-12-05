//
//  SpkString.h
//  SparkUI.Native.OSX
//

#ifndef SpkString_h
#define SpkString_h

extern ISpkString* CreateSpkString(NSString* string);
extern ISpkStringArray* CreateSpkStringArray(NSArray<NSString*>* array);
extern ISpkStringArray* CreateSpkStringArray(NSArray<NSURL*>* array);
extern ISpkStringArray* CreateSpkStringArray(NSString* string);
extern ISpkString* CreateByteArray(void* data, int len);
extern NSString* GetNSStringAndRelease(ISpkString* s);
extern NSString* GetNSStringWithoutRelease(ISpkString* s);
extern NSArray<NSString*>* GetNSArrayOfStringsAndRelease(ISpkStringArray* array);
#endif /* SpkString_h */
