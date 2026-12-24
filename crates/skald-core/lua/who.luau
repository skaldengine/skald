-- Wer ein Spieler ist. skald/player trägt hier ein, Bauteile und Anzeigen fragen. Ohne skald/player ist es das Ding
-- mit dem Namen "hero".
-- Ein Eintrag: e (Figur), input (Geräte), pane (Nummer des Bildes), sowie was skald/player sonst noch hineinschreibt
-- movers: Figur → wer sie in einer 2D-Szene bewegt (skald/topdown), mit `dir`, wohin sie schaut
local W = { list = {}, movers = setmetatable({}, { __mode = "k" }) }
local lone, found, now = nil, {}, -1

local function look()
    if now == time.now then
        -- Wer in diesem Bild verschwand, zählt ab sofort nicht mehr
        local same = true
        for _, p in found do
            same = same and p.e.alive
        end
        if same then return end
    end
    now = time.now
    found = {} -- neu, denn jemand kann gerade durch die alte gehen
    for _, p in W.list do
        if p.e.alive then table.insert(found, p) end
    end
    if #W.list > 0 then return end
    if not (lone and lone.e.alive) then
        local e = world:find("hero")
        lone = e and { e = e, input = input, pane = 1 }
    end
    if lone then table.insert(found, lone) end
end
function W.add(p)
    table.insert(W.list, p)
    now = -1
end
function W.drop(p)
    local i = table.find(W.list, p)
    if i then table.remove(W.list, i) end
    now = -1
end
-- Alle, die gerade da sind
function W.all()
    look()
    return found
end
function W.of(e)
    look()
    for _, p in found do
        if p.e == e then return p end
    end
    return nil
end
-- Der nächste und seine Entfernung. `alive`: nur wer noch lebt
function W.near(pos, alive)
    look()
    local best, far = nil, math.huge
    for _, p in found do
        local d = vector.magnitude(p.e.pos - pos)
        if d < far and not (alive and p.dead) then
            best, far = p, d
        end
    end
    return best, far
end
-- Dinge, die mit diesem Wort gemeint sind und nah genug stehen. "player", ein Tag, ein Name oder "any"
function W.within(what, pos, radius)
    if what == "player" then
        look()
        local out = {}
        for _, p in found do
            if vector.magnitude(p.e.pos - pos) < radius + 2 then table.insert(out, p.e) end
        end
        return out
    end
    return world:near(pos, radius + 2, if what == "any" then nil else what)
end
-- Berührt dieses Ding den Raum um `pos`? Eine Figur ist so hoch und breit wie ihr Umriss, alles andere ein Punkt.
-- `half`: halbe Kanten eines Kastens, der um `yaw` gedreht ist, sonst zählt die Kugel `radius`
function W.touches(e, pos, radius, half, yaw)
    local p, high, r = e.pos, e.height, e.radius
    if not half or radius > 0 then
        local y = clamp(pos.y, p.y, p.y + high)
        return vector.magnitude(v3(p.x, y, p.z) - pos) < radius + r
    end
    local d, a = p - pos, math.rad(yaw or 0)
    local c, s = math.cos(a), math.sin(a)
    local x, z = d.x * c - d.z * s, d.x * s + d.z * c
    return math.abs(x) < half.x + r and math.abs(z) < half.z + r and d.y < half.y and d.y + high > -half.y
end

return W
