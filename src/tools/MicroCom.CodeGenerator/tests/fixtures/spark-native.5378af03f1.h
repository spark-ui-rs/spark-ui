#pragma once
#include "com.h"
#include "stddef.h"
struct SpkSize;
struct SpkPixelSize;
struct SpkRect;
struct SpkVector;
struct SpkPoint;
struct SpkScreen;
struct SpkFramebuffer;
struct SpkColor;
struct ISparkNativeFactory;
struct ISpkString;
struct ISpkTopLevel;
struct ISpkWindowBase;
struct ISpkPopup;
struct ISpkWindow;
struct ISpkTopLevelEvents;
struct ISpkWindowBaseEvents;
struct ISpkWindowEvents;
struct ISpkTextInputMethodClient;
struct ISpkTextInputMethod;
struct ISpkMacOptions;
struct ISpkActionCallback;
struct ISpkPlatformThreadingInterfaceEvents;
struct ISpkLoopCancellation;
struct ISpkPlatformThreadingInterface;
struct ISpkSystemDialogEvents;
struct ISpkStorageProvider;
struct ISpkFilePickerFileTypes;
struct ISpkScreenEvents;
struct ISpkScreens;
struct ISpkClipboard;
struct ISpkClipboardDataSource;
struct ISpkClipboardDataItem;
struct ISpkClipboardDataValue;
struct ISpkCursor;
struct ISpkCursorFactory;
struct ISpkSoftwareRenderTarget;
struct ISpkGlDisplay;
struct ISpkGlContext;
struct ISpkGlSurfaceRenderTarget;
struct ISpkGlSurfaceRenderingSession;
struct ISpkMetalDisplay;
struct ISpkMetalDevice;
struct ISpkMetalRenderTarget;
struct ISpkMTLSharedEvent;
struct ISpkMetalTexture;
struct ISpkNativeObjectsMemoryManagement;
struct ISpkMetalRenderingSession;
struct ISpkTrayIcon;
struct ISpkMenu;
struct ISpkPredicateCallback;
struct ISpkMenuItem;
struct ISpkMenuEvents;
struct ISpkStringArray;
struct ISpkDndResultCallback;
struct ISpkGCHandleDeallocatorCallback;
struct ISpkDispatcher;
struct ISpkNativeControlHost;
struct ISpkNativeControlHostTopLevelAttachment;
struct ISpkApplicationEvents;
struct ISpkApplicationCommands;
struct ISpkAutomationPeer;
struct ISpkAutomationPeerArray;
struct ISpkAutomationNode;
struct ISpkPlatformSettings;
struct ISpkPlatformBehaviorInhibition;
struct ISpkPlatformRenderTimer;
enum SpkKey
{
    SpkKeyNone = 0,
    SpkKeyCancel = 1,
    SpkKeyBack = 2,
    SpkKeyTab = 3,
    SpkKeyLineFeed = 4,
    SpkKeyClear = 5,
    SpkKeyReturn = 6,
    SpkKeyEnter = 6,
    SpkKeyPause = 7,
    SpkKeyCapsLock = 8,
    SpkKeyCapital = 8,
    SpkKeyHangulMode = 9,
    SpkKeyKanaMode = 9,
    SpkKeyJunjaMode = 10,
    SpkKeyFinalMode = 11,
    SpkKeyKanjiMode = 12,
    SpkKeyHanjaMode = 12,
    SpkKeyEscape = 13,
    SpkKeyImeConvert = 14,
    SpkKeyImeNonConvert = 15,
    SpkKeyImeAccept = 16,
    SpkKeyImeModeChange = 17,
    SpkKeySpace = 18,
    SpkKeyPageUp = 19,
    SpkKeyPrior = 19,
    SpkKeyPageDown = 20,
    SpkKeyNext = 20,
    SpkKeyEnd = 21,
    SpkKeyHome = 22,
    SpkKeyLeft = 23,
    SpkKeyUp = 24,
    SpkKeyRight = 25,
    SpkKeyDown = 26,
    SpkKeySelect = 27,
    SpkKeyPrint = 28,
    SpkKeyExecute = 29,
    SpkKeySnapshot = 30,
    SpkKeyPrintScreen = 30,
    SpkKeyInsert = 31,
    SpkKeyDelete = 32,
    SpkKeyHelp = 33,
    SpkKeyD0 = 34,
    SpkKeyD1 = 35,
    SpkKeyD2 = 36,
    SpkKeyD3 = 37,
    SpkKeyD4 = 38,
    SpkKeyD5 = 39,
    SpkKeyD6 = 40,
    SpkKeyD7 = 41,
    SpkKeyD8 = 42,
    SpkKeyD9 = 43,
    SpkKeyA = 44,
    SpkKeyB = 45,
    SpkKeyC = 46,
    SpkKeyD = 47,
    SpkKeyE = 48,
    SpkKeyF = 49,
    SpkKeyG = 50,
    SpkKeyH = 51,
    SpkKeyI = 52,
    SpkKeyJ = 53,
    SpkKeyK = 54,
    SpkKeyL = 55,
    SpkKeyM = 56,
    SpkKeyN = 57,
    SpkKeyO = 58,
    SpkKeyP = 59,
    SpkKeyQ = 60,
    SpkKeyR = 61,
    SpkKeyS = 62,
    SpkKeyT = 63,
    SpkKeyU = 64,
    SpkKeyV = 65,
    SpkKeyW = 66,
    SpkKeyX = 67,
    SpkKeyY = 68,
    SpkKeyZ = 69,
    SpkKeyLWin = 70,
    SpkKeyRWin = 71,
    SpkKeyApps = 72,
    SpkKeySleep = 73,
    SpkKeyNumPad0 = 74,
    SpkKeyNumPad1 = 75,
    SpkKeyNumPad2 = 76,
    SpkKeyNumPad3 = 77,
    SpkKeyNumPad4 = 78,
    SpkKeyNumPad5 = 79,
    SpkKeyNumPad6 = 80,
    SpkKeyNumPad7 = 81,
    SpkKeyNumPad8 = 82,
    SpkKeyNumPad9 = 83,
    SpkKeyMultiply = 84,
    SpkKeyAdd = 85,
    SpkKeySeparator = 86,
    SpkKeySubtract = 87,
    SpkKeyDecimal = 88,
    SpkKeyDivide = 89,
    SpkKeyF1 = 90,
    SpkKeyF2 = 91,
    SpkKeyF3 = 92,
    SpkKeyF4 = 93,
    SpkKeyF5 = 94,
    SpkKeyF6 = 95,
    SpkKeyF7 = 96,
    SpkKeyF8 = 97,
    SpkKeyF9 = 98,
    SpkKeyF10 = 99,
    SpkKeyF11 = 100,
    SpkKeyF12 = 101,
    SpkKeyF13 = 102,
    SpkKeyF14 = 103,
    SpkKeyF15 = 104,
    SpkKeyF16 = 105,
    SpkKeyF17 = 106,
    SpkKeyF18 = 107,
    SpkKeyF19 = 108,
    SpkKeyF20 = 109,
    SpkKeyF21 = 110,
    SpkKeyF22 = 111,
    SpkKeyF23 = 112,
    SpkKeyF24 = 113,
    SpkKeyNumLock = 114,
    SpkKeyScroll = 115,
    SpkKeyLeftShift = 116,
    SpkKeyRightShift = 117,
    SpkKeyLeftCtrl = 118,
    SpkKeyRightCtrl = 119,
    SpkKeyLeftAlt = 120,
    SpkKeyRightAlt = 121,
    SpkKeyBrowserBack = 122,
    SpkKeyBrowserForward = 123,
    SpkKeyBrowserRefresh = 124,
    SpkKeyBrowserStop = 125,
    SpkKeyBrowserSearch = 126,
    SpkKeyBrowserFavorites = 127,
    SpkKeyBrowserHome = 128,
    SpkKeyVolumeMute = 129,
    SpkKeyVolumeDown = 130,
    SpkKeyVolumeUp = 131,
    SpkKeyMediaNextTrack = 132,
    SpkKeyMediaPreviousTrack = 133,
    SpkKeyMediaStop = 134,
    SpkKeyMediaPlayPause = 135,
    SpkKeyLaunchMail = 136,
    SpkKeySelectMedia = 137,
    SpkKeyLaunchApplication1 = 138,
    SpkKeyLaunchApplication2 = 139,
    SpkKeyOemSemicolon = 140,
    SpkKeyOem1 = 140,
    SpkKeyOemPlus = 141,
    SpkKeyOemComma = 142,
    SpkKeyOemMinus = 143,
    SpkKeyOemPeriod = 144,
    SpkKeyOemQuestion = 145,
    SpkKeyOem2 = 145,
    SpkKeyOemTilde = 146,
    SpkKeyOem3 = 146,
    SpkKeyAbntC1 = 147,
    SpkKeyAbntC2 = 148,
    SpkKeyOemOpenBrackets = 149,
    SpkKeyOem4 = 149,
    SpkKeyOemPipe = 150,
    SpkKeyOem5 = 150,
    SpkKeyOemCloseBrackets = 151,
    SpkKeyOem6 = 151,
    SpkKeyOemQuotes = 152,
    SpkKeyOem7 = 152,
    SpkKeyOem8 = 153,
    SpkKeyOemBackslash = 154,
    SpkKeyOem102 = 154,
    SpkKeyImeProcessed = 155,
    SpkKeySystem = 156,
    SpkKeyOemAttn = 157,
    SpkKeyDbeAlphanumeric = 157,
    SpkKeyOemFinish = 158,
    SpkKeyDbeKatakana = 158,
    SpkKeyDbeHiragana = 159,
    SpkKeyOemCopy = 159,
    SpkKeyDbeSbcsChar = 160,
    SpkKeyOemAuto = 160,
    SpkKeyDbeDbcsChar = 161,
    SpkKeyOemEnlw = 161,
    SpkKeyOemBackTab = 162,
    SpkKeyDbeRoman = 162,
    SpkKeyDbeNoRoman = 163,
    SpkKeyAttn = 163,
    SpkKeyCrSel = 164,
    SpkKeyDbeEnterWordRegisterMode = 164,
    SpkKeyExSel = 165,
    SpkKeyDbeEnterImeConfigureMode = 165,
    SpkKeyEraseEof = 166,
    SpkKeyDbeFlushString = 166,
    SpkKeyPlay = 167,
    SpkKeyDbeCodeInput = 167,
    SpkKeyDbeNoCodeInput = 168,
    SpkKeyZoom = 168,
    SpkKeyNoName = 169,
    SpkKeyDbeDetermineString = 169,
    SpkKeyDbeEnterDialogConversionMode = 170,
    SpkKeyPa1 = 170,
    SpkKeyOemClear = 171,
    SpkKeyDeadCharProcessed = 172,
    SpkKeyFnLeftArrow = 10001,
    SpkKeyFnRightArrow = 10002,
    SpkKeyFnUpArrow = 10003,
    SpkKeyFnDownArrow = 10004,
};
enum SpkPhysicalKey
{
    SpkPhysicalKeyNone = 0,
    SpkPhysicalKeyBackquote = 1,
    SpkPhysicalKeyBackslash = 2,
    SpkPhysicalKeyBracketLeft = 3,
    SpkPhysicalKeyBracketRight = 4,
    SpkPhysicalKeyComma = 5,
    SpkPhysicalKeyDigit0 = 6,
    SpkPhysicalKeyDigit1 = 7,
    SpkPhysicalKeyDigit2 = 8,
    SpkPhysicalKeyDigit3 = 9,
    SpkPhysicalKeyDigit4 = 10,
    SpkPhysicalKeyDigit5 = 11,
    SpkPhysicalKeyDigit6 = 12,
    SpkPhysicalKeyDigit7 = 13,
    SpkPhysicalKeyDigit8 = 14,
    SpkPhysicalKeyDigit9 = 15,
    SpkPhysicalKeyEqual = 16,
    SpkPhysicalKeyIntlBackslash = 17,
    SpkPhysicalKeyIntlRo = 18,
    SpkPhysicalKeyIntlYen = 19,
    SpkPhysicalKeyA = 20,
    SpkPhysicalKeyB = 21,
    SpkPhysicalKeyC = 22,
    SpkPhysicalKeyD = 23,
    SpkPhysicalKeyE = 24,
    SpkPhysicalKeyF = 25,
    SpkPhysicalKeyG = 26,
    SpkPhysicalKeyH = 27,
    SpkPhysicalKeyI = 28,
    SpkPhysicalKeyJ = 29,
    SpkPhysicalKeyK = 30,
    SpkPhysicalKeyL = 31,
    SpkPhysicalKeyM = 32,
    SpkPhysicalKeyN = 33,
    SpkPhysicalKeyO = 34,
    SpkPhysicalKeyP = 35,
    SpkPhysicalKeyQ = 36,
    SpkPhysicalKeyR = 37,
    SpkPhysicalKeyS = 38,
    SpkPhysicalKeyT = 39,
    SpkPhysicalKeyU = 40,
    SpkPhysicalKeyV = 41,
    SpkPhysicalKeyW = 42,
    SpkPhysicalKeyX = 43,
    SpkPhysicalKeyY = 44,
    SpkPhysicalKeyZ = 45,
    SpkPhysicalKeyMinus = 46,
    SpkPhysicalKeyPeriod = 47,
    SpkPhysicalKeyQuote = 48,
    SpkPhysicalKeySemicolon = 49,
    SpkPhysicalKeySlash = 50,
    SpkPhysicalKeyAltLeft = 51,
    SpkPhysicalKeyAltRight = 52,
    SpkPhysicalKeyBackspace = 53,
    SpkPhysicalKeyCapsLock = 54,
    SpkPhysicalKeyContextMenu = 55,
    SpkPhysicalKeyControlLeft = 56,
    SpkPhysicalKeyControlRight = 57,
    SpkPhysicalKeyEnter = 58,
    SpkPhysicalKeyMetaLeft = 59,
    SpkPhysicalKeyMetaRight = 60,
    SpkPhysicalKeyShiftLeft = 61,
    SpkPhysicalKeyShiftRight = 62,
    SpkPhysicalKeySpace = 63,
    SpkPhysicalKeyTab = 64,
    SpkPhysicalKeyConvert = 65,
    SpkPhysicalKeyKanaMode = 66,
    SpkPhysicalKeyLang1 = 67,
    SpkPhysicalKeyLang2 = 68,
    SpkPhysicalKeyLang3 = 69,
    SpkPhysicalKeyLang4 = 70,
    SpkPhysicalKeyLang5 = 71,
    SpkPhysicalKeyNonConvert = 72,
    SpkPhysicalKeyDelete = 73,
    SpkPhysicalKeyEnd = 74,
    SpkPhysicalKeyHelp = 75,
    SpkPhysicalKeyHome = 76,
    SpkPhysicalKeyInsert = 77,
    SpkPhysicalKeyPageDown = 78,
    SpkPhysicalKeyPageUp = 79,
    SpkPhysicalKeyArrowDown = 80,
    SpkPhysicalKeyArrowLeft = 81,
    SpkPhysicalKeyArrowRight = 82,
    SpkPhysicalKeyArrowUp = 83,
    SpkPhysicalKeyNumLock = 84,
    SpkPhysicalKeyNumPad0 = 85,
    SpkPhysicalKeyNumPad1 = 86,
    SpkPhysicalKeyNumPad2 = 87,
    SpkPhysicalKeyNumPad3 = 88,
    SpkPhysicalKeyNumPad4 = 89,
    SpkPhysicalKeyNumPad5 = 90,
    SpkPhysicalKeyNumPad6 = 91,
    SpkPhysicalKeyNumPad7 = 92,
    SpkPhysicalKeyNumPad8 = 93,
    SpkPhysicalKeyNumPad9 = 94,
    SpkPhysicalKeyNumPadAdd = 95,
    SpkPhysicalKeyNumPadClear = 96,
    SpkPhysicalKeyNumPadComma = 97,
    SpkPhysicalKeyNumPadDecimal = 98,
    SpkPhysicalKeyNumPadDivide = 99,
    SpkPhysicalKeyNumPadEnter = 100,
    SpkPhysicalKeyNumPadEqual = 101,
    SpkPhysicalKeyNumPadMultiply = 102,
    SpkPhysicalKeyNumPadParenLeft = 103,
    SpkPhysicalKeyNumPadParenRight = 104,
    SpkPhysicalKeyNumPadSubtract = 105,
    SpkPhysicalKeyEscape = 106,
    SpkPhysicalKeyF1 = 107,
    SpkPhysicalKeyF2 = 108,
    SpkPhysicalKeyF3 = 109,
    SpkPhysicalKeyF4 = 110,
    SpkPhysicalKeyF5 = 111,
    SpkPhysicalKeyF6 = 112,
    SpkPhysicalKeyF7 = 113,
    SpkPhysicalKeyF8 = 114,
    SpkPhysicalKeyF9 = 115,
    SpkPhysicalKeyF10 = 116,
    SpkPhysicalKeyF11 = 117,
    SpkPhysicalKeyF12 = 118,
    SpkPhysicalKeyF13 = 119,
    SpkPhysicalKeyF14 = 120,
    SpkPhysicalKeyF15 = 121,
    SpkPhysicalKeyF16 = 122,
    SpkPhysicalKeyF17 = 123,
    SpkPhysicalKeyF18 = 124,
    SpkPhysicalKeyF19 = 125,
    SpkPhysicalKeyF20 = 126,
    SpkPhysicalKeyF21 = 127,
    SpkPhysicalKeyF22 = 128,
    SpkPhysicalKeyF23 = 129,
    SpkPhysicalKeyF24 = 130,
    SpkPhysicalKeyPrintScreen = 131,
    SpkPhysicalKeyScrollLock = 132,
    SpkPhysicalKeyPause = 133,
    SpkPhysicalKeyBrowserBack = 134,
    SpkPhysicalKeyBrowserFavorites = 135,
    SpkPhysicalKeyBrowserForward = 136,
    SpkPhysicalKeyBrowserHome = 137,
    SpkPhysicalKeyBrowserRefresh = 138,
    SpkPhysicalKeyBrowserSearch = 139,
    SpkPhysicalKeyBrowserStop = 140,
    SpkPhysicalKeyEject = 141,
    SpkPhysicalKeyLaunchApp1 = 142,
    SpkPhysicalKeyLaunchApp2 = 143,
    SpkPhysicalKeyLaunchMail = 144,
    SpkPhysicalKeyMediaPlayPause = 145,
    SpkPhysicalKeyMediaSelect = 146,
    SpkPhysicalKeyMediaStop = 147,
    SpkPhysicalKeyMediaTrackNext = 148,
    SpkPhysicalKeyMediaTrackPrevious = 149,
    SpkPhysicalKeyPower = 150,
    SpkPhysicalKeySleep = 151,
    SpkPhysicalKeyAudioVolumeDown = 152,
    SpkPhysicalKeyAudioVolumeMute = 153,
    SpkPhysicalKeyAudioVolumeUp = 154,
    SpkPhysicalKeyWakeUp = 155,
    SpkPhysicalKeyAgain = 156,
    SpkPhysicalKeyCopy = 157,
    SpkPhysicalKeyCut = 158,
    SpkPhysicalKeyFind = 159,
    SpkPhysicalKeyOpen = 160,
    SpkPhysicalKeyPaste = 161,
    SpkPhysicalKeyProps = 162,
    SpkPhysicalKeySelect = 163,
    SpkPhysicalKeyUndo = 164,
};
enum SystemDecorations
{
    SystemDecorationsNone = 0,
    SystemDecorationsBorderOnly = 1,
    SystemDecorationsFull = 2,
};
enum SpkAutomationProperty
{
    AutomationPeer_AutomationId,
    AutomationPeer_BoundingRectangle,
    AutomationPeer_ClassName,
    AutomationPeer_Name,
    RangeValueProvider_Value,
    ValueProvider_Value,
    ToggleProvider_ToggleState,
    ExpandCollapseProvider_ExpandCollapseState,
    SelectionItemProvider_IsSelected,
    SelectionProvider_Selection,
};
enum SpkScreenOrientation
{
    UnknownOrientation,
    Landscape,
    Portrait,
    LandscapeFlipped,
    PortraitFlipped,
};
enum SpkPixelFormat
{
    kSpkRgb565,
    kSpkRgba8888,
    kSpkBgra8888,
};
enum SpkRawMouseEventType
{
    LeaveWindow,
    LeftButtonDown,
    LeftButtonUp,
    RightButtonDown,
    RightButtonUp,
    MiddleButtonDown,
    MiddleButtonUp,
    XButton1Down,
    XButton1Up,
    XButton2Down,
    XButton2Up,
    Move,
    Wheel,
    NonClientLeftButtonDown,
    TouchBegin,
    TouchUpdate,
    TouchEnd,
    TouchCancel,
    Magnify,
    Rotate,
    Swipe,
};
enum SpkRawKeyEventType
{
    KeyDown,
    KeyUp,
};
enum SpkInputModifiers
{
    SpkInputModifiersNone = 0,
    Alt = 1,
    Control = 2,
    Shift = 4,
    Windows = 8,
    LeftMouseButton = 16,
    RightMouseButton = 32,
    MiddleMouseButton = 64,
    XButton1MouseButton = 128,
    XButton2MouseButton = 256,
};
enum class SpkDragDropEffects
{
    None = 0,
    Copy = 1,
    Move = 2,
    Link = 4,
};
enum class SpkDragEventType
{
    Enter,
    Over,
    Leave,
    Drop,
};
enum SpkWindowState
{
    Normal,
    Minimized,
    Maximized,
    FullScreen,
};
enum SpkStandardCursorType
{
    CursorArrow,
    CursorIbeam,
    CursorWait,
    CursorCross,
    CursorUpArrow,
    CursorSizeWestEast,
    CursorSizeNorthSouth,
    CursorSizeAll,
    CursorNo,
    CursorHand,
    CursorAppStarting,
    CursorHelp,
    CursorTopSide,
    CursorBottomSize,
    CursorLeftSide,
    CursorRightSide,
    CursorTopLeftCorner,
    CursorTopRightCorner,
    CursorBottomLeftCorner,
    CursorBottomRightCorner,
    CursorDragMove,
    CursorDragCopy,
    CursorDragLink,
    CursorNone,
};
enum SpkWindowEdge
{
    WindowEdgeNorthWest,
    WindowEdgeNorth,
    WindowEdgeNorthEast,
    WindowEdgeWest,
    WindowEdgeEast,
    WindowEdgeSouthWest,
    WindowEdgeSouth,
    WindowEdgeSouthEast,
};
enum SpkMenuItemToggleType
{
    None,
    CheckMark,
    Radio,
};
enum SpkPlatformResizeReason
{
    ResizeUnspecified,
    ResizeUser,
    ResizeApplication,
    ResizeLayout,
    ResizeDpiChange,
};
enum SpkAutomationControlType
{
    AutomationNone,
    AutomationButton,
    AutomationCalendar,
    AutomationCheckBox,
    AutomationComboBox,
    AutomationComboBoxItem,
    AutomationEdit,
    AutomationHyperlink,
    AutomationImage,
    AutomationListItem,
    AutomationList,
    AutomationMenu,
    AutomationMenuBar,
    AutomationMenuItem,
    AutomationProgressBar,
    AutomationRadioButton,
    AutomationScrollBar,
    AutomationSlider,
    AutomationSpinner,
    AutomationStatusBar,
    AutomationTab,
    AutomationTabItem,
    AutomationText,
    AutomationToolBar,
    AutomationToolTip,
    AutomationTree,
    AutomationTreeItem,
    AutomationCustom,
    AutomationGroup,
    AutomationThumb,
    AutomationDataGrid,
    AutomationDataItem,
    AutomationDocument,
    AutomationSplitButton,
    AutomationWindow,
    AutomationPane,
    AutomationHeader,
    AutomationHeaderItem,
    AutomationTable,
    AutomationTitleBar,
    AutomationSeparator,
    AutomationExpander,
};
enum SpkLandmarkType
{
    LandmarkNone = -1,
    LandmarkBanner,
    LandmarkComplementary,
    LandmarkContentInfo,
    LandmarkRegion,
    LandmarkForm,
    LandmarkMain,
    LandmarkNavigation,
    LandmarkSearch,
};
enum SpkWindowTransparencyMode
{
    Opaque,
    Transparent,
    Blur,
};
enum SpkPlatformThemeVariant
{
    Light,
    Dark,
    HighContrastLight,
    HighContrastDark,
};
enum SpkPointerDeviceType
{
    Mouse,
    Pen,
};
enum SpkLiveSetting
{
    LiveSettingOff,
    LiveSettingPolite,
    LiveSettingAssertive,
};
struct SpkSize
{
    double Width;
    double Height;
};
struct SpkPixelSize
{
    int Width;
    int Height;
};
struct SpkRect
{
    double X;
    double Y;
    double Width;
    double Height;
};
struct SpkVector
{
    double X;
    double Y;
};
struct SpkPoint
{
    double X;
    double Y;
};
struct SpkScreen
{
    SpkRect Bounds;
    SpkRect WorkingArea;
    float Scaling;
    bool IsPrimary;
    SpkScreenOrientation Orientation;
};
struct SpkFramebuffer
{
    void* Data;
    int Width;
    int Height;
    int Stride;
    SpkVector Dpi;
    SpkPixelFormat PixelFormat;
};
struct SpkColor
{
    unsigned char Alpha;
    unsigned char Red;
    unsigned char Green;
    unsigned char Blue;
};
COMINTERFACE(ISparkNativeFactory, 809c652e, 7396, 11d2, 97, 71, 00, a0, c9, b4, d5, 0c) : IUnknown
{
    virtual HRESULT Initialize (
        ISpkGCHandleDeallocatorCallback* deallocator, 
        ISpkApplicationEvents* appCb, 
        ISpkDispatcher* dispatcher
    ) = 0;
    virtual ISpkMacOptions* GetMacOptions () = 0;
    virtual HRESULT CreateTopLevel (
        ISpkTopLevelEvents* cb, 
        ISpkTopLevel** ppv
    ) = 0;
    virtual HRESULT CreateWindow (
        ISpkWindowEvents* cb, 
        ISpkWindow** ppv
    ) = 0;
    virtual HRESULT CreatePopup (
        ISpkWindowEvents* cb, 
        ISpkPopup** ppv
    ) = 0;
    virtual HRESULT CreatePlatformThreadingInterface (
        ISpkPlatformThreadingInterface** ppv
    ) = 0;
    virtual HRESULT CreateStorageProvider (
        ISpkStorageProvider** ppv
    ) = 0;
    virtual HRESULT CreateScreens (
        ISpkScreenEvents* cb, 
        ISpkScreens** ppv
    ) = 0;
    virtual HRESULT CreateClipboard (
        ISpkClipboard** ppv
    ) = 0;
    virtual HRESULT CreateCursorFactory (
        ISpkCursorFactory** ppv
    ) = 0;
    virtual HRESULT ObtainGlDisplay (
        ISpkGlDisplay** ppv
    ) = 0;
    virtual HRESULT ObtainMetalDisplay (
        ISpkMetalDisplay** ppv
    ) = 0;
    virtual HRESULT SetAppMenu (
        ISpkMenu* menu
    ) = 0;
    virtual HRESULT SetServicesMenu (
        ISpkMenu* menu
    ) = 0;
    virtual HRESULT CreateMenu (
        ISpkMenuEvents* cb, 
        ISpkMenu** ppv
    ) = 0;
    virtual HRESULT CreateMenuItem (
        ISpkMenuItem** ppv
    ) = 0;
    virtual HRESULT CreateMenuItemSeparator (
        ISpkMenuItem** ppv
    ) = 0;
    virtual HRESULT CreateTrayIcon (
        ISpkTrayIcon** ppv
    ) = 0;
    virtual HRESULT CreateApplicationCommands (
        ISpkApplicationCommands** ppv
    ) = 0;
    virtual HRESULT CreatePlatformSettings (
        ISpkPlatformSettings** ppv
    ) = 0;
    virtual HRESULT CreatePlatformBehaviorInhibition (
        ISpkPlatformBehaviorInhibition** ppv
    ) = 0;
    virtual HRESULT CreatePlatformRenderTimer (
        ISpkPlatformRenderTimer** ppv
    ) = 0;
    virtual HRESULT ImportMTLSharedEvent (
        void* idMtlSharedEvent, 
        ISpkMTLSharedEvent** ppv
    ) = 0;
    virtual HRESULT CreateMemoryManagementHelper (
        ISpkNativeObjectsMemoryManagement** ppv
    ) = 0;
    virtual HRESULT SetDockMenu (
        ISpkMenu* menu
    ) = 0;
};
COMINTERFACE(ISpkString, 233e094f, 9b9f, 44a3, 9a, 6e, 69, 48, bb, dd, 9f, b1) : IUnknown
{
    virtual HRESULT Pointer (
        void** retOut
    ) = 0;
    virtual HRESULT Length (
        int* ret
    ) = 0;
};
COMINTERFACE(ISpkTopLevel, e8cccd3e, e6dc, 430a, a0, b9, 2c, e7, d7, 92, 2d, e6) : IUnknown
{
    virtual HRESULT GetClientSize (
        SpkSize* ret
    ) = 0;
    virtual HRESULT GetScaling (
        double* ret
    ) = 0;
    virtual HRESULT Invalidate () = 0;
    virtual HRESULT PointToClient (
        SpkPoint point, 
        SpkPoint* ret
    ) = 0;
    virtual HRESULT PointToScreen (
        SpkPoint point, 
        SpkPoint* ret
    ) = 0;
    virtual HRESULT SetCursor (
        ISpkCursor* cursor
    ) = 0;
    virtual HRESULT CreateGlRenderTarget (
        ISpkGlContext* context, 
        ISpkGlSurfaceRenderTarget** ret
    ) = 0;
    virtual HRESULT CreateSoftwareRenderTarget (
        ISpkSoftwareRenderTarget** ret
    ) = 0;
    virtual HRESULT CreateMetalRenderTarget (
        ISpkMetalDevice* device, 
        ISpkMetalRenderTarget** ret
    ) = 0;
    virtual HRESULT ObtainNSViewHandle (
        void** retOut
    ) = 0;
    virtual HRESULT ObtainNSViewHandleRetained (
        void** retOut
    ) = 0;
    virtual HRESULT CreateNativeControlHost (
        ISpkNativeControlHost** retOut
    ) = 0;
    virtual HRESULT GetInputMethod (
        ISpkTextInputMethod** ppv
    ) = 0;
    virtual HRESULT SetTransparencyMode (
        SpkWindowTransparencyMode mode
    ) = 0;
    virtual HRESULT GetCurrentDisplayId (
        unsigned int* ret
    ) = 0;
    virtual HRESULT BeginDragAndDropOperation (
        SpkDragDropEffects effects, 
        SpkPoint point, 
        ISpkClipboardDataSource* source, 
        ISpkDndResultCallback* callback, 
        void* sourceHandle
    ) = 0;
};
COMINTERFACE(ISpkWindowBase, e5aca675, 02b7, 4129, aa, 79, d6, e4, 17, 21, 0b, da) : virtual ISpkTopLevel
{
    virtual HRESULT GetFrameSize (
        SpkSize* result
    ) = 0;
    virtual HRESULT SetFrameThemeVariant (
        SpkPlatformThemeVariant mode
    ) = 0;
    virtual HRESULT SetParent (
        ISpkWindowBase* parent
    ) = 0;
    virtual HRESULT Show (
        bool activate, 
        bool isDialog
    ) = 0;
    virtual HRESULT Hide () = 0;
    virtual HRESULT Close () = 0;
    virtual HRESULT Activate () = 0;
    virtual HRESULT SetMinMaxSize (
        SpkSize minSize, 
        SpkSize maxSize
    ) = 0;
    virtual HRESULT Resize (
        double width, 
        double height, 
        SpkPlatformResizeReason reason
    ) = 0;
    virtual HRESULT BeginMoveDrag () = 0;
    virtual HRESULT BeginResizeDrag (
        SpkWindowEdge edge
    ) = 0;
    virtual HRESULT GetPosition (
        SpkPoint* ret
    ) = 0;
    virtual HRESULT SetPosition (
        SpkPoint point
    ) = 0;
    virtual HRESULT SetTopMost (
        bool value
    ) = 0;
    virtual HRESULT SetMainMenu (
        ISpkMenu* menu
    ) = 0;
    virtual HRESULT ObtainNSWindowHandle (
        void** retOut
    ) = 0;
    virtual HRESULT ObtainNSWindowHandleRetained (
        void** retOut
    ) = 0;
};
COMINTERFACE(ISpkPopup, 83e588f3, 6981, 4e48, 9e, a0, e1, e5, 69, f7, 9a, 91) : virtual ISpkWindowBase
{
};
COMINTERFACE(ISpkWindow, cab661de, 49d6, 4ead, b5, 9c, ea, c9, b2, b6, c2, 8d) : virtual ISpkWindowBase
{
    virtual HRESULT SetEnabled (
        bool enable
    ) = 0;
    virtual HRESULT SetCanResize (
        bool value
    ) = 0;
    virtual HRESULT SetCanMinimize (
        bool value
    ) = 0;
    virtual HRESULT SetCanMaximize (
        bool value
    ) = 0;
    virtual HRESULT SetDecorations (
        SystemDecorations value
    ) = 0;
    virtual HRESULT SetTitle (
        char* utf8Title
    ) = 0;
    virtual HRESULT SetTitleBarColor (
        SpkColor color
    ) = 0;
    virtual HRESULT SetWindowState (
        SpkWindowState state
    ) = 0;
    virtual HRESULT GetWindowState (
        SpkWindowState* ret
    ) = 0;
    virtual HRESULT TakeFocusFromChildren () = 0;
    virtual HRESULT SetExtendClientArea (
        bool enable
    ) = 0;
    virtual HRESULT GetExtendTitleBarHeight (
        double* ret
    ) = 0;
    virtual HRESULT SetExtendTitleBarHeight (
        double value
    ) = 0;
    virtual HRESULT GetWindowZOrder (
        long* ret
    ) = 0;
};
COMINTERFACE(ISpkTopLevelEvents, fda9c1b3, 69e0, 43d7, 94, 59, 8c, c9, 7c, b4, 1f, 6a) : IUnknown
{
    virtual void Closed () = 0;
    virtual HRESULT Paint () = 0;
    virtual void Resized (
        const SpkSize& size, 
        SpkPlatformResizeReason reason
    ) = 0;
    virtual void RawMouseEvent (
        SpkRawMouseEventType type, 
        SpkPointerDeviceType deviceType, 
        u_int64_t timeStamp, 
        SpkInputModifiers modifiers, 
        SpkPoint point, 
        SpkVector delta, 
        float pressure, 
        float xTilt, 
        float yTilt
    ) = 0;
    virtual bool RawKeyEvent (
        SpkRawKeyEventType type, 
        u_int64_t timeStamp, 
        SpkInputModifiers modifiers, 
        SpkKey key, 
        SpkPhysicalKey physicalKey, 
        const char* keySymbol
    ) = 0;
    virtual bool RawTextInputEvent (
        u_int64_t timeStamp, 
        const char* text
    ) = 0;
    virtual void ScalingChanged (
        double scaling
    ) = 0;
    virtual void RunRenderPriorityJobs () = 0;
    virtual void LostFocus () = 0;
    virtual ISpkAutomationPeer* GetAutomationPeer () = 0;
    virtual SpkDragDropEffects DragEvent (
        SpkDragEventType type, 
        SpkPoint position, 
        SpkInputModifiers modifiers, 
        SpkDragDropEffects effects, 
        ISpkClipboard* clipboard, 
        void* dataTransferHandle
    ) = 0;
};
COMINTERFACE(ISpkWindowBaseEvents, 939b6599, 40a8, 4710, a4, c8, 5d, 72, d8, f1, 74, fb) : ISpkTopLevelEvents
{
    virtual void Activated () = 0;
    virtual void Deactivated () = 0;
    virtual void PositionChanged (
        SpkPoint position
    ) = 0;
};
COMINTERFACE(ISpkWindowEvents, 1ae178ee, 1fcc, 447f, b6, dd, b7, bb, 72, 7f, 93, 4c) : ISpkWindowBaseEvents
{
    virtual bool Closing () = 0;
    virtual void WindowStateChanged (
        SpkWindowState state
    ) = 0;
    virtual void GotInputWhenDisabled () = 0;
};
COMINTERFACE(ISpkTextInputMethodClient, f2079145, a2d9, 42b8, a8, 5e, 27, 32, e3, c2, b0, 55) : IUnknown
{
    virtual void SetPreeditText (
        char* preeditText
    ) = 0;
    virtual void SelectInSurroundingText (
        int start, 
        int length
    ) = 0;
};
COMINTERFACE(ISpkTextInputMethod, 1382a29f, e260, 4c7a, b8, 3f, c9, 9f, c7, 2e, 27, c2) : IUnknown
{
    virtual HRESULT SetClient (
        ISpkTextInputMethodClient* client
    ) = 0;
    virtual void Reset () = 0;
    virtual void SetCursorRect (
        SpkRect rect
    ) = 0;
    virtual void SetSurroundingText (
        char* text, 
        int anchorOffset, 
        int cursorOffset
    ) = 0;
};
COMINTERFACE(ISpkMacOptions, e34ae0f8, 18b4, 48a3, b0, 9d, 2e, 6b, 19, a3, cf, 5e) : IUnknown
{
    virtual HRESULT SetShowInDock (
        int show
    ) = 0;
    virtual HRESULT SetApplicationTitle (
        char* utf8string
    ) = 0;
    virtual HRESULT SetDisableSetProcessName (
        int disable
    ) = 0;
    virtual HRESULT SetDisableAppDelegate (
        int disable
    ) = 0;
};
COMINTERFACE(ISpkActionCallback, 04c1b049, 1f43, 418a, 91, 59, ca, e6, 27, ec, 13, 67) : IUnknown
{
    virtual void Run () = 0;
};
COMINTERFACE(ISpkPlatformThreadingInterfaceEvents, 6df4d2db, 0b80, 4f59, ad, 88, 0b, aa, 5e, 21, eb, 14) : IUnknown
{
    virtual void Signaled () = 0;
    virtual void Timer () = 0;
    virtual void ReadyForBackgroundProcessing () = 0;
};
COMINTERFACE(ISpkLoopCancellation, 97330f88, c22b, 4a8e, a1, 30, 20, 15, 20, 09, 1b, 01) : IUnknown
{
    virtual void Cancel () = 0;
};
COMINTERFACE(ISpkPlatformThreadingInterface, fbc06f3d, 7860, 42df, 83, fd, 53, c4, b0, 2d, d9, c3) : IUnknown
{
    virtual bool GetCurrentThreadIsLoopThread () = 0;
    virtual void SetEvents (
        ISpkPlatformThreadingInterfaceEvents* cb
    ) = 0;
    virtual ISpkLoopCancellation* CreateLoopCancellation () = 0;
    virtual void RunLoop (
        ISpkLoopCancellation* cancel
    ) = 0;
    virtual void Signal () = 0;
    virtual void UpdateTimer (
        int ms
    ) = 0;
    virtual void RequestBackgroundProcessing () = 0;
};
COMINTERFACE(ISpkSystemDialogEvents, 6c621a6e, e4c1, 4ae3, 97, 49, 83, ee, ef, fa, 09, b6) : IUnknown
{
    virtual void OnCompleted (
        ISpkStringArray* array
    ) = 0;
    virtual void OnCompletedWithFilter (
        ISpkStringArray* array, 
        int selectedFilterIndex
    ) = 0;
};
COMINTERFACE(ISpkStorageProvider, 4d7a47db, a944, 4061, ab, e7, 62, cb, 6a, a0, ff, d5) : IUnknown
{
    virtual void SelectFolderDialog (
        ISpkTopLevel* parentTopLevel, 
        ISpkSystemDialogEvents* events, 
        bool allowMultiple, 
        const char* title, 
        const char* initialPath
    ) = 0;
    virtual void OpenFileDialog (
        ISpkTopLevel* parentTopLevel, 
        ISpkSystemDialogEvents* events, 
        bool allowMultiple, 
        const char* title, 
        const char* initialDirectory, 
        const char* initialFile, 
        ISpkFilePickerFileTypes* filters
    ) = 0;
    virtual void SaveFileDialog (
        ISpkTopLevel* parentTopLevel, 
        ISpkSystemDialogEvents* events, 
        const char* title, 
        const char* initialDirectory, 
        const char* initialFile, 
        ISpkFilePickerFileTypes* filters
    ) = 0;
    virtual HRESULT SaveBookmarkToBytes (
        ISpkString* fileUri, 
        void** err, 
        ISpkString** ppv
    ) = 0;
    virtual HRESULT ReadBookmarkFromBytes (
        void* ptr, 
        int len, 
        ISpkString** ppv
    ) = 0;
    virtual void ReleaseBookmark (
        ISpkString* fileUri
    ) = 0;
    virtual bool OpenSecurityScope (
        ISpkString* fileUri
    ) = 0;
    virtual void CloseSecurityScope (
        ISpkString* fileUri
    ) = 0;
    virtual HRESULT TryResolveFileReferenceUri (
        ISpkString* fileUri, 
        ISpkString** ret
    ) = 0;
};
COMINTERFACE(ISpkFilePickerFileTypes, 4d7ab7db, a111, 406f, ab, eb, 11, cb, 6a, a0, 33, d5) : IUnknown
{
    virtual int GetCount () = 0;
    virtual bool IsDefaultType (
        int index
    ) = 0;
    virtual bool IsAnyType (
        int index
    ) = 0;
    virtual ISpkString* GetName (
        int index
    ) = 0;
    virtual HRESULT GetPatterns (
        int index, 
        ISpkStringArray** ppv
    ) = 0;
    virtual HRESULT GetExtensions (
        int index, 
        ISpkStringArray** ppv
    ) = 0;
    virtual HRESULT GetMimeTypes (
        int index, 
        ISpkStringArray** ppv
    ) = 0;
    virtual HRESULT GetAppleUniformTypeIdentifiers (
        int index, 
        ISpkStringArray** ppv
    ) = 0;
};
COMINTERFACE(ISpkScreenEvents, 424b1bd4, a111, 4987, bf, d0, 9d, 64, 21, 54, b1, b3) : IUnknown
{
    virtual HRESULT OnChanged () = 0;
};
COMINTERFACE(ISpkScreens, 9a52bc7a, d8c7, 4230, 8d, 34, 70, 4a, 0b, 70, a9, 33) : IUnknown
{
    virtual HRESULT GetScreenIds (
        unsigned int* ptrFirstResult, 
        int* ret
    ) = 0;
    virtual HRESULT GetScreen (
        unsigned int screenId, 
        void** localizedName, 
        SpkScreen* ret
    ) = 0;
};
COMINTERFACE(ISpkClipboard, 792b1bd4, 76cc, 46ea, bf, d0, 9d, 64, 21, 54, b1, b3) : IUnknown
{
    virtual HRESULT GetFormats (
        int64_t changeCount, 
        ISpkStringArray** ret
    ) = 0;
    virtual HRESULT GetItemCount (
        int64_t changeCount, 
        int* ret
    ) = 0;
    virtual HRESULT GetItemFormats (
        int index, 
        int64_t changeCount, 
        ISpkStringArray** ret
    ) = 0;
    virtual HRESULT GetItemValueAsString (
        int index, 
        int64_t changeCount, 
        const char* format, 
        ISpkString** ret
    ) = 0;
    virtual HRESULT GetItemValueAsBytes (
        int index, 
        int64_t changeCount, 
        const char* format, 
        ISpkString** ret
    ) = 0;
    virtual HRESULT Clear (
        int64_t* ret
    ) = 0;
    virtual HRESULT GetChangeCount (
        int64_t* ret
    ) = 0;
    virtual HRESULT SetData (
        ISpkClipboardDataSource* dataSource
    ) = 0;
    virtual bool IsTextFormat (
        const char* format
    ) = 0;
};
COMINTERFACE(ISpkClipboardDataSource, 10b39f02, efcb, 428b, be, e5, a0, b0, 12, c1, fb, 7d) : IUnknown
{
    virtual int GetItemCount () = 0;
    virtual HRESULT GetItem (
        int index, 
        ISpkClipboardDataItem** ppv
    ) = 0;
};
COMINTERFACE(ISpkClipboardDataItem, e40f36d9, 69f4, 45fd, 9c, a2, 6e, 64, e8, 0f, eb, 6d) : IUnknown
{
    virtual HRESULT ProvideFormats (
        ISpkStringArray** ppv
    ) = 0;
    virtual HRESULT GetValue (
        const char* format, 
        ISpkClipboardDataValue** ppv
    ) = 0;
};
COMINTERFACE(ISpkClipboardDataValue, e97f24f6, 1c84, 4d95, 8f, fe, 5b, 2c, 72, e0, 16, ed) : IUnknown
{
    virtual bool IsString () = 0;
    virtual ISpkString* AsString () = 0;
    virtual long GetByteLength () = 0;
    virtual void CopyBytesTo (
        void* buffer
    ) = 0;
};
COMINTERFACE(ISpkCursor, 3f998545, f027, 4d4d, bd, 2a, 1a, 80, 92, 6d, 98, 4e) : IUnknown
{
};
COMINTERFACE(ISpkCursorFactory, 51ecfb12, c427, 4757, a2, c9, 15, 96, bf, ce, 53, ef) : IUnknown
{
    virtual HRESULT GetCursor (
        SpkStandardCursorType cursorType, 
        ISpkCursor** retOut
    ) = 0;
    virtual HRESULT CreateCustomCursor (
        void* bitmapData, 
        size_t length, 
        SpkPixelSize hotPixel, 
        ISpkCursor** retOut
    ) = 0;
};
COMINTERFACE(ISpkSoftwareRenderTarget, 931062d2, 5bc8, 4062, 85, 88, 83, dd, 8d, eb, 99, c2) : IUnknown
{
    virtual HRESULT SetFrame (
        SpkFramebuffer* fb
    ) = 0;
};
COMINTERFACE(ISpkGlDisplay, 60452465, 8616, 40af, bc, 00, 04, 2e, 69, 82, 8c, e7) : IUnknown
{
    virtual HRESULT CreateContext (
        ISpkGlContext* share, 
        ISpkGlContext** ppv
    ) = 0;
    virtual void LegacyClearCurrentContext () = 0;
    virtual HRESULT WrapContext (
        void* native, 
        ISpkGlContext** ppv
    ) = 0;
    virtual void* GetProcAddress (
        char* proc
    ) = 0;
};
COMINTERFACE(ISpkGlContext, 78c5711e, 2a98, 40d2, ba, c4, 0c, c9, a4, 9d, c4, f3) : IUnknown
{
    virtual HRESULT MakeCurrent (
        IUnknown** ppv
    ) = 0;
    virtual HRESULT LegacyMakeCurrent () = 0;
    virtual int GetSampleCount () = 0;
    virtual int GetStencilSize () = 0;
    virtual void* GetNativeHandle () = 0;
    virtual int texImageIOSurface2D (
        int target, 
        int internal_format, 
        int width, 
        int height, 
        int format, 
        int type, 
        void* ioSurface, 
        int plane
    ) = 0;
    virtual bool GetIOKitRegistryId (
        uint64_t* value
    ) = 0;
};
COMINTERFACE(ISpkGlSurfaceRenderTarget, 931062d2, 5bc8, 4062, 85, 88, 83, dd, 8d, eb, 99, c2) : IUnknown
{
    virtual HRESULT BeginDrawing (
        ISpkGlSurfaceRenderingSession** ret
    ) = 0;
};
COMINTERFACE(ISpkGlSurfaceRenderingSession, e625b406, f04c, 484e, 94, 6a, 4a, bd, 2c, 60, 15, ad) : IUnknown
{
    virtual HRESULT GetPixelSize (
        SpkPixelSize* ret
    ) = 0;
    virtual HRESULT GetScaling (
        double* ret
    ) = 0;
};
COMINTERFACE(ISpkMetalDisplay, da291767, 4db3, 4598, 89, 3d, 09, ec, aa, 23, 89, 3f) : IUnknown
{
    virtual HRESULT CreateDevice (
        ISpkMetalDevice** ret
    ) = 0;
};
COMINTERFACE(ISpkMetalDevice, 969fa914, b74a, 4c9f, 87, 25, 51, 60, dc, 63, 57, 9e) : IUnknown
{
    virtual void* GetDevice () = 0;
    virtual void* GetQueue () = 0;
    virtual bool GetIOKitRegistryId (
        uint64_t* value
    ) = 0;
    virtual HRESULT ImportIOSurface (
        void* handle, 
        SpkPixelFormat pixelFormat, 
        ISpkMetalTexture** ppv
    ) = 0;
    virtual HRESULT ImportSharedEvent (
        void* mtlSharedEventInstance, 
        ISpkMTLSharedEvent** ppv
    ) = 0;
    virtual HRESULT SubmitWait (
        ISpkMTLSharedEvent* ev, 
        uint64_t value
    ) = 0;
    virtual HRESULT SubmitSignal (
        ISpkMTLSharedEvent* ev, 
        uint64_t value
    ) = 0;
};
COMINTERFACE(ISpkMetalRenderTarget, f1306b71, eca0, 426e, 87, 00, 10, 51, 92, 69, 3b, 1a) : IUnknown
{
    virtual HRESULT BeginDrawing (
        ISpkMetalRenderingSession** ret
    ) = 0;
};
COMINTERFACE(ISpkMTLSharedEvent, a1f4fcde, 9152, 48bd, bf, 8a, b1, b6, 51, 13, 4a, 69) : IUnknown
{
    virtual void* GetNativeHandle () = 0;
    virtual bool Wait (
        uint64_t value, 
        uint64_t timeoutMS
    ) = 0;
    virtual void SetSignaledValue (
        uint64_t value
    ) = 0;
    virtual uint64_t GetSignaledValue () = 0;
};
COMINTERFACE(ISpkMetalTexture, 722aad20, a87b, 4ce5, b5, 0f, f0, 5c, fa, 4c, da, 39) : IUnknown
{
    virtual void* GetNativeHandle () = 0;
    virtual int GetWidth () = 0;
    virtual int GetHeight () = 0;
    virtual int GetSampleCount () = 0;
};
COMINTERFACE(ISpkNativeObjectsMemoryManagement, 74027aa2, 5262, 45a5, a7, 4a, 5a, 53, 37, 3d, cc, 17) : IUnknown
{
    virtual void RetainNSObject (
        void* obj
    ) = 0;
    virtual void ReleaseNSObject (
        void* obj
    ) = 0;
    virtual uint64_t GetRetainCountForNSObject (
        void* obj
    ) = 0;
    virtual void RetainCFObject (
        void* obj
    ) = 0;
    virtual void ReleaseCFObject (
        void* obj
    ) = 0;
    virtual int64_t GetRetainCountForCFObject (
        void* obj
    ) = 0;
};
COMINTERFACE(ISpkMetalRenderingSession, e625b406, f04c, 484e, 94, 6a, 4a, bd, 2c, 60, 15, ad) : IUnknown
{
    virtual HRESULT GetPixelSize (
        SpkPixelSize* ret
    ) = 0;
    virtual double GetScaling () = 0;
    virtual void* GetTexture () = 0;
};
COMINTERFACE(ISpkTrayIcon, 60992d19, 38f0, 4141, a0, a9, 76, ac, 30, 38, 01, f3) : IUnknown
{
    virtual HRESULT SetIcon (
        void* data, 
        size_t length
    ) = 0;
    virtual HRESULT SetMenu (
        ISpkMenu* menu
    ) = 0;
    virtual HRESULT SetIsVisible (
        bool isVisible
    ) = 0;
    virtual HRESULT SetToolTipText (
        char* text
    ) = 0;
    virtual HRESULT SetIsTemplateIcon (
        bool text
    ) = 0;
};
COMINTERFACE(ISpkMenu, a7724dc1, cf6b, 4fa8, 9d, 23, 22, 8b, f2, 59, 3e, dc) : IUnknown
{
    virtual HRESULT InsertItem (
        int index, 
        ISpkMenuItem* item
    ) = 0;
    virtual HRESULT RemoveItem (
        ISpkMenuItem* item
    ) = 0;
    virtual HRESULT SetTitle (
        char* utf8String
    ) = 0;
    virtual HRESULT Clear () = 0;
};
COMINTERFACE(ISpkPredicateCallback, 59e0586d, bd1c, 4b85, 98, 82, 80, d4, 48, b0, fe, d9) : IUnknown
{
    virtual bool Evaluate () = 0;
};
COMINTERFACE(ISpkMenuItem, f890219a, 1720, 4cd5, 9a, 26, cd, 95, fc, cb, f5, 3c) : IUnknown
{
    virtual HRESULT SetSubMenu (
        ISpkMenu* menu
    ) = 0;
    virtual HRESULT SetTitle (
        char* utf8String
    ) = 0;
    virtual HRESULT SetToolTip (
        char* utf8String
    ) = 0;
    virtual HRESULT SetGesture (
        SpkKey key, 
        SpkInputModifiers modifiers
    ) = 0;
    virtual HRESULT SetAction (
        ISpkPredicateCallback* predicate, 
        ISpkActionCallback* callback
    ) = 0;
    virtual HRESULT SetIsChecked (
        bool isChecked
    ) = 0;
    virtual HRESULT SetIsVisible (
        bool isVisible
    ) = 0;
    virtual HRESULT SetToggleType (
        SpkMenuItemToggleType toggleType
    ) = 0;
    virtual HRESULT SetIcon (
        void* data, 
        size_t length
    ) = 0;
};
COMINTERFACE(ISpkMenuEvents, 0af7df53, 7632, 42f4, a6, 50, 09, 92, c3, 61, b4, 77) : IUnknown
{
    virtual void NeedsUpdate () = 0;
    virtual void Opening () = 0;
    virtual void Closed () = 0;
};
COMINTERFACE(ISpkStringArray, 5142bb41, 66ab, 49e7, bb, 37, cd, 07, 9c, 00, 0f, 27) : IUnknown
{
    virtual unsigned int GetCount () = 0;
    virtual HRESULT Get (
        unsigned int index, 
        ISpkString** ppv
    ) = 0;
};
COMINTERFACE(ISpkDndResultCallback, a13d2382, 3b3a, 4d1c, 9b, 27, 8f, 34, 65, 3d, 3f, 01) : IUnknown
{
    virtual void OnDragAndDropComplete (
        SpkDragDropEffects effecct
    ) = 0;
};
COMINTERFACE(ISpkGCHandleDeallocatorCallback, f07c608e, 52e9, 422d, 83, 6e, c7, 0f, 6e, 9b, 80, f5) : IUnknown
{
    virtual void FreeGCHandle (
        void* handle
    ) = 0;
};
COMINTERFACE(ISpkDispatcher, 96688589, 5dc7, 41ec, 9c, e3, d4, 81, 94, 24, 54, ee) : IUnknown
{
    virtual void Post (
        ISpkActionCallback* cb
    ) = 0;
};
COMINTERFACE(ISpkNativeControlHost, 91c7f677, f26b, 4ff3, 93, cc, cf, 15, aa, 96, 6f, fa) : IUnknown
{
    virtual HRESULT CreateDefaultChild (
        void* parent, 
        void** retOut
    ) = 0;
    virtual ISpkNativeControlHostTopLevelAttachment* CreateAttachment () = 0;
    virtual void DestroyDefaultChild (
        void* child
    ) = 0;
};
COMINTERFACE(ISpkNativeControlHostTopLevelAttachment, 14a9e164, 1aae, 4271, bb, 78, 7b, 52, 30, 99, 9b, 52) : IUnknown
{
    virtual void* GetParentHandle () = 0;
    virtual HRESULT InitializeWithChildHandle (
        void* child
    ) = 0;
    virtual HRESULT AttachTo (
        ISpkNativeControlHost* host
    ) = 0;
    virtual void ShowInBounds (
        float x, 
        float y, 
        float width, 
        float height
    ) = 0;
    virtual void HideWithSize (
        float width, 
        float height
    ) = 0;
    virtual void ReleaseChild () = 0;
};
COMINTERFACE(ISpkApplicationEvents, 6575b5af, f27a, 4609, 86, 6c, f1, f0, 14, c2, 0f, 79) : IUnknown
{
    virtual void FilesOpened (
        ISpkStringArray* args
    ) = 0;
    virtual void UrlsOpened (
        ISpkStringArray* urls
    ) = 0;
    virtual bool TryShutdown () = 0;
    virtual void OnReopen () = 0;
    virtual void OnHide () = 0;
    virtual void OnUnhide () = 0;
    virtual void OnActivate () = 0;
    virtual void OnDeactivate () = 0;
};
COMINTERFACE(ISpkApplicationCommands, b4284791, 055b, 4313, 8c, 2e, 50, f0, a8, c7, 2c, e9) : IUnknown
{
    virtual HRESULT UnhideApp () = 0;
    virtual HRESULT HideApp () = 0;
    virtual HRESULT ShowAll () = 0;
    virtual HRESULT HideOthers () = 0;
};
COMINTERFACE(ISpkAutomationPeer, b87016f3, 7eec, 41de, b3, 85, 07, 84, 4c, 26, 8d, c4) : IUnknown
{
    virtual ISpkAutomationNode* GetNode () = 0;
    virtual void SetNode (
        ISpkAutomationNode* node
    ) = 0;
    virtual ISpkString* GetAcceleratorKey () = 0;
    virtual ISpkString* GetAccessKey () = 0;
    virtual SpkAutomationControlType GetAutomationControlType () = 0;
    virtual ISpkString* GetAutomationId () = 0;
    virtual SpkRect GetBoundingRectangle () = 0;
    virtual ISpkAutomationPeerArray* GetChildren () = 0;
    virtual ISpkString* GetClassName () = 0;
    virtual ISpkAutomationPeer* GetLabeledBy () = 0;
    virtual ISpkString* GetName () = 0;
    virtual ISpkAutomationPeer* GetParent () = 0;
    virtual ISpkAutomationPeer* GetVisualRoot () = 0;
    virtual bool HasKeyboardFocus () = 0;
    virtual bool IsContentElement () = 0;
    virtual bool IsControlElement () = 0;
    virtual bool IsEnabled () = 0;
    virtual bool IsKeyboardFocusable () = 0;
    virtual void SetFocus () = 0;
    virtual bool ShowContextMenu () = 0;
    virtual ISpkAutomationPeer* GetRootPeer () = 0;
    virtual bool IsInteropPeer () = 0;
    virtual void* InteropPeer_GetNativeControlHandle () = 0;
    virtual bool IsRootProvider () = 0;
    virtual ISpkWindowBase* RootProvider_GetWindow () = 0;
    virtual ISpkAutomationPeer* RootProvider_GetFocus () = 0;
    virtual ISpkAutomationPeer* RootProvider_GetPeerFromPoint (
        SpkPoint point
    ) = 0;
    virtual bool IsEmbeddedRootProvider () = 0;
    virtual ISpkAutomationPeer* EmbeddedRootProvider_GetFocus () = 0;
    virtual ISpkAutomationPeer* EmbeddedRootProvider_GetPeerFromPoint (
        SpkPoint point
    ) = 0;
    virtual bool IsExpandCollapseProvider () = 0;
    virtual bool ExpandCollapseProvider_GetIsExpanded () = 0;
    virtual bool ExpandCollapseProvider_GetShowsMenu () = 0;
    virtual void ExpandCollapseProvider_Expand () = 0;
    virtual void ExpandCollapseProvider_Collapse () = 0;
    virtual bool IsInvokeProvider () = 0;
    virtual void InvokeProvider_Invoke () = 0;
    virtual bool IsRangeValueProvider () = 0;
    virtual double RangeValueProvider_GetValue () = 0;
    virtual double RangeValueProvider_GetMinimum () = 0;
    virtual double RangeValueProvider_GetMaximum () = 0;
    virtual double RangeValueProvider_GetSmallChange () = 0;
    virtual double RangeValueProvider_GetLargeChange () = 0;
    virtual void RangeValueProvider_SetValue (
        double value
    ) = 0;
    virtual bool IsSelectionItemProvider () = 0;
    virtual bool SelectionItemProvider_IsSelected () = 0;
    virtual bool IsToggleProvider () = 0;
    virtual int ToggleProvider_GetToggleState () = 0;
    virtual void ToggleProvider_Toggle () = 0;
    virtual bool IsValueProvider () = 0;
    virtual ISpkString* ValueProvider_GetValue () = 0;
    virtual void ValueProvider_SetValue (
        const char* value
    ) = 0;
    virtual ISpkString* GetHelpText () = 0;
    virtual ISpkString* GetPlaceholderText () = 0;
    virtual SpkLandmarkType GetLandmarkType () = 0;
    virtual int GetHeadingLevel () = 0;
    virtual SpkLiveSetting GetLiveSetting () = 0;
};
COMINTERFACE(ISpkAutomationPeerArray, b00af5da, 78af, 4b33, bf, ff, 4c, e1, 3a, 62, 39, a9) : IUnknown
{
    virtual unsigned int GetCount () = 0;
    virtual HRESULT Get (
        unsigned int index, 
        ISpkAutomationPeer** ppv
    ) = 0;
};
COMINTERFACE(ISpkAutomationNode, 004dc40b, e435, 49dc, ba, c5, 62, 72, ee, 35, 38, 2a) : IUnknown
{
    virtual void Dispose () = 0;
    virtual void ChildrenChanged () = 0;
    virtual void PropertyChanged (
        SpkAutomationProperty property
    ) = 0;
    virtual void FocusChanged () = 0;
};
COMINTERFACE(ISpkPlatformSettings, d1f009cc, 9d2d, 493b, 84, 5d, 90, d2, c1, 04, ba, ae) : IUnknown
{
    virtual SpkPlatformThemeVariant GetPlatformTheme () = 0;
    virtual unsigned int GetAccentColor () = 0;
    virtual void RegisterColorsChange (
        ISpkActionCallback* callback
    ) = 0;
};
COMINTERFACE(ISpkPlatformBehaviorInhibition, 12edf00d, 5803, 4d3f, 99, 47, b4, 84, 0e, 5e, 93, 72) : IUnknown
{
    virtual void SetInhibitAppSleep (
        bool inhibitAppSleep, 
        char* reason
    ) = 0;
};
COMINTERFACE(ISpkPlatformRenderTimer, 22edf20d, 5803, 2d3f, 92, 47, b4, 84, 2e, 5e, 93, 22) : IUnknown
{
    virtual int RegisterTick (
        ISpkActionCallback* callback
    ) = 0;
    virtual void Start () = 0;
    virtual void Stop () = 0;
    virtual bool RunsInBackground () = 0;
};
