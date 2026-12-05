//
//  SpkTextInputMethodHost.h
//  SparkUI.Native.OSX
//
//  Created by Benedikt Stebner on 24.11.22.
//

#ifndef SpkTextInputMethodHost_h
#define SpkTextInputMethodHost_h

@protocol SpkTextInputMethodDelegate
@required
-(void) setText:(NSString* _Nonnull) text;
-(void) setCursorRect:(SpkRect) cursorRect;
-(void) setSelection: (int) start : (int) end;
-(void) resetInputMethod;
-(void) setInputContentType:(SpkTextInputContentType) contentType;

@end

#endif /* SpkTextInputMethodHost_h */
