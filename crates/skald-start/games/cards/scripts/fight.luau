-- One fight: the two sides, the cards, and what they do. scripts/start.luau says when.
-- Whatever has `yields` in its comment belongs into go(function() … end).
local board = require("skald/board")
local deck = require("skald/deck")
local health = require("skald/health")
local CARDS = data("cards")
local FOES = data("foes")
local HERO = FOES.hero
local MOST = 9 -- cards in the hand
local RED, GREEN, BLUE, VENOM = { 1, 0.45, 0.35, 1 }, { 0.5, 1, 0.6, 1 }, { 0.55, 0.8, 1, 1 }, { 0.75, 1, 0.35, 1 }
-- Everybody may look in here. `deck` holds the piles, see skald/deck. A side has: e, name, power, weak, poison
local M = { hero = nil, foe = nil, deck = deck.new(), energy = 0, turn = 0, busy = false }

local function side(d, x)
    local e = world:spawn({
        name = if x < 0 then "hero" else "foe",
        character = d.character or "fighter",
        paint = d.paint,
        scale = d.scale or 1,
        pos = v3(x, 0, 0),
        rot = { if x < 0 then -90 else 90, 0, 0 },
        parts = { health = { hp = d.hp } },
    })
    e.solid = false
    -- After loading a saved game it would have the health from there
    health.reset(e)
    return { e = e, d = d, name = d.name, home = v3(x, 0, 0), power = 0, weak = 0, poison = 0, move = 1 }
end
function M.begin(run)
    if M.foe then M.foe.e:remove() end
    if M.hero and health.of(M.hero.e).dead then
        M.hero.e:remove()
        M.hero = nil
    end
    M.hero = M.hero or side(HERO, -2.3)
    M.foe = side(FOES.foe[run.number], 2.3)
    health.of(M.hero.e).hp = run.hp
    M.hero.power, M.hero.weak = 0, 0
    M.deck = deck.new(run.cards)
    M.turn, M.energy, M.busy = 0, 0, false
end

-- Asking ----------------------------------------------------------------------
function M.over() return health.of(M.foe.e).dead or health.of(M.hero.e).dead end
-- What a hit of `n` is worth from this side, right now
function M.force(s, n)
    n += s.power
    return if s.weak > 0 then n * 3 // 4 else n
end
function M.next_move() return M.foe.d.moves[M.foe.move] end
-- Damage the foe will do in its next turn, if nobody guards
function M.coming()
    local m = M.next_move()
    return if m.damage then M.force(M.foe, m.damage) * (m.times or 1) else 0
end
function M.can(card) return CARDS[card.what].cost <= M.energy end

-- Doing -----------------------------------------------------------------------
local function above(s) return s.e.pos + UP * (2.15 * s.e.scale) end
-- Yields
local function slide(e, to, secs)
    local from, t = e.pos, 0
    e.vel = (to - from) / secs
    while t < secs do
        t = math.min(t + wait(0), secs)
        e.pos = from + (to - from) * smooth(t / secs)
    end
    e.vel = v3()
end
local function land(from, to, n)
    local h = health.of(to.e)
    local was, high = h.hp, to.e.pos + UP * 1.15
    local dir = vector.normalize(flat(to.e.pos - from.e.pos))
    health.hurt(to.e, n, { by = from.e, pos = high, dir = dir })
    if h.hp < was then
        board.pop(above(to), `-{was - h.hp}`, { color = RED, size = 40 })
        audio:play("hit", { pos = high })
        cam:shake(0.10)
    else
        board.pop(above(to), "guarded", { color = BLUE, size = 28 })
        audio:play("click", { pos = high, vol = 0.8, pitch = 0.5 })
    end
    fx:burst({ kind = "sparks", pos = high, count = 16, vel = dir * 2, spread = 3, size = 0.014, life = 0.35,
        gravity = 9, color = { 7, 4.2, 1.2, 1 } })
end
-- Yields
local function strikes(from, to, m)
    local afar = from.d.character == "seer"
    if not afar then go(slide, from.e, to.home + vector.normalize(from.home - to.home) * 1.3, 0.32) end
    for _ = 1, m.times or 1 do
        if M.over() then break end
        from.e:play(if afar then "cast" else "strike")
        wait(0.34) -- until the blade is there, see anims/duel.toml
        if afar then
            fx:bolt({ from = from.e:bone("hand_r") + UP * 0.7, to = to.e.pos + UP * 1.15, color = { 7, 4.2, 1.2, 1 },
                width = 0.03, life = 0.16, jag = 0.4, light = 8 })
            audio:play("shot", { pos = from.e.pos, vol = 0.35, pitch = 1.5 })
        end
        land(from, to, M.force(from, m.damage))
        wait(0.14)
    end
    if afar then return wait(0.3) end
    wait(0.12)
    slide(from.e, from.home, 0.36)
end
local function glow(s, text, color, sound)
    local c = { color[1] * 5, color[2] * 5, color[3] * 5, 1 }
    board.pop(above(s), text, { color = color, size = 30 })
    fx:ring({ pos = s.e.pos + UP * 0.05, from = 0.2, to = 1.0, width = 0.1, life = 0.5, color = c })
    fx:burst({ kind = "sparks", pos = s.e.pos + UP, count = 20, vel = UP * 1.4, spread = 1, size = 0.018, life = 0.9,
        gravity = -1, color = c })
    audio:play(sound or "point", { pos = s.e.pos, vol = 0.5 })
    wait(0.28)
end
-- Everything a card or a move of the foe can do. Yields
local function effects(m, from, to)
    if m.block then
        health.of(from.e).shield += m.block
        glow(from, `guard {m.block}`, BLUE, "slide")
    end
    if m.heal then
        health.heal(from.e, m.heal)
        glow(from, `+{m.heal}`, GREEN)
    end
    if m.power then
        from.power += m.power
        glow(from, `power {m.power}`, RED)
    end
    if m.weak then
        to.weak += m.weak
        glow(to, `weak {m.weak}`, VENOM)
    end
    if m.poison then
        to.poison += m.poison
        glow(to, `poison {m.poison}`, VENOM)
    end
    if m.damage then strikes(from, to, m) end
end
-- Yields
function M.play(card)
    local c = CARDS[card.what]
    M.energy -= c.cost
    M.deck:take(card)
    audio:play("slide", { vol = 0.3, pitch = 1.4 })
    effects(c, M.hero, M.foe)
    M.energy += c.energy or 0
    if c.draw and not M.over() then M.draw(c.draw) end
    if c.once then M.deck:away(card) else M.deck:drop(card) end
end
-- Yields
function M.draw(n)
    for _ = 1, n do
        if #M.deck:draw(1, MOST) == 0 then return end
        audio:play("slide", { vol = 0.2, pitch = rand(1.6, 1.9) })
        wait(0.07)
    end
end
-- Your turn begins. Yields
function M.fresh()
    M.turn += 1
    health.of(M.hero.e).shield = 0
    M.energy = HERO.energy
    M.draw(HERO.draw)
end
-- The turn of the foe. Yields
function M.answer()
    local hero, foe = M.hero, M.foe
    M.deck:drop_all()
    hero.weak = math.max(hero.weak - 1, 0)
    wait(0.35)
    if foe.poison > 0 then
        local h = health.of(foe.e)
        board.pop(above(foe), `-{math.min(foe.poison, h.hp)}`, { color = VENOM, size = 36 })
        audio:play("hurt", { pos = foe.e.pos, vol = 0.4, pitch = 1.3 })
        -- Poison does not ask for a guard
        h.shield = 0
        health.hurt(foe.e, foe.poison, { kind = "poison" })
        foe.poison -= 1
        wait(0.5)
        if M.over() then return end
    end
    health.of(foe.e).shield = 0
    effects(M.next_move(), foe, hero)
    foe.weak = math.max(foe.weak - 1, 0)
    foe.move = foe.move % #foe.d.moves + 1
    wait(0.3)
end
on("died", function(ev)
    local s = if M.foe and ev.who == M.foe.e then M.foe else M.hero
    s.e:play("fall", { hold = true })
    audio:play("hurt", { pos = s.e.pos })
    if s ~= M.foe then return end
    -- What somebody holds is a thing of its own, and the engine gives it this name
    local gone = { s.e, world:find("foe_weapon") }
    go(function()
        wait(1.2)
        tween(0.9, function(k)
            for _, e in gone do
                if e.alive then e.dissolve = k end
            end
        end)
        for _, e in gone do
            if e.alive then e.visible = false end
        end
    end)
end)
return M
