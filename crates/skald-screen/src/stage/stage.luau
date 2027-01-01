local host = ...
local drawn, trees, origins = {}, {}, {}
local layer, held = nil, nil

time = { now = 0, scale = 1 }
store, world = {}, {}
audio = {}
function audio.play() end
input = { x = 0, y = 0 }
function input.cursor() end
function input.seize() end
function input.down(_, name) return held == name end
function input.pressed(_, name) return held == name end
settings = {}
function settings.get(_, name) return if name == "access.text_size" then host.text else nil end

ui = { width = host.width, rtl = host.rtl, language = host.language }
for _, name in { "icon", "image", "box", "rect", "gradient", "line", "push", "pop", "clip" } do
    ui[name] = function(_, ...) table.insert(drawn, { name, ... }) end
end
function ui.size(_, text, o) return host.size(text, o or {}) end
function ui.label(_, x, y, text, o)
    table.insert(drawn, { "label", x, y, text, table.clone(o or {}) })
    return host.size(text, o or {})
end
function ui.style(_, name) return { size = host.style(name) } end
function ui.picture(_, name) return host.picture(name) end
function ui.theme() return { color = host.color, box = host.box } end

function tr(key, args, source)
    return host.say(key, source or key, function(name)
        if type(args) == "function" then return args(name) end
        return if args then args[name] else nil
    end)
end
function data(name) return host.data[name] or error(`{name}.toml is not here`, 0) end
called = host.called

local loaded = {}
function require(name)
    if loaded[name] == nil then loaded[name] = host.load(name)() end
    return loaded[name]
end

local U = require("skald/ui")
local F = U.focus
local show, set_layer, set_origin = U.show, F.layer, F.origin
function U.show(name, build, o)
    return show(name, function()
        local tree = build()
        trees[name] = tree
        return tree
    end, o)
end
function F.layer(name)
    layer = name
    set_layer(name)
end
function F.origin(x, y, k)
    origins[layer] = { x, y, k }
    set_origin(x, y, k)
end

local function cut(a, x, y, w, h)
    if not a then return { x, y, w, h } end
    local left, top = math.max(a[1], x), math.max(a[2], y)
    local right, bottom = math.min(a[1] + a[3], x + w), math.min(a[2] + a[4], y + h)
    return { left, top, math.max(right - left, 0), math.max(bottom - top, 0) }
end
local function walk(out, name, node, up, clip)
    local at = origins[name]
    local b = { layer = name, id = node.id or "", kind = node.kind, up = up, clip = clip }
    b.free = up ~= nil and node.anchor ~= nil
    b.disabled = not not node.disabled
    b.hidden = node._x == nil
    b.chosen = F.now() ~= nil and F.now().node == node
    b.can_choose = node.on ~= nil and not b.hidden
    if node.kind == "text" then
        b.text = tostring(node.text)
        if node._o then
            local w, h = host.size(b.text, node._o)
            b.need = { w * at[3], h * at[3] }
        end
    end
    if node._x then
        b.rect = { at[1] + node._x * at[3], at[2] + node._y * at[3], node._fw * at[3], node._fh * at[3] }
        if node.kind == "scroll" or node.clip then clip = cut(clip, table.unpack(b.rect)) end
    end
    table.insert(out, b)
    local me = #out
    for _, c in ipairs(node) do
        walk(out, name, c, me, clip)
    end
end

local stage = {}
function stage.show(name, calls, quiet, hears)
    local parts = { values = function() return host.values end }
    for _, n in calls do
        parts[n] = function(...) host.called(n, ...) end
    end
    for _, n in quiet do
        parts[n] = function() end
    end
    local build, o = U.screen(name, parts)
    o.modal = o.modal or hears
    U.show(name, build, o)
end
function stage.step(secs, key)
    held = key
    time.now += secs * time.scale
    _advance(secs * time.scale, secs)
    held = nil
    drawn = {}
    _paint()
end
function stage.blocks()
    local names, out = {}, {}
    for name in trees do
        if U.shown(name) then table.insert(names, name) end
    end
    table.sort(names)
    for _, name in names do
        walk(out, name, trees[name], nil, nil)
    end
    return out
end
function stage.drawn() return drawn end
return stage
