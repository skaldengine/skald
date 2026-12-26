local fault, caught = _fault, _caught
_caught = nil
local kit = {}

local function seen(e)
    caught(e)
    return e
end

function pcall(f, ...) return xpcall(f, seen, ...) end

local function told(e)
    fault(e)
    return if type(e) == "string" then debug.traceback(e, 2) else e
end

local function pass(ok, ...)
    if ok then return ... end
    error((...), 0)
end

function kit.guard(f)
    return function(...) return pass(xpcall(f, told, ...)) end
end

local function each(t, out, most)
    local n = 0
    for k, v in t do
        n += 1
        if n <= most then table.insert(out, { k, v }) end
    end
    return n
end

function kit.open(t, most)
    local out = {}
    local ok, n = xpcall(each, tostring, t, out, most)
    if not ok then
        out, n = {}, 0
        for k, v in next, t do
            n += 1
            if n <= most then table.insert(out, { k, v }) end
        end
    end
    return out, n, getmetatable(t)
end

function kit.scope(vars, known, changed, world)
    return setmetatable({}, {
        __index = function(_, k)
            if known[k] then return vars[k] end
            return world[k]
        end,
        __newindex = function(_, k, v)
            if known[k] then
                vars[k], changed[k] = v, true
            else
                world[k] = v
            end
        end,
    })
end

return kit
