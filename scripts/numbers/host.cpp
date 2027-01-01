#include <vector>
#include <cstdio>
#include "numbers.cpp"
PICTURES
int main() {
    std::vector<uint64_t> frame(1 << 18), thing(1 << 12);
    std::vector<float> out(SIZE);
    void* on[] = { frame.data(), thing.data(), out.data() };
    std::vector<uint64_t> all(1 << 12);
    ((GlobalParams_0*)all.data())->FIELD = (On_0*)on;
    SHOW
    ComputeVaryingInput at = {};
    at.endGroupID = uint3(KINDS, STEPS, 1);
    numbers(&at, nullptr, all.data());
    for (float x : out) printf("%.9g\n", x);
}
