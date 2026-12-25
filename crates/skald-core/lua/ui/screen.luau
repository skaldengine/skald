local U = require("skald/ui")
local S = {}

local CALLS = { on = true, more = true, other = true, focused = true, turned = true, draw = true, make = true }
local INKS = { color = true, fill = true, line = true, tint = true }
local APART = { name = true, kind = true, key = true, narrow = true, when = true }
APART.text, APART.each, APART.flow = true, true, true
local NONE = {}
local function nothing() end

local function look(scope, name)
    while scope do
        local v = scope.values[name]
        if v ~= nil then return v end
        if scope.index and (name == "item" or name == "index") then return scope[name] end
        scope = scope.up
    end
    return nil
end
local function whole(v) return string.match(v, "^{([%a_][%w_]*)}$") end
local function fill(v, scope)
    if type(v) ~= "string" or not string.find(v, "{", 1, true) then return v end
    local name = whole(v)
    if name then return look(scope, name) end
    local out = string.gsub(v, "{([%a_][%w_]*)}", function(n)
        local x = look(scope, n)
        return if x == nil then nil else tostring(x)
    end)
    return out
end
local function ink(v, file)
    if type(v) ~= "string" then return v end
    local name, share = string.match(v, "^([%w_]+) ?([%d.]*)$")
    local c = name and U.color[name]
    if not c then error(`{file}: ui.toml has no color '{v}'`, 0) end
    return if share == "" then c else U.faded(c, tonumber(share))
end

local function wanted(screen, name)
    local f = screen.parts[name]
    if f == nil and name == "close" then f = U.close end
    if type(f) ~= "function" then
        error(`{screen.file} calls '{name}', but U.screen("{screen.name}", …) has no function of this name`, 0)
    end
    return f
end
local function call(screen, key, name, scope)
    local f = wanted(screen, name)
    local item, index = look(scope, "item"), look(scope, "index")
    if key == "draw" then return function(x, y, w, h) f(x, y, w, h, item, index) end end
    if key == "turned" then return function(by) f(by, item, index) end end
    return function() return f(item, index) end
end

local function put(screen, o, k, v, scope)
    v = fill(v, scope)
    if v ~= nil and CALLS[k] then
        v = call(screen, k, v, scope)
    elseif INKS[k] then
        v = ink(v, screen.file)
    elseif k == "focus" then
        local f = {}
        for name, x in v do
            f[name] = if INKS[name] then ink(fill(x, scope), screen.file) else fill(x, scope)
        end
        v = f
    end
    o[k] = v
end
local function say(screen, b, scope)
    if b.text == nil then return nil end
    local name = whole(b.text)
    if name then
        local v = look(scope, name)
        return if v == nil then b.text else tostring(v)
    end
    return tr(b.key or `{screen.key}.{(string.gsub(b.name, "/", "."))}`, function(n) return look(scope, n) end, b.text)
end
local function add(o, more)
    for k, v in more do
        if o[k] == nil then o[k] = v end
    end
    return o
end

local make
local function rows(screen, node, o, scope, path)
    local list = look(scope, node.b.each)
    for i, item in ipairs(list or NONE) do
        local own = type(item) == "table"
        local inner = { values = if own then item else NONE, item = item, index = i, up = scope }
        local id = if own and item.id ~= nil then item.id else i
        for _, c in node.list do
            local n = make(screen, c, inner, `{path}/{c.last}:{id}`)
            if n then table.insert(o, n) end
        end
    end
end
function make(screen, node, scope, path)
    local b, small = node.b, screen.small and node.b.narrow or NONE
    local when = if small.when ~= nil then small.when else b.when
    if when ~= nil and not fill(when, scope) then return nil end
    local kind, o = small.kind or b.kind, {}
    for k, v in b do
        if not APART[k] and small[k] == nil then put(screen, o, k, v, scope) end
    end
    for k, v in small do
        if not APART[k] then put(screen, o, k, v, scope) end
    end
    o.id = path
    if kind == "list" then
        rows(screen, node, o, scope, path)
        local flow = small.flow or b.flow or "column"
        return U[flow](o)
    end
    for _, c in node.list do
        local n = make(screen, c, scope, `{path}/{c.last}`)
        if n then table.insert(o, n) end
    end
    local box = o.box
    o.box = nil
    if box then U.themed(box, o) end
    if kind == "text" then
        o.text = say(screen, b, scope)
        return U.text(o)
    elseif kind == "button" then
        return U.button(say(screen, b, scope), o.on or nothing, o)
    elseif kind == "hint" then
        return add(o, U.hint(o.action, say(screen, b, scope), o.style))
    elseif kind == "fill" then
        return add(o, U.fill())
    elseif kind == "slot" then
        local n = o.make()
        if n then table.insert(o, n) end
        return U.stack(o)
    end
    return U[kind](o)
end

local function tree(file, list)
    local all, root = {}, nil
    for _, b in list or NONE do
        if not b.name then error(`{file}: a [[block]] has no name`, 0) end
        local up, last = string.match(b.name, "^(.*)/([^/]*)$")
        local node = { b = b, last = last or b.name, list = {} }
        if up then
            local parent = all[up] or error(`{file}: '{b.name}' has no block '{up}' above it`, 0)
            table.insert(parent.list, node)
        elseif root then
            error(`{file}: '{b.name}' is a second outermost block, a screen has one`, 0)
        else
            root = node
        end
        all[b.name] = node
    end
    return root or error(`{file} has no [[block]]`, 0)
end
local function check(screen, b)
    for _, t in { b, b.narrow or NONE } do
        for k, v in t do
            if CALLS[k] and not whole(v) then wanted(screen, v) end
        end
    end
end

function S.open(name, parts)
    local file = `screens/{name}.toml`
    local all = data("screens/" .. name)
    local head, root = all.screen or {}, tree(file, all.block)
    local key = "screen." .. string.gsub(name, "/", ".")
    local screen = { name = name, file = file, key = key, parts = parts or {}, small = false }
    for _, b in all.block do
        check(screen, b)
    end
    local o = table.clone(head)
    o.narrow = nil
    for _, k in { "closed", "page", "back" } do
        if type(o[k]) == "string" then o[k] = wanted(screen, o[k]) end
    end
    local function build()
        local v = screen.parts.values
        if type(v) == "function" then
            v = v()
            if v == nil then return nil end
        end
        local zoom = U.scale * settings:get("access.text_size") / 100
        local room = (head.w or ui.width - (head.margin or 0) * 2) / zoom
        screen.small = room < (head.narrow or 1080)
        return make(screen, root, { values = v or NONE }, root.b.name)
    end
    return build, o
end

return S
