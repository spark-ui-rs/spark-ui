#pragma once
#include "spark-native.h"
#include "SpkAccessibility.h"

// Defines a means for managed code to raise accessibility events.
class SpkAutomationNode : public ComSingleObject<ISpkAutomationNode, &IID_ISpkAutomationNode>
{
public:
    FORWARD_IUNKNOWN()
    SpkAutomationNode(id <SpkAccessibility> owner) { _owner = owner; }
    SpkAccessibilityElement* GetOwner() { return _owner; }
    virtual void Dispose() override { _owner = nil; }
    virtual void ChildrenChanged () override { [_owner raiseChildrenChanged]; }
    virtual void PropertyChanged (SpkAutomationProperty property) override { [_owner raisePropertyChanged:property]; }
    virtual void FocusChanged () override { [_owner raiseFocusChanged]; }
private:
    __strong id <SpkAccessibility> _owner;
};
