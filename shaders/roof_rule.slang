#pragma once
#include "roof.slang"

static const float NOTHING = -1e4;
static const float THICK = .5;
static const float DEEP = 1.6;

struct Met {
    float y;
    bool plant;
    bool enters;
    bool land;
    bool is_there() { return y > NOTHING; }
}
interface IColumn {
    Met below(float y, bool plants);
}
bool is_roof<C: IColumn>(C c, Met top) {
    if (!top.is_there()) return false;
    Met next = c.below(top.y - (top.land ? DEEP : THICK), false);
    if (!next.is_there()) return false;
    if (top.land || next.land || next.enters || top.y - next.y > DEEP) return true;
    return c.below(next.y - .01, false).is_there();
}
float roof_of<C: IColumn>(C c, float sky) {
    Met first = c.below(sky, true);
    if (!first.plant) return marked_plant(first.y, false);
    Met top = c.below(first.y, false);
    return is_roof(c, top) ? marked_plant(top.y, false) : marked_plant(first.y, true);
}
