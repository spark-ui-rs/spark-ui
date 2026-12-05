#include "common.h"

static int Counter = 0;
SpkInsidePotentialDeadlock::SpkInsidePotentialDeadlock()
{
    Counter++;
}

SpkInsidePotentialDeadlock::~SpkInsidePotentialDeadlock()
{
    Counter--;
}

bool SpkInsidePotentialDeadlock::IsInside()
{
    return Counter!=0;
}
