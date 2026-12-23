-- Unterbau aller Menüs: Aussehen, Texte, Eingabe mit Wiederholung, Mausflächen, ein Stapel aus Seiten.
-- Eine Seite ist { update = function(nav, dt), draw = function(a), leave = function()?, live = bool? }.
local B = { stack = {}, a = 0, t = 0 }

-- Aussehen. `menu.style { accent = … }` ändert es, Klänge sind Namen aus dem Ordner sounds/ des Spiels
B.look = {
    accent = { 0.93, 0.70, 0.36 },
    text = { 0.94, 0.94, 0.92 },
    dim = { 0.70, 0.71, 0.72 },
    shade = { 0.012, 0.014, 0.018 },
    warn = { 0.95, 0.42, 0.30 },
    good = { 0.45, 0.80, 0.48 },
    round = 5,
    spacing = 1,
    sounds = {}, -- move, ok, back, change
    version = false, -- Fassung des Spiels unten in den Einstellungen
}
-- Eigene Sprachen: menu.words.fr = { settings = "…", … }
B.words = {}

function B.col(name, a, k)
    local c = B.look[name]
    k = k or 1
    return { c[1] * k, c[2] * k, c[3] * k, a or 1 }
end

function B.say(key)
    local w = B.words[settings.language] or B.words.en
    return w[key] or B.words.en[key] or key
end

function B.sound(name)
    local s = B.look.sounds[name]
    if s then audio:play(s, { vol = 0.6 }) end
end

-- Schrift --------------------------------------------------------------------
-- Kleine Schrift verliert sonst ihre dünnen Striche
function B.weight(size) return clamp((21 - size) * 0.016, 0, 0.13) end

-- y ist die Mitte der Großbuchstaben. o: { align, color, a, max, spacing, shadow }
function B.text(x, y, t, size, o)
    o = o or {}
    local sp = (o.spacing or 0.04) * size * B.look.spacing
    if o.max then
        local w = ui:measure(t, size, sp)
        if w > o.max then
            local k = o.max / w
            size, sp = size * k, sp * k
        end
    end
    local c = B.col(o.color or "text", o.a or 1)
    local s = { size = size, align = o.align or 0, color = c, spacing = sp, shadow = o.shadow or 0.25 }
    s.weight = B.weight(size)
    ui:text(x, y + size * 0.5, t, s)
    return ui:measure(t, size, sp)
end

-- Absatz, liefert die Höhe
function B.para(x, y, t, size, max, o)
    local line = size * 1.75
    local rows = ui:wrap(t, size * 1.1, max)
    for i, r in rows do
        B.text(x, y + (i - 1) * line, r, size, o)
    end
    return #rows * line
end

-- Wie groß der Spieler Texte haben möchte
function B.zoom() return settings:get("access.text_size") / 100 end

function B.number(v, step, unit)
    local digits = if step < 0.1 then 2 elseif step < 1 then 1 else 0
    local s = string.format("%." .. digits .. "f", v)
    if settings.language == "de" then
        s = string.gsub(s, "%.", ",")
    end
    if not unit or unit == "" then return s end
    return s .. (if unit == "°" then "" else " ") .. unit
end

-- Wer steuert ------------------------------------------------------------------
-- `by` ist ein Eintrag aus skald/players: Dann hört das Menü nur auf dessen Gerät, sonst auf alle
local from = nil
local pads = nil
local function owner() return if from and from.connected then from else nil end
local function asks(how, k)
    local i = owner()
    if not i then return input[how](input, k) end
    if i.pad then return i[how](i, k) end
    -- An der Tastatur sitzen beide Hälften vor denselben Menütasten. Nur die Controller der anderen zählen nicht
    if not input[how](input, k) then return false end
    pads = pads or { input:device("pad1"), input:device("pad2"), input:device("pad3"), input:device("pad4") }
    for _, p in pads do
        if p[how](p, k) then return false end
    end
    return true
end
-- Für die Zeichen der Tasten, siehe glyphs.of
function B.device()
    local i = owner()
    return if not i then nil elseif i.pad then "pad" else "keys"
end

-- Maus -------------------------------------------------------------------------
-- Eine Fläche melden, während gezeichnet wird. f: { over, click, drag }, sie bekommen x und y des Zeigers
local spots, grip = {}, nil
function B.spot(x, y, w, h, f)
    f.x, f.y, f.w, f.h = x, y, w, h
    table.insert(spots, f)
end

local function mouse(n)
    local x, y = input.pointer_x, input.pointer_y
    if B.device() == "pad" then x = nil end
    n.mouse = x ~= nil
    if not x then
        grip = nil
        return
    end
    n.moved = math.abs(x - (B.px or x)) + math.abs(y - (B.py or y)) > 0.5
    B.px, B.py = x, y
    if grip then
        if asks("down", "menu_click") then
            grip.drag(x, y)
            return
        end
        grip = nil
    end
    local hit = nil
    for i = #spots, 1, -1 do
        local s = spots[i]
        if x >= s.x and x < s.x + s.w and y >= s.y and y < s.y + s.h then
            hit = s
            break
        end
    end
    if not hit then return end
    if hit.over and (n.moved or n.click) then hit.over(x, y) end
    if n.click then
        n.click = false
        if hit.click then hit.click(x, y) end
        if hit.drag then
            hit.drag(x, y)
            grip = hit
        end
    end
end

-- Tasten -----------------------------------------------------------------------
local held = {}
local function again(name, dt)
    local k = "menu_" .. name
    if asks("pressed", k) then
        held[name] = 0
        return 1
    end
    if not asks("down", k) or not held[name] then
        held[name] = nil
        return 0
    end
    local before = held[name]
    held[name] = before + dt
    -- Nach einer Pause wiederholen, immer schneller
    if held[name] < 0.38 then return 0 end
    local rate = if held[name] > 1.4 then 0.03 else 0.075
    return if math.floor(held[name] / rate) > math.floor(before / rate) then 1 else 0
end

local function read(dt)
    local n = { y = again("down", dt) - again("up", dt), x = again("right", dt) - again("left", dt) }
    n.fast = (held.left or held.right or 0) > 1.4
    for _, k in { "ok", "back", "prev", "next", "reset", "more", "click" } do
        n[k] = asks("pressed", "menu_" .. k)
    end
    -- Die Pausentaste schließt auch, liegt aber meist auf derselben Taste wie „zurück“
    n.pause = asks("pressed", "pause")
    n.wheel = if B.device() == "pad" then 0 else input.wheel
    return n
end

-- Stapel -----------------------------------------------------------------------
local was = nil -- was beim Öffnen galt. Die unterste Seite entscheidet, ob das Spiel dahinter weiterläuft
local turn = 0 -- das wievielte Mal ein Menü offen ist

local function begin(live)
    was = { scale = time.scale, live = live }
    if not live then
        freeze(true)
        time.scale = 0
    end
    input:cursor(true)
end

local function finish()
    if not was.live then
        freeze(false)
        time.scale = was.scale
    end
    was = nil
    input:cursor(false)
    ui:backdrop(0)
    emit("menu", { open = false })
end

-- Schließt ein Eintrag das letzte Menü und öffnet gleich ein neues, hat das seinen eigenen Lauf, und dieser hört auf
local function loop(mine)
    while #B.stack > 0 do
        local dt = wait_real(0)
        if mine ~= turn then return end
        B.t += dt
        local top = B.stack[#B.stack]
        if not top then break end
        local n = read(dt)
        -- Beim Warten auf eine Taste gehört alles der Seite, die wartet
        if not top.raw then mouse(n) end
        if top == B.stack[#B.stack] then top.update(n, dt) end
        input:seize()
        local goal = 0
        for _, p in B.stack do
            p.a = damp(p.a, 1, 14, dt)
            goal = math.max(goal, p.blur or 0)
        end
        B.a = damp(B.a, goal, 12, dt)
        ui:backdrop(B.a)
        if mine ~= turn then return end
    end
    if was then finish() end
end

function B.push(page)
    page.a = 0
    table.insert(B.stack, page)
    if #B.stack == 1 then
        if was then finish() end
        turn += 1
        B.a, held, spots = 0, {}, {}
        from = page.by and page.by.input
        begin(page.live)
        input:seize()
        go(loop, turn)
        emit("menu", { open = true })
    end
    return page
end

function B.pop(page)
    local i = if page then table.find(B.stack, page) else #B.stack
    while i and #B.stack >= i and i > 0 do
        local p = table.remove(B.stack)
        if p.leave then p.leave() end
    end
end

function B.top() return B.stack[#B.stack] end

-- Über allem, was das Spiel zeichnet
on_draw(function()
    for i, p in B.stack do
        spots = {}
        -- Unter einer großen Seite nichts zeichnen
        local over = B.stack[i + 1]
        if not (over and over.full) then p.draw(p.a) end
    end
end, 100)

return B
