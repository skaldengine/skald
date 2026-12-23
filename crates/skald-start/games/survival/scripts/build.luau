-- What can be built around the fire: squares, prices, the piece under the pointer. The numbers stand in balance.toml.
local grid = require("skald/grid")
local health = require("skald/health")
local score = require("skald/score")
local board = require("skald/board")
local B = data("balance")
local M = {
    size = 1.2,
    kind = nil, -- the piece one is about to build, or CLEAR
    list = {}, -- entity → { x, z, piece }
    pieces = B.piece,
}
local CLEAR = { name = "clear", text = "Take down" }
M.g = grid.new({ size = M.size, wide = 17, deep = 17 }) -- in every cell the entity that stands there
local MID = 9
local ghosts, shown = {}, nil -- model → entity
local said = 0

-- Price ------------------------------------------------------------------------
function M.can(p) return score.get("wood") >= (p.wood or 0) and score.get("stone") >= (p.stone or 0) end
local function pay(p, k)
    score.add("wood", -math.floor((p.wood or 0) * k))
    score.add("stone", -math.floor((p.stone or 0) * k))
end
-- The same message once a second at most: the button is held
local function say(text)
    if time.now < said then return end
    said = time.now + 1
    board.note(text, 1.6)
    audio:play("click", { vol = 0.4, pitch = 0.6 })
end

-- Squares ----------------------------------------------------------------------
-- Why nothing fits here, nil if it does
function M.wrong(x, z, from)
    if not M.g:inside(x, z) then return "Too far from the fire" end
    if math.max(math.abs(x - MID), math.abs(z - MID)) < 2 then return "Too close to the fire" end
    if M.g:get(x, z) then return "Something stands here" end
    local pos = M.g:pos(x, z)
    if from and dist(flat(from), pos) > 5 then return "Too far away" end
    for _, e in world:near(pos, 1.7) do
        local d = e.pos - pos
        if e.height > 0 and math.max(math.abs(d.x), math.abs(d.z)) < M.size / 2 + 0.3 then
            return "Somebody stands here"
        end
    end
    return nil
end
function M.at(pos)
    local x, z = M.g:cell(pos)
    local e = M.g:get(x, z)
    return e, e and M.list[e]
end
-- The closest one that is in the way
function M.near(pos, reach)
    local best, far = nil, reach
    for _, e in world:all("piece") do
        local d = dist(flat(e.pos), flat(pos))
        if M.list[e] and not M.list[e].piece.pricks and d < far then best, far = e, d end
    end
    return best
end

-- Building and falling ---------------------------------------------------------
local function dust(pos)
    fx:burst({ kind = "staub", pos = pos + UP * 0.2, count = 18, vel = UP * 0.6, spread = 1.8, size = 0.22, grow = 2,
        life = 0.8, color = { 0.42, 0.36, 0.27, 0.45 } })
end
function M.build(p, x, z)
    local pos = M.g:pos(x, z)
    -- A gate stands across the way that leads to the fire
    local across = p.name == "gate" and math.abs(x - MID) > math.abs(z - MID)
    local desc = {
        model = p.model,
        pos = pos,
        rot = { if p.name == "gate" then (if across then 90 else 0) else math.random(0, 3) * 90, 0, 0 },
        tags = { "piece" },
        parts = { health = { hp = p.hp, team = "camp" } },
    }
    if p.high then
        local half = M.size / 2
        desc.collider = { shape = "box", size = { half, p.high / 2, half }, offset = { 0, p.high / 2, 0 } }
    end
    if p.name == "gate" then desc.parts.door = { near = 1.9, move = v3(0, -1.95, 0), secs = 0.3, sound = "click" } end
    local e = world:spawn(desc)
    M.g:set(x, z, e)
    M.list[e] = { x = x, z = z, piece = p }
    audio:play("build", { pos = pos, vol = 0.6, pitch = rand(0.92, 1.08) })
    dust(pos)
    go(function()
        tween(0.25, function(k)
            if e.alive then e.dissolve = 0.8 * (1 - k) end
        end)
    end)
    return e
end
local function gone(e)
    local s = M.list[e]
    M.g:set(s.x, s.z, nil)
    M.list[e] = nil
    e:remove()
end
-- Was that one of ours? Then it is gone now
function M.fell(e)
    if not M.list[e] then return false end
    local pos = flat(e.pos)
    audio:play("boom", { pos = pos, vol = 0.45, pitch = 1.3 })
    fx:burst({ kind = "brocken", pos = pos + UP, count = 34, vel = UP * 2, spread = 3.5, size = 0.07, life = 1.1 })
    dust(pos)
    gone(e)
    return true
end

-- The piece one holds ----------------------------------------------------------
function M.choose(p)
    M.kind = if M.kind == p then nil else p
    audio:play("click", { vol = 0.35 })
end
local function show(p, pos, ok)
    local e = p and p.model and ghosts[p.model]
    if shown and shown ~= e then shown.visible = false end
    shown = nil
    if not p or not p.model then return end
    if not e then
        e = world:spawn({ model = p.model, pos = pos, rt = false })
        e.dissolve = 0.4
        ghosts[p.model] = e
    end
    e.pos, e.visible, shown = pos, true, e
    e.tint = if ok then { 0.35, 1.0, 0.5, 0.7 } else { 1.0, 0.2, 0.1, 0.7 }
end
local function frame(pos, color)
    fx:ring({ pos = pos + UP * 0.06, from = 0.82, to = 0.82, width = 0.05, life = 0.03, color = color })
end
-- at: where the pointer is on the ground. down: the button is held, so a whole row of walls is one movement
function M.hold(at, from, down)
    local p = M.kind
    if not p or not at then
        show(nil)
        return
    end
    local x, z = M.g:cell(at)
    local pos = M.g:pos(x, z)
    if p == CLEAR then
        show(nil)
        local e = M.g:get(x, z)
        frame(pos, { 4, 0.8, 0.4, 1 })
        if not down or not e or dist(flat(from), pos) > 5 then return end
        pay(M.list[e].piece, -0.5 * health.of(e).k)
        audio:play("hit", { pos = pos, vol = 0.5 })
        dust(pos)
        gone(e)
        return
    end
    local wrong = M.wrong(x, z, from)
    local rich = M.can(p)
    show(p, pos, not wrong and rich)
    frame(pos, if wrong or not rich then { 4, 0.8, 0.4, 1 } else { 1.2, 4, 1.8, 1 })
    if not down then return end
    if not rich then
        say(if p.stone then "More stone is needed" else "More wood is needed")
    elseif not wrong then
        pay(p, 1)
        M.build(p, x, z)
    elseif wrong ~= "Something stands here" then
        say(wrong)
    end
end
-- Which key was pressed?
function M.keys()
    for _, p in M.pieces do
        if input:pressed(p.name) then M.choose(p) end
    end
    if input:pressed("clear") then M.choose(CLEAR) end
end
function M.drop()
    M.kind = nil
    show(nil)
end
return M
