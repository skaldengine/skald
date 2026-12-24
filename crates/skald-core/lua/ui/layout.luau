-- Kästen, die sich selbst anordnen. Ein Baustein ist eine Tabelle: `kind`, Werte und die Kinder als Liste.
-- measure() rechnet von innen nach außen, wie groß jeder sein will, place() verteilt von außen nach innen den Platz.
local L = {}

-- 12 | {senkrecht, waagerecht} | {links, oben, rechts, unten}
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

local measure

local function label(n, room)
    local o = {
        style = n.style,
        size = n.size,
        font = n.font,
        spacing = n.spacing,
        line = n.line_height,
        shadow = n.shadow,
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
        -- Unterlängen gehören zur letzten Zeile dazu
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

-- Wunschgröße in n._w und n._h. room: höchstens so breit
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
    if n.kind == "row" then
        local free, parts, count = inner, 0, 0
        for _, c in ipairs(n) do
            count += 1
            if grows(c.w) then
                parts += weight(c.w)
            else
                measure(c, free)
                free -= c._w
            end
            if count > 1 then free -= gap end
        end
        for _, c in ipairs(n) do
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
        for i, c in ipairs(n) do
            measure(c, cell)
            local k = math.ceil(i / cols)
            n._rows[k] = math.max(n._rows[k] or 0, c._h)
        end
        w = inner
        for k, y in n._rows do
            h += y + (if k > 1 then gap else 0)
        end
    else
        for i, c in ipairs(n) do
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

-- Kinder in den Kasten setzen: f(kind, x, y, w, h) für jedes. Von rechts gelesene Sprachen spiegeln Zeilen
function L.place(n, x, y, w, h, f)
    local l, t, r, b = edges(n.pad)
    local flip = ui.rtl and not n.ltr
    if flip then
        l, r = r, l
    end
    x, y, w, h = x + l, y + t, w - l - r, h - t - b
    local gap, count = n.gap or 0, #n
    if n.kind == "row" or n.kind == "column" or n.kind == "scroll" then
        local row = n.kind == "row"
        local along = if row then w else h
        local used, parts = gap * math.max(count - 1, 0), 0
        for _, c in ipairs(n) do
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
        for _, c in ipairs(n) do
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
                local c = n[(k - 1) * cols + i]
                if not c then break end
                local col = if flip then cols - i else i - 1
                local cw = if type(c.w) == "number" then c._w else cell
                f(c, x + col * (cell + gap) + shift(c.at or n.align, cell - cw), cy, cw, high)
            end
            cy += high + gap
        end
    else
        for _, c in ipairs(n) do
            local cw = if grows(c.w) then w else c._w
            local ch = if grows(c.h) then h else c._h
            -- `left` und `top`: fester Abstand von der Ecke, sonst nach `at` und `valign`
            local cx = if c.left then (if flip then w - c.left - cw else c.left) else shift(c.at or n.align, w - cw)
            f(c, x + cx, y + (c.top or shift(c.valign or n.justify, h - ch)), cw, ch)
        end
    end
end

-- Ecke eines Kastens auf dem Schirm: "center", "top", "bottom right" …
function L.anchor(name, w, h, margin)
    name = name or "center"
    local m = margin or 0
    local has = function(s) return string.find(name, s, 1, true) ~= nil end
    local left, right = has("left"), has("right")
    if ui.rtl then
        left, right = right, left
    end
    local x = if left then m elseif right then ui.width - w - m else (ui.width - w) / 2
    local y = if has("top") then m elseif has("bottom") then 1080 - h - m else (1080 - h) / 2
    return x, y
end

return L
