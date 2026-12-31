#pragma once
#include "cluster.slang"
#include "common.slang"
#include "math.slang"

typealias NodeView = View<Node>;

static const uint Q_NODES = 0;
static const uint Q_CLUSTERS = 16;
static const uint Q_SOLID = 18;
static const uint Q_CUT = 20;
static const uint Q_RETRY = 22;
static const uint Q_LATE_NODES = 23;
static const uint Q_LATE_THINGS = 24;
static const uint Q_PAGES = 25;
static const uint Q_BLOCKS = 26;
static const uint Q_LATE_SEEDS = 27;
static const uint Q_ROWS = 28;
static const uint Q_LATE_BLOCKS = 29;
static const uint Q_BLOCKS_AGAIN = 30;
static const uint Q_TRIS = 31;
static const uint Q_DICE = 32;
static const uint Q_PATCH = 34;
static const uint Q_LEAVING = 36;
static const uint Q_PORTRAIT = 37;
static const uint Q_ORDER = 39;
static const uint Q_OWN = 40;
static const uint QUEUES = 43;
static const uint WIDE = 256;

float3 obj_center(InstanceView i, float4 s) {
    return given(i.skinned) ? i.origin.xyz + s.xyz * i.origin.w : xform(i.m0, i.m1, i.m2, s.xyz);
}
