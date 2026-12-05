#ifndef SPARK_NATIVE_OSX_INSWINDOWHOLDER_H
#define SPARK_NATIVE_OSX_INSWINDOWHOLDER_H

@class SpkView;

struct INSWindowHolder
{
    virtual NSWindow* _Nonnull GetNSWindow () = 0;
};

struct INSViewHolder
{
    virtual SpkView* _Nonnull GetNSView () = 0;
};

#endif //SPARK_NATIVE_OSX_INSWINDOWHOLDER_H
