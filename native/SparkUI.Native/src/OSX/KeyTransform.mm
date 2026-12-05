#include "KeyTransform.h"

#import <Carbon/Carbon.h>
#include <array>
#include <unordered_map>

struct KeyInfo
{
    uint16_t scanCode;
    SpkPhysicalKey physicalKey;
    SpkKey qwertyKey;
    uint16_t menuChar;
};

// ScanCode - PhysicalKey - Key mapping (the virtual key is mapped as in a standard QWERTY keyboard)
// https://github.com/chromium/chromium/blob/main/ui/events/keycodes/dom/dom_code_data.inc
// This list has the same order as the PhysicalKey enum.
const KeyInfo keyInfos[] =
{
    // Writing System Keys
    { 0x32, SpkPhysicalKeyBackquote, SpkKeyOem3, '`' },
    { 0x2A, SpkPhysicalKeyBackslash, SpkKeyOem5, '\\' },
    { 0x21, SpkPhysicalKeyBracketLeft,SpkKeyOem4, '[' },
    { 0x1E, SpkPhysicalKeyBracketRight, SpkKeyOem6, ']' },
    { 0x2B, SpkPhysicalKeyComma, SpkKeyOemComma, ',' },
    { 0x1D, SpkPhysicalKeyDigit0, SpkKeyD0, '0' },
    { 0x12, SpkPhysicalKeyDigit1, SpkKeyD1, '1' },
    { 0x13, SpkPhysicalKeyDigit2, SpkKeyD2, '2' },
    { 0x14, SpkPhysicalKeyDigit3, SpkKeyD3, '3' },
    { 0x15, SpkPhysicalKeyDigit4, SpkKeyD4, '4' },
    { 0x17, SpkPhysicalKeyDigit5, SpkKeyD5, '5' },
    { 0x16, SpkPhysicalKeyDigit6, SpkKeyD6, '6' },
    { 0x1A, SpkPhysicalKeyDigit7, SpkKeyD7, '7' },
    { 0x1C, SpkPhysicalKeyDigit8, SpkKeyD8, '8' },
    { 0x19, SpkPhysicalKeyDigit9, SpkKeyD9, '9' },
    { 0x18, SpkPhysicalKeyEqual, SpkKeyOemPlus, '=' },
    { 0x0A, SpkPhysicalKeyIntlBackslash, SpkKeyOem102, 0 },
    { 0x5E, SpkPhysicalKeyIntlRo, SpkKeyOem102, 0 },
    { 0x5D, SpkPhysicalKeyIntlYen, SpkKeyOem5, 0 },
    { 0x00, SpkPhysicalKeyA, SpkKeyA, 'a' },
    { 0x0B, SpkPhysicalKeyB, SpkKeyB, 'b' },
    { 0x08, SpkPhysicalKeyC, SpkKeyC, 'c' },
    { 0x02, SpkPhysicalKeyD, SpkKeyD, 'd' },
    { 0x0E, SpkPhysicalKeyE, SpkKeyE, 'e' },
    { 0x03, SpkPhysicalKeyF, SpkKeyF, 'f' },
    { 0x05, SpkPhysicalKeyG, SpkKeyG, 'g' },
    { 0x04, SpkPhysicalKeyH, SpkKeyH, 'h' },
    { 0x22, SpkPhysicalKeyI, SpkKeyI, 'i' },
    { 0x26, SpkPhysicalKeyJ, SpkKeyJ, 'j' },
    { 0x28, SpkPhysicalKeyK, SpkKeyK, 'k' },
    { 0x25, SpkPhysicalKeyL, SpkKeyL, 'l' },
    { 0x2E, SpkPhysicalKeyM, SpkKeyM, 'm' },
    { 0x2D, SpkPhysicalKeyN, SpkKeyN, 'n' },
    { 0x1F, SpkPhysicalKeyO, SpkKeyO, 'o' },
    { 0x23, SpkPhysicalKeyP, SpkKeyP, 'p' },
    { 0x0C, SpkPhysicalKeyQ, SpkKeyQ, 'q' },
    { 0x0F, SpkPhysicalKeyR, SpkKeyR, 'r' },
    { 0x01, SpkPhysicalKeyS, SpkKeyS, 's' },
    { 0x11, SpkPhysicalKeyT, SpkKeyT, 't' },
    { 0x20, SpkPhysicalKeyU, SpkKeyU, 'u' },
    { 0x09, SpkPhysicalKeyV, SpkKeyV, 'v' },
    { 0x0D, SpkPhysicalKeyW, SpkKeyW, 'w' },
    { 0x07, SpkPhysicalKeyX, SpkKeyX, 'x' },
    { 0x10, SpkPhysicalKeyY, SpkKeyY, 'y' },
    { 0x06, SpkPhysicalKeyZ, SpkKeyZ, 'z' },
    { 0x1B, SpkPhysicalKeyMinus, SpkKeyOemMinus, '-' },
    { 0x2F, SpkPhysicalKeyPeriod, SpkKeyOemPeriod, '.' },
    { 0x27, SpkPhysicalKeyQuote, SpkKeyOem7, '\'' },
    { 0x29, SpkPhysicalKeySemicolon, SpkKeyOem1, ';' },
    { 0x2C, SpkPhysicalKeySlash, SpkKeyOem2, '/' },

    // Functional Keys
    { 0x3A, SpkPhysicalKeyAltLeft, SpkKeyLeftAlt, 0 },
    { 0x3D, SpkPhysicalKeyAltRight, SpkKeyRightAlt, 0 },
    { 0x33, SpkPhysicalKeyBackspace, SpkKeyBack, kBackspaceCharCode },
    { 0x39, SpkPhysicalKeyCapsLock, SpkKeyCapsLock, 0 },
    { 0x6E, SpkPhysicalKeyContextMenu, SpkKeyApps, 0 },
    { 0x3B, SpkPhysicalKeyControlLeft, SpkKeyLeftCtrl, 0 },
    { 0x3E, SpkPhysicalKeyControlRight, SpkKeyRightCtrl, 0 },
    { 0x24, SpkPhysicalKeyEnter, SpkKeyEnter, kReturnCharCode },
    { 0x37, SpkPhysicalKeyMetaLeft, SpkKeyLWin, 0 },
    { 0x36, SpkPhysicalKeyMetaRight, SpkKeyRWin, 0 },
    { 0x38, SpkPhysicalKeyShiftLeft, SpkKeyLeftShift, 0 },
    { 0x3C, SpkPhysicalKeyShiftRight, SpkKeyRightShift, 0 },
    { 0x31, SpkPhysicalKeySpace, SpkKeySpace, kSpaceCharCode },
    { 0x30, SpkPhysicalKeyTab, SpkKeyTab, kTabCharCode },
    //{   , SpkPhysicalKeyConvert, 0 },
    //{   , SpkPhysicalKeyKanaMode, 0 },
    { 0x68, SpkPhysicalKeyLang1, SpkKeyKanaMode, 0 },
    { 0x66, SpkPhysicalKeyLang2, SpkKeyHanjaMode, 0 },
    //{   , SpkPhysicalKeyLang3, 0 },
    //{   , SpkPhysicalKeyLang4, 0 },
    //{   , SpkPhysicalKeyLang5, 0 },
    //{   , SpkPhysicalKeyNonConvert, 0 },

    // Control Pad Section
    { 0x75, SpkPhysicalKeyDelete, SpkKeyDelete, NSDeleteFunctionKey },
    { 0x77, SpkPhysicalKeyEnd, SpkKeyEnd, NSEndFunctionKey },
    //{   , SpkPhysicalKeyHelp, 0 },
    { 0x73, SpkPhysicalKeyHome, SpkKeyHome, NSHomeFunctionKey },
    { 0x72, SpkPhysicalKeyInsert, SpkKeyInsert, NSInsertFunctionKey },
    { 0x79, SpkPhysicalKeyPageDown, SpkKeyPageDown, NSPageDownFunctionKey },
    { 0x74, SpkPhysicalKeyPageUp, SpkKeyPageUp, NSPageUpFunctionKey },

    // Arrow Pad Section
    { 0x7D, SpkPhysicalKeyArrowDown, SpkKeyDown, NSDownArrowFunctionKey },
    { 0x7B, SpkPhysicalKeyArrowLeft, SpkKeyLeft, NSLeftArrowFunctionKey },
    { 0x7C, SpkPhysicalKeyArrowRight, SpkKeyRight, NSRightArrowFunctionKey },
    { 0x7E, SpkPhysicalKeyArrowUp, SpkKeyUp, NSUpArrowFunctionKey },

    // Numpad Section
    { 0x47, SpkPhysicalKeyNumLock, SpkKeyClear, kClearCharCode },
    { 0x52, SpkPhysicalKeyNumPad0, SpkKeyNumPad0, '0' },
    { 0x53, SpkPhysicalKeyNumPad1, SpkKeyNumPad1, '1' },
    { 0x54, SpkPhysicalKeyNumPad2, SpkKeyNumPad2, '2' },
    { 0x55, SpkPhysicalKeyNumPad3, SpkKeyNumPad3, '3' },
    { 0x56, SpkPhysicalKeyNumPad4, SpkKeyNumPad4, '4' },
    { 0x57, SpkPhysicalKeyNumPad5, SpkKeyNumPad5, '5' },
    { 0x58, SpkPhysicalKeyNumPad6, SpkKeyNumPad6, '6' },
    { 0x59, SpkPhysicalKeyNumPad7, SpkKeyNumPad7, '7' },
    { 0x5B, SpkPhysicalKeyNumPad8, SpkKeyNumPad8, '8' },
    { 0x5C, SpkPhysicalKeyNumPad9, SpkKeyNumPad9, '9' },
    { 0x45, SpkPhysicalKeyNumPadAdd, SpkKeyAdd, '+' },
    //{   , SpkPhysicalKeyNumPadClear, 0 },
    { 0x5F, SpkPhysicalKeyNumPadComma, SpkKeyAbntC2, 0 },
    { 0x41, SpkPhysicalKeyNumPadDecimal, SpkKeyDecimal, '.' },
    { 0x4B, SpkPhysicalKeyNumPadDivide, SpkKeyDivide, '/' },
    { 0x4C, SpkPhysicalKeyNumPadEnter, SpkKeyEnter, kReturnCharCode },
    { 0x51, SpkPhysicalKeyNumPadEqual, SpkKeyOemPlus, '=' },
    { 0x43, SpkPhysicalKeyNumPadMultiply, SpkKeyMultiply, '*' },
    //{   , SpkPhysicalKeyNumPadParenLeft, 0 },
    //{   , SpkPhysicalKeyNumPadParenRight, 0 },
    { 0x4E, SpkPhysicalKeyNumPadSubtract, SpkKeySubtract, '-' },

    // Function Section
    { 0x35, SpkPhysicalKeyEscape, SpkKeyEscape, kEscapeCharCode },
    { 0x7A, SpkPhysicalKeyF1, SpkKeyF1, NSF1FunctionKey },
    { 0x78, SpkPhysicalKeyF2, SpkKeyF2, NSF2FunctionKey },
    { 0x63, SpkPhysicalKeyF3, SpkKeyF3, NSF3FunctionKey },
    { 0x76, SpkPhysicalKeyF4, SpkKeyF4, NSF4FunctionKey },
    { 0x60, SpkPhysicalKeyF5, SpkKeyF5, NSF5FunctionKey },
    { 0x61, SpkPhysicalKeyF6, SpkKeyF6, NSF6FunctionKey },
    { 0x62, SpkPhysicalKeyF7, SpkKeyF7, NSF7FunctionKey },
    { 0x64, SpkPhysicalKeyF8, SpkKeyF8, NSF8FunctionKey },
    { 0x65, SpkPhysicalKeyF9, SpkKeyF9, NSF9FunctionKey },
    { 0x6D, SpkPhysicalKeyF10, SpkKeyF10, NSF10FunctionKey },
    { 0x67, SpkPhysicalKeyF11, SpkKeyF11, NSF11FunctionKey },
    { 0x6F, SpkPhysicalKeyF12, SpkKeyF12, NSF12FunctionKey },
    { 0x69, SpkPhysicalKeyF13, SpkKeyF13, NSF13FunctionKey },
    { 0x6B, SpkPhysicalKeyF14, SpkKeyF14, NSF14FunctionKey },
    { 0x71, SpkPhysicalKeyF15, SpkKeyF15, NSF15FunctionKey },
    { 0x6A, SpkPhysicalKeyF16, SpkKeyF16, NSF16FunctionKey },
    { 0x40, SpkPhysicalKeyF17, SpkKeyF17, NSF17FunctionKey },
    { 0x4F, SpkPhysicalKeyF18, SpkKeyF18, NSF18FunctionKey },
    { 0x50, SpkPhysicalKeyF19, SpkKeyF19, NSF19FunctionKey },
    { 0x5A, SpkPhysicalKeyF20, SpkKeyF20, NSF20FunctionKey },
    //{   , SpkPhysicalKeyF21, 0 },
    //{   , SpkPhysicalKeyF22, 0 },
    //{   , SpkPhysicalKeyF23, 0 },
    //{   , SpkPhysicalKeyF24, 0 },
    //{   , SpkPhysicalKeyPrintScreen, 0 },
    //{   , SpkPhysicalKeyScrollLock, 0 },
    //{   , SpkPhysicalKeyPause, 0 },

    // Media Keys
    //{   , SpkPhysicalKeyBrowserBack, 0 },
    //{   , SpkPhysicalKeyBrowserFavorites, 0 },
    //{   , SpkPhysicalKeyBrowserForward, 0 },
    //{   , SpkPhysicalKeyBrowserHome, 0 },
    //{   , SpkPhysicalKeyBrowserRefresh, 0 },
    //{   , SpkPhysicalKeyBrowserSearch, 0 },
    //{   , SpkPhysicalKeyBrowserStop, 0 },
    //{   , SpkPhysicalKeyEject, 0 },
    //{   , SpkPhysicalKeyLaunchApp1, 0 },
    //{   , SpkPhysicalKeyLaunchApp2, 0 },
    //{   , SpkPhysicalKeyLaunchMail, 0 },
    //{   , SpkPhysicalKeyMediaPlayPause, 0 },
    //{   , SpkPhysicalKeyMediaSelect, 0 },
    //{   , SpkPhysicalKeyMediaStop, 0 },
    //{   , SpkPhysicalKeyMediaTrackNext, 0 },
    //{   , SpkPhysicalKeyMediaTrackPrevious, 0 },
    //{   , SpkPhysicalKeyPower, 0 },
    //{   , SpkPhysicalKeySleep, 0 },
    { 0x49, SpkPhysicalKeyAudioVolumeDown, SpkKeyVolumeDown, 0 },
    { 0x4A, SpkPhysicalKeyAudioVolumeMute, SpkKeyVolumeMute, 0 },
    { 0x48, SpkPhysicalKeyAudioVolumeUp, SpkKeyVolumeUp, 0 },
    //{   , SpkPhysicalKeyWakeUp, 0 },

    // Legacy Keys
    //{   , SpkPhysicalKeyAgain, 0 },
    //{   , SpkPhysicalKeyCopy, 0 },
    //{   , SpkPhysicalKeyCut, 0 },
    //{   , SpkPhysicalKeyFind, 0 },
    //{   , SpkPhysicalKeyOpen, 0 },
    //{   , SpkPhysicalKeyPaste, 0 },
    //{   , SpkPhysicalKeyProps, 0 },
    //{   , SpkPhysicalKeySelect, 0 },
    //{   , SpkPhysicalKeyUndo, 0 }
};

std::unordered_map<uint16_t, SpkKey> virtualKeyFromChar =
{
    // Alphabetic keys
    { 'A', SpkKeyA },
    { 'B', SpkKeyB },
    { 'C', SpkKeyC },
    { 'D', SpkKeyD },
    { 'E', SpkKeyE },
    { 'F', SpkKeyF },
    { 'G', SpkKeyG },
    { 'H', SpkKeyH },
    { 'I', SpkKeyI },
    { 'J', SpkKeyJ },
    { 'K', SpkKeyK },
    { 'L', SpkKeyL },
    { 'M', SpkKeyM },
    { 'N', SpkKeyN },
    { 'O', SpkKeyO },
    { 'P', SpkKeyP },
    { 'Q', SpkKeyQ },
    { 'R', SpkKeyR },
    { 'S', SpkKeyS },
    { 'T', SpkKeyT },
    { 'U', SpkKeyU },
    { 'V', SpkKeyV },
    { 'W', SpkKeyW },
    { 'X', SpkKeyX },
    { 'Y', SpkKeyY },
    { 'Z', SpkKeyZ },
    { 'a', SpkKeyA },
    { 'b', SpkKeyB },
    { 'c', SpkKeyC },
    { 'd', SpkKeyD },
    { 'e', SpkKeyE },
    { 'f', SpkKeyF },
    { 'g', SpkKeyG },
    { 'h', SpkKeyH },
    { 'i', SpkKeyI },
    { 'j', SpkKeyJ },
    { 'k', SpkKeyK },
    { 'l', SpkKeyL },
    { 'm', SpkKeyM },
    { 'n', SpkKeyN },
    { 'o', SpkKeyO },
    { 'p', SpkKeyP },
    { 'q', SpkKeyQ },
    { 'r', SpkKeyR },
    { 's', SpkKeyS },
    { 't', SpkKeyT },
    { 'u', SpkKeyU },
    { 'v', SpkKeyV },
    { 'w', SpkKeyW },
    { 'x', SpkKeyX },
    { 'y', SpkKeyY },
    { 'z', SpkKeyZ },

    // Punctuation: US specific mappings (same as Chromium)
    { ';', SpkKeyOem1 },
    { ':', SpkKeyOem1 },
    { '=', SpkKeyOemPlus },
    { '+', SpkKeyOemPlus },
    { ',', SpkKeyOemComma },
    { '<', SpkKeyOemComma },
    { '-', SpkKeyOemMinus },
    { '_', SpkKeyOemMinus },
    { '.', SpkKeyOemPeriod },
    { '>', SpkKeyOemPeriod },
    { '/', SpkKeyOem2 },
    { '?', SpkKeyOem2 },
    { '`', SpkKeyOem3 },
    { '~', SpkKeyOem3 },
    { '[', SpkKeyOem4 },
    { '{', SpkKeyOem4 },
    { '\\', SpkKeyOem5 },
    { '|', SpkKeyOem5 },
    { ']', SpkKeyOem6 },
    { '}', SpkKeyOem6 },
    { '\'', SpkKeyOem7 },
    { '"', SpkKeyOem7 },

    // Apple function keys
    // https://developer.apple.com/documentation/appkit/1535851-function-key_unicode_values
    { NSDeleteFunctionKey, SpkKeyDelete },
    { NSUpArrowFunctionKey, SpkKeyUp },
    { NSLeftArrowFunctionKey, SpkKeyLeft },
    { NSRightArrowFunctionKey, SpkKeyRight },
    { NSPageUpFunctionKey, SpkKeyPageUp },
    { NSPageDownFunctionKey, SpkKeyPageDown },
    { NSHomeFunctionKey, SpkKeyHome },
    { NSEndFunctionKey, SpkKeyEnd },
    { NSClearLineFunctionKey, SpkKeyClear },
    { NSExecuteFunctionKey, SpkKeyExecute },
    { NSHelpFunctionKey, SpkKeyHelp },
    { NSInsertFunctionKey, SpkKeyInsert },
    { NSMenuFunctionKey, SpkKeyApps },
    { NSPauseFunctionKey, SpkKeyPause },
    { NSPrintFunctionKey, SpkKeyPrint },
    { NSPrintScreenFunctionKey, SpkKeyPrintScreen },
    { NSScrollLockFunctionKey, SpkKeyScroll },
    { NSF1FunctionKey, SpkKeyF1 },
    { NSF2FunctionKey, SpkKeyF2 },
    { NSF3FunctionKey, SpkKeyF3 },
    { NSF4FunctionKey, SpkKeyF4 },
    { NSF5FunctionKey, SpkKeyF5 },
    { NSF6FunctionKey, SpkKeyF6 },
    { NSF7FunctionKey, SpkKeyF7 },
    { NSF8FunctionKey, SpkKeyF8 },
    { NSF9FunctionKey, SpkKeyF9 },
    { NSF10FunctionKey, SpkKeyF10 },
    { NSF11FunctionKey, SpkKeyF11 },
    { NSF12FunctionKey, SpkKeyF12 },
    { NSF13FunctionKey, SpkKeyF13 },
    { NSF14FunctionKey, SpkKeyF14 },
    { NSF15FunctionKey, SpkKeyF15 },
    { NSF16FunctionKey, SpkKeyF16 },
    { NSF17FunctionKey, SpkKeyF17 },
    { NSF18FunctionKey, SpkKeyF18 },
    { NSF19FunctionKey, SpkKeyF19 },
    { NSF20FunctionKey, SpkKeyF20 },
    { NSF21FunctionKey, SpkKeyF21 },
    { NSF22FunctionKey, SpkKeyF22 },
    { NSF23FunctionKey, SpkKeyF23 },
    { NSF24FunctionKey, SpkKeyF24 }
};

typedef std::array<SpkPhysicalKey, 0x7F> PhysicalKeyArray;

static PhysicalKeyArray BuildPhysicalKeyFromScanCode()
{
    PhysicalKeyArray result {};

    for (auto& keyInfo : keyInfos)
    {
        result[keyInfo.scanCode] = keyInfo.physicalKey;
    }

    return result;
}

PhysicalKeyArray physicalKeyFromScanCode = BuildPhysicalKeyFromScanCode();

static std::unordered_map<SpkPhysicalKey, SpkKey, std::hash<int>> BuildQwertyVirtualKeyFromPhysicalKey()
{
    std::unordered_map<SpkPhysicalKey, SpkKey, std::hash<int>> result;
    result.reserve(sizeof(keyInfos) / sizeof(keyInfos[0]));

    for (auto& keyInfo : keyInfos)
    {
        result[keyInfo.physicalKey] = keyInfo.qwertyKey;
    }

    return result;
}

std::unordered_map<SpkPhysicalKey, SpkKey, std::hash<int>> qwertyVirtualKeyFromPhysicalKey = BuildQwertyVirtualKeyFromPhysicalKey();

static std::unordered_map<SpkKey, uint16_t, std::hash<int>> BuildMenuCharFromVirtualKey()
{
    std::unordered_map<SpkKey, uint16_t, std::hash<int>> result;
    result.reserve(100);
    
    for (auto& keyInfo : keyInfos)
    {
        if (keyInfo.menuChar != 0)
            result[keyInfo.qwertyKey] = keyInfo.menuChar;
    }

    return result;
}

std::unordered_map<SpkKey, uint16_t, std::hash<int>> menuCharFromVirtualKey = BuildMenuCharFromVirtualKey();

static bool IsNumpadOrNumericKey(SpkPhysicalKey physicalKey)
{
    return (physicalKey >= SpkPhysicalKeyDigit0 && physicalKey <= SpkPhysicalKeyDigit9)
        || (physicalKey >= SpkPhysicalKeyNumLock && physicalKey <= SpkPhysicalKeyNumPadSubtract);
}

SpkPhysicalKey PhysicalKeyFromScanCode(uint16_t scanCode)
{
    return scanCode < physicalKeyFromScanCode.size() ? physicalKeyFromScanCode[scanCode] : SpkPhysicalKeyNone;
}

static bool IsAllowedAsciiChar(UniChar c)
{
    if (c < 0x20)
    {
        switch (c)
        {
            case kBackspaceCharCode:
            case kReturnCharCode:
            case kTabCharCode:
            case kEscapeCharCode:
                return true;
            default:
                return false;
        }
    }

    if (c == kDeleteCharCode)
        return false;

    return true;
}

static UniCharCount CharsFromScanCode(UInt16 scanCode, NSEventModifierFlags modifierFlags, UInt16 keyAction, UniChar* buffer, UniCharCount bufferSize)
{
    auto currentKeyboard = TISCopyCurrentKeyboardInputSource();
    if (!currentKeyboard)
        return 0;

    auto layoutData = static_cast<CFDataRef>(TISGetInputSourceProperty(currentKeyboard, kTISPropertyUnicodeKeyLayoutData));
    if (!layoutData)
        return 0;

    auto* keyboardLayout = reinterpret_cast<const UCKeyboardLayout*>(CFDataGetBytePtr(layoutData));

    UInt32 deadKeyState = 0;
    UniCharCount length = 0;
    
    int glyphModifiers = 0;
    if (modifierFlags & NSEventModifierFlagShift)
        glyphModifiers |= shiftKey;
    if (modifierFlags & NSEventModifierFlagCapsLock)
        glyphModifiers |= alphaLock;
    if (modifierFlags & NSEventModifierFlagOption)
        glyphModifiers |= optionKey;

    auto result = UCKeyTranslate(
        keyboardLayout,
        scanCode,
        keyAction,
        (glyphModifiers >> 8) & 0xFF,
        LMGetKbdType(),
        kUCKeyTranslateNoDeadKeysBit,
        &deadKeyState,
        bufferSize,
        &length,
        buffer);

    if (result != noErr)
        return 0;

    if (deadKeyState)
    {
        // translate a space with dead key state to get the dead key itself
        result = UCKeyTranslate(
            keyboardLayout,
            kVK_Space,
            keyAction,
            0,
            LMGetKbdType(),
            kUCKeyTranslateNoDeadKeysBit,
            &deadKeyState,
            bufferSize,
            &length,
            buffer);

        if (result != noErr)
            return 0;
    }

    if (length == 1 && buffer[0] <= 0x7F && !IsAllowedAsciiChar(buffer[0]))
        return 0;

    return length;
}

SpkKey VirtualKeyFromScanCode(uint16_t scanCode, NSEventModifierFlags modifierFlags)
{
    auto physicalKey = PhysicalKeyFromScanCode(scanCode);
    if (!IsNumpadOrNumericKey(physicalKey))
    {
        const UniCharCount charCount = 4;
        UniChar chars[charCount];
        auto length = CharsFromScanCode(scanCode, modifierFlags, kUCKeyActionDown, chars, charCount);
        if (length > 0)
        {
            auto it = virtualKeyFromChar.find(chars[0]);
            if (it != virtualKeyFromChar.end())
                return it->second;
        }
    }

    auto it = qwertyVirtualKeyFromPhysicalKey.find(physicalKey);
    return it == qwertyVirtualKeyFromPhysicalKey.end() ? SpkKeyNone : it->second;
}

NSString* KeySymbolFromScanCode(uint16_t scanCode, NSEventModifierFlags modifierFlags)
{
    auto physicalKey = PhysicalKeyFromScanCode(scanCode);

    const UniCharCount charCount = 4;
    UniChar chars[charCount];
    auto length = CharsFromScanCode(scanCode, modifierFlags, kUCKeyActionDisplay, chars, charCount);
    if (length > 0)
        return [NSString stringWithCharacters:chars length:length];

    auto it = qwertyVirtualKeyFromPhysicalKey.find(physicalKey);
    if (it == qwertyVirtualKeyFromPhysicalKey.end())
        return nullptr;

    auto menuChar = MenuCharFromVirtualKey(it->second);
    return menuChar == 0 || menuChar > 0x7E ? nullptr : [NSString stringWithCharacters:&menuChar length:1];
}

uint16_t MenuCharFromVirtualKey(SpkKey key)
{
    auto it = menuCharFromVirtualKey.find(key);
    return it == menuCharFromVirtualKey.end() ? 0 : it->second;
}
