local S = { list = {}, views = {} }
local ORDER = { "switch", "trigger", "door" }
local TIMED = { t = "time" }
local OLD = {
    door = { on = "open", locked = "shut", touch = "try", t = "time" },
    clip = TIMED, hurt = TIMED, mover = TIMED, pickup = TIMED, spin = TIMED, switch = TIMED,
}

local function part(c)
    local l = c._
    if l.part then return l.part end
    local mine = l.kind.long == `engine:{l.kind.name}`
    local old = mine and OLD[l.kind.name] or {}
    local calls = {}
    if mine and l.kind.name == "door" then
        calls.open = function() c:set(true) end
        calls.close = function() c:set(false) end
    end
    l.part = setmetatable({}, {
        __index = function(_, k)
            if k == "e" then return c.object end
            return if k == "o" then l.first else calls[k] or c[old[k] or k]
        end,
        __newindex = function(_, k, v) c[old[k] or k] = v end,
    })
    return l.part
end
function S.part(e, name)
    local all = S.views[e]
    local c = all and all[name]
    return if c and not c._.over then part(c) else nil
end
function S.parts(name)
    local out = {}
    for e, all in S.views do
        local c = all[name]
        if c and not c._.over and e.alive then table.insert(out, part(c)) end
    end
    return out
end
function S.set(name, on)
    if S.list[name] == on then return end
    S.list[name] = on
    emit("switched", { name = name, path = name, on = on })
end
local function state(c)
    if type(c.on) == "boolean" then return c.on end
    if type(c.open) == "boolean" then return c.open end
    return nil
end
function S.on_object(e)
    local all = S.views[e]
    if not all then return nil end
    for _, name in ORDER do
        if all[name] then return state(all[name]) end
    end
    for _, c in all do
        local on = state(c)
        if on ~= nil then return on end
    end
    return nil
end
function S.is_on(name, near)
    local set = S.list[name]
    if set ~= nil then return set, true end
    local e = _objects.near(near, name)
    if not e then return false, false end
    return S.on_object(e) or false, true
end
function S.ready(c)
    if not c.needs or #c.needs == 0 then return true end
    local n = 0
    for _, name in c.needs do
        local on, known = S.is_on(name, c.object)
        if not known and not c._.checked then
            error(
                `needs names '{name}', but no object and no signal is called that. `
                    .. `A script makes a signal with signal("{name}", false) and gives it with signal("{name}", true)`,
                0
            )
        end
        if on then n += 1 end
    end
    c._.checked = true
    return if c.any then n > 0 else n == #c.needs
end

return S
