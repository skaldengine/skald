local ok, why = pcall(function()
    error({ code = 7 })
end)
assert(not ok and why.code == 7, "a thrown table arrives")

ok, why = pcall(paint, -1)
assert(not ok and string.find(tostring(why), "no such colour"), "an error of Rust arrives")

local talk = coroutine.wrap(function(a)
    local b = coroutine.yield(a + 1)
    error("late " .. b)
end)
assert(talk(1) == 2, "a coroutine gives way")
ok, why = pcall(talk, "word")
assert(not ok and string.find(tostring(why), "late word"), "an error crosses a coroutine")

ok, why = pcall(function()
    return paint(nil :: any)
end)
assert(not ok, "a wrong argument is an error")

return paint(3)
