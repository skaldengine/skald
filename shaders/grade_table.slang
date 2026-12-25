#pragma once
#include "common.slang"

static const float TABLE_LOW = 1.0 / 1024, TABLE_HIGH = 22;
float3 table_in(float3 c) {
    return saturate((log2(c + TABLE_LOW) - log2(TABLE_LOW)) / log2((TABLE_HIGH + TABLE_LOW) / TABLE_LOW));
}
float3 table_out(float3 u) { return exp2(u * log2((TABLE_HIGH + TABLE_LOW) / TABLE_LOW)) * TABLE_LOW - TABLE_LOW; }
float3 graded(uint table, float3 c, float n) {
    return T3[table].SampleLevel(S_LINEAR, (table_in(max(c, 0)) * (n - 1) + .5) / n, 0).rgb;
}
