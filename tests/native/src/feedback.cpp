#include "Luau/CodeGen.h"
#include <cstdio>

using namespace Luau::CodeGen;

static void told(void*, const std::string& text)
{
    printf("LOG %s\n", text.c_str());
}

extern "C" void feedback_begin(lua_State* state)
{
    CompilationOptions options;
    options.runtimeFeedback = true;
    options.runtimeBuildLog = told;
    enableRuntimeCompilation(state, options, false);
}

extern "C" void feedback_compile(lua_State* state, int index, int feedback, const char* name)
{
    CompilationOptions options;
    options.runtimeFeedback = feedback != 0;
    CompilationStats stats;
    CompilationResult result = compile(state, index, options, &stats);
    printf(
        "COMPILED %s: %s, %u of %u functions, %zu bytes, %.2f ms\n",
        name,
        toString(result.result).c_str(),
        stats.functionsCompiled,
        stats.functionsTotal,
        stats.nativeCodeSizeBytes,
        stats.compilationTimeSec * 1e3
    );
    for (const ProtoCompilationFailure& f : result.protoFailures)
        printf("REFUSED %s %s:%d %s\n", name, f.debugname.c_str(), f.line, toString(f.result).c_str());
}
