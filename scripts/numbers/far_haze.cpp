#include <cmath>
struct Picture : ITexture {
    uint32_t deep;
    virtual void at(const float* p, float* c) = 0;
    TextureDimensions GetDimensions(int) override {
        TextureDimensions d = {};
        d.width = d.height = 4;
        d.depth = deep;
        d.numberOfLevels = 1;
        return d;
    }
    void Load(const int32_t* p, void* to, size_t) override {
        float q[] = { float(p[0]), float(p[1]), 0 };
        at(q, (float*)to);
    }
    void Sample(SamplerState, const float* p, void* to, size_t) override { at(p, (float*)to); }
    void SampleLevel(SamplerState, const float* p, float, void* to, size_t) override { at(p, (float*)to); }
};
struct Haze : Picture {
    static float clear(float slice) { return std::exp(-48 * (slice + 1) * (slice + 1) / (32 * 32) / 12); }
    void at(const float* p, float* c) override {
        float z = std::fmin(std::fmax(p[2] * deep - .5f, 0), deep - 1.f), low = std::floor(z);
        float a = clear(low) + (clear(std::fmin(low + 1, deep - 1.f)) - clear(low)) * (z - low);
        c[0] = c[1] = c[2] = .5f * (1 - a);
        c[3] = a;
    }
};
struct Cloud : Picture {
    void at(const float*, float* c) override {
        c[0] = c[1] = c[2] = .1f;
        c[3] = .5f;
    }
};
struct Where : Picture {
    void at(const float*, float* c) override {
        c[0] = 5;
        c[1] = 1000;
        c[2] = c[3] = 0;
    }
};
void pictures(GlobalParams_0& g) {
    static Haze haze;
    static Cloud cloud;
    static Where where;
    haze.deep = 32;
    static Texture3D<Vector<float, 4>> deep[1];
    static Texture2D<Vector<float, 4>> flat[2];
    static SamplerState rules[16] = {};
    deep[0].texture = &haze;
    flat[0].texture = &cloud;
    flat[1].texture = &where;
    g.T3_0 = { deep, 1 };
    g.T2_0 = { flat, 2 };
    g.SMP_0 = { rules, 16 };
}
