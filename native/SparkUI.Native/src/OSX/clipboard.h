#pragma once

#include "common.h"

@interface WriteableClipboardItem : NSObject <NSPasteboardWriting>
- (nonnull instancetype) initWithItem:(nonnull ISpkClipboardDataItem*)item source:(nonnull ISpkClipboardDataSource*)source;
@end
