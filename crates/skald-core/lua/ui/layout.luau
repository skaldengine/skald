local L = {}

local function edges(p)
    if not p then return 0, 0, 0, 0 end
    if type(p) == "number" then return p, p, p, p end
    if #p == 2 then return p[2], p[1], p[2], p[1] end
    return p[1], p[2], p[3], p[4]
end
L.edges = edges

local BOX = { column = true, row = true, stack = true, grid = true, scroll = true }
local function grows(v) return v == "grow" or (type(v) == "string" and string.match(v, "^grow%d+$") ~= nil) end
local function weight(v) return tonumber(string.match(v, "%d+")) or 1 end
local function fixed(v, room)
    if type(v) == "number" then return v end
    if type(v) == "string" and string.sub(v, -1) == "%" then return room * tonumber(string.sub(v, 1, -2)) / 100 end
    return nil
end

local sizes = {}
local function size_of(style)
    sizes[style] = sizes[style] or ui:style(style).size
    return sizes[style]
end

L.sight = { 0, 0, 1 }
local function flow(n)
    local list = nil
    for i, c in ipairs(n) do
        if c.anchor then
            list = list or table.move(n, 1, i - 1, 1, {})
            if c.room then table.insert(list, { kind = "space", w = c.room[1], h = c.room[2], late = grows(c.w) }) end
        elseif list then
            table.insert(list, c)
        end
    end
    return list
end

local measure

local function label(n, room)
    local o = {
        style = n.style,
        size = n.size,
        font = n.font,
        spacing = n.spacing,
        line = n.line_height,
        shadow = n.shadow,
        outline = n.outline,
        bold = n.bold,
        color = n.color,
        max = if n.wrap == false or room >= 1e5 then nil else math.max(room, 1),
        even = n.even,
    }
    n._o = o
    return ui:size(tostring(n.text), o)
end

local function leaf(n, room)
    local kind = n.kind
    if kind == "text" then
        local w, h = label(n, fixed(n.w, room) or math.min(room, n.max_w or room))
        return w, h + (if n.tight then 0 else (n.size or size_of(n.style or "")) * 0.32)
    elseif kind == "icon" then
        return n.size or 24, n.size or 24
    elseif kind == "image" then
        local w, h = ui:picture(n.image)
        local k = if n.w and type(n.w) == "number" then n.w / w elseif type(n.h) == "number" then n.h / h else 1
        return w * k, h * k
    elseif kind == "rule" then
        return if n.tall then n.thick or 1 else 0, if n.tall then 0 else n.thick or 1
    elseif kind == "bar" then
        return n.w or 200, n.h or 8
    end
    return 0, 0
end

function measure(n, room)
    local own = fixed(n.w, room)
    if not BOX[n.kind] then
        local w, h = leaf(n, room)
        n._w, n._h = own or w, fixed(n.h, 1080) or h
        return
    end
    local l, t, r, b = edges(n.pad)
    local gap = n.gap or 0
    local inner = (own or math.min(room, n.max_w or room)) - l - r
    local w, h = 0, 0
    n._flow = flow(n)
    local list = n._flow or n
    if n._flow then
        for _, c in ipairs(n) do
            if c.anchor then
                local takes = c.room and (n.kind == "row" or n.kind == "grid" or grows(c.w))
                measure(c, if takes then c.room[1] + 0.1 else inner)
            end
        end
    end
    if n.kind == "row" then
        local free, parts, count, late = inner, 0, 0, 0
        for _, c in ipairs(list) do
            count += 1
            if grows(c.w) then
                parts += weight(c.w)
            else
                measure(c, free)
                if c.late then late += c._w else free -= c._w end
            end
            if count > 1 then free -= gap end
        end
        free -= late
        for _, c in ipairs(list) do
            if grows(c.w) then
                measure(c, math.max(free, 0) * weight(c.w) / parts)
                c._share = c._w
            end
            w += c._w
            h = math.max(h, c._h)
        end
        w += gap * math.max(count - 1, 0)
    elseif n.kind == "grid" then
        local cols = n.cols or 2
        local cell = (inner - gap * (cols - 1)) / cols
        n._rows = {}
        for i, c in ipairs(list) do
            measure(c, cell)
            local k = math.ceil(i / cols)
            n._rows[k] = math.max(n._rows[k] or 0, c._h)
        end
        w = inner
        for k, y in n._rows do
            h += y + (if k > 1 then gap else 0)
        end
    else
        for i, c in ipairs(list) do
            measure(c, inner)
            w = math.max(w, c._w)
            if n.kind == "stack" then
                h = math.max(h, c._h)
            else
                h += c._h + (if i > 1 then gap else 0)
            end
        end
    end
    n._inner = h
    n._w = own or math.min(w + l + r, room)
    n._h = fixed(n.h, 1080) or math.min(h + t + b, n.max_h or math.huge)
    if n.min_w then n._w = math.max(n._w, n.min_w) end
    if n.min_h then n._h = math.max(n._h, n.min_h) end
end
L.measure = measure

local SHIFT = { start = 0, center = 0.5, ["end"] = 1 }
local function shift(a, room) return (SHIFT[a or "start"] or 0) * room end

local function spread(n, list, flip, x, y, w, h, f)
    local gap, count = n.gap or 0, #list
    if n.kind == "row" or n.kind == "column" or n.kind == "scroll" then
        local row = n.kind == "row"
        local along = if row then w else h
        local used, parts = gap * math.max(count - 1, 0), 0
        for _, c in ipairs(list) do
            local v = if row then c.w else c.h
            if grows(v) then parts += weight(v) else used += if row then c._w else c._h end
        end
        local free = math.max(along - used, 0)
        local at, more = 0, 0
        if parts == 0 then
            if n.justify == "between" and count > 1 then
                more = free / (count - 1)
            else
                at = shift(n.justify, free)
            end
        end
        for _, c in ipairs(list) do
            local v = if row then c.w else c.h
            local size = if grows(v) then free * weight(v) / parts elseif row then c._w else c._h
            if row then
                local ch = if grows(c.h) or n.align == "stretch" then h else c._h
                f(c, if flip then x + w - at - size else x + at, y + shift(c.at or n.align, h - ch), size, ch)
            else
                local cw = if grows(c.w) or n.align == "stretch" then w else math.min(c._w, w)
                local s = shift(c.at or n.align, w - cw)
                f(c, x + (if flip then w - cw - s else s), y + at, cw, size)
            end
            at += size + gap + more
        end
    elseif n.kind == "grid" then
        local cols = n.cols or 2
        local cell = (w - gap * (cols - 1)) / cols
        local cy = y
        for k, high in n._rows do
            for i = 1, cols do
                local c = list[(k - 1) * cols + i]
                if not c then break end
                local col = if flip then cols - i else i - 1
                local cw = if type(c.w) == "number" then c._w else cell
                f(c, x + col * (cell + gap) + shift(c.at or n.align, cell - cw), cy, cw, high)
            end
            cy += high + gap
        end
    else
        for _, c in ipairs(list) do
            local cw = if grows(c.w) then w else c._w
            local ch = if grows(c.h) then h else c._h
            local cx = if c.left then (if flip then w - c.left - cw else c.left) else shift(c.at or n.align, w - cw)
            f(c, x + cx, y + (c.top or shift(c.valign or n.justify, h - ch)), cw, ch)
        end
    end
end

function L.anchor(name, w, h, margin, ltr)
    name = name or "center"
    local m = margin or 0
    local has = function(s) return string.find(name, s, 1, true) ~= nil end
    local left, right = has("left"), has("right")
    if ui.rtl and not ltr then
        left, right = right, left
    end
    local x = if left then m elseif right then ui.width - w - m else (ui.width - w) / 2
    local y = if has("top") then m elseif has("bottom") then 1080 - h - m else (1080 - h) / 2
    return x, y
end

local function away(n, c, w, h)
    local room, cell = c.room or { w, h }, c.room and n.kind == "grid"
    local wide, high = n.align == "stretch" and n.kind ~= "stack", n.align == "stretch" and n.kind == "row"
    wide = wide and not high
    local cw = if grows(c.w) or not c.w and (cell or wide) then room[1]
        elseif c.w or n.kind == "row" or n.kind == "stack" then c._w
        else math.min(c._w, w)
    local ch = if grows(c.h) or not c.h and (cell or high) then room[2] else c._h
    local from_x, from_y, k = table.unpack(L.sight)
    local x, y = L.anchor(c.anchor, cw * k, ch * k, 0, c.ltr)
    local dx = if ui.rtl and not c.ltr then -(c.x or 0) else c.x or 0
    return (x - from_x) / k + dx, (y - from_y) / k + (c.y or 0), cw, ch
end
function L.place(n, x, y, w, h, f)
    local l, t, r, b = edges(n.pad)
    local flip = ui.rtl and not n.ltr
    if flip then
        l, r = r, l
    end
    x, y, w, h = x + l, y + t, w - l - r, h - t - b
    if not n._flow then return spread(n, n, flip, x, y, w, h, f) end
    local spots = {}
    spread(n, n._flow, flip, x, y, w, h, function(c, ...) spots[c] = { ... } end)
    for _, c in ipairs(n) do
        if c.anchor then
            f(c, away(n, c, w, h))
        else
            f(c, table.unpack(spots[c]))
        end
    end
end

return L
