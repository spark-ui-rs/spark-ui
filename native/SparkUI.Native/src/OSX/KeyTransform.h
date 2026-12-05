#ifndef keytransform_h
#define keytransform_h

#import <cstdint>
#include "common.h"

SpkPhysicalKey PhysicalKeyFromScanCode(uint16_t scanCode);

SpkKey VirtualKeyFromScanCode(uint16_t scanCode, NSEventModifierFlags modifierFlags);

NSString* KeySymbolFromScanCode(uint16_t scanCode, NSEventModifierFlags modifierFlags);

uint16_t MenuCharFromVirtualKey(SpkKey key);

#endif
