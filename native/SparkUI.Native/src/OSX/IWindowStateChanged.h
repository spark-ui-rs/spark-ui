#ifndef SPARK_NATIVE_OSX_IWINDOWSTATECHANGED_H
#define SPARK_NATIVE_OSX_IWINDOWSTATECHANGED_H

struct IWindowStateChanged: public IUnknown
{
    virtual void WindowStateChanged () = 0;
    virtual void StartStateTransition () = 0;
    virtual void EndStateTransition () = 0;
    virtual SystemDecorations Decorations () = 0;
    virtual SpkWindowState WindowState () = 0;
};

#endif //SPARK_NATIVE_OSX_IWINDOWSTATECHANGED_H
