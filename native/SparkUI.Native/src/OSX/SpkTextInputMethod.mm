//
//  SpkTextInputMethod.mm
//  SparkUI.Native.OSX
//
//  Created by Benedikt Stebner on 23.11.22.
//

#include "SpkTextInputMethod.h"

SpkTextInputMethod::~SpkTextInputMethod() {
    Client = nullptr;
}

SpkTextInputMethod::SpkTextInputMethod(id<SpkTextInputMethodDelegate> inputMethodDelegate) {
    _inputMethodDelegate = inputMethodDelegate;
}

bool SpkTextInputMethod::IsActive() {
    return Client != nullptr;
}

HRESULT SpkTextInputMethod::SetClient(ISpkTextInputMethodClient *client) {
    START_COM_CALL;
    
    Client = client;
    
    return S_OK;
}

void SpkTextInputMethod::Reset() {
    [_inputMethodDelegate resetInputMethod];
}

void SpkTextInputMethod::SetSurroundingText(char* text, int start, int end) {
    // stringWithUTF8String: throws on a null pointer and returns nil for invalid UTF-8.
    NSString* surroundingText = text != nullptr ? [NSString stringWithUTF8String:text] : nil;

    [_inputMethodDelegate setText:surroundingText != nil ? surroundingText : @""];
    [_inputMethodDelegate setSelection: start:end];
}

void SpkTextInputMethod::SetCursorRect(SpkRect rect) {
    [_inputMethodDelegate setCursorRect: rect];
}

void SpkTextInputMethod::SetSelectionInSurroundingText(int start, int end) {
    [_inputMethodDelegate setSelection: start:end];
}

void SpkTextInputMethod::SetContentType(SpkTextInputContentType contentType) {
    [_inputMethodDelegate setInputContentType:contentType];
}
