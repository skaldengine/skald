-- scene: start
-- time: 900
-- Bot for `skald test`: plays with the mouse, always the card that is worth most for its energy, and takes the one it
-- likes best after a fight. Even so it is beaten now and then, so it may try three times.
local phase = require("skald/phase")
local health = require("skald/health")
local fight = require("fight")
local face = require("face")
local CARDS, FOES = data("cards"), data("foes")
-- What it likes after a fight, the best first
local LIKES = { "flurry", "venom", "cut", "focus", "blow", "parry", "wall", "breath", "stare", "bandage", "study" }
local TRIES = 3
local todo, tries, spare, turns = {}, 0, 0, 0
local rest = { pad = false, pointer_x = 960, pointer_y = 420 }

on("phase", function(ev)
    if ev.name == "mine" then
        turns += 1
        if turns > 40 then fail(`the fight against {fight.foe.name} does not come to an end`) end
    elseif ev.name == "ready" then
        turns = 0
    elseif ev.name == "over" then
        tries += 1
        if not health.of(fight.hero.e).dead then
            pass(`all {#FOES.foe} fights won in try {tries} after {store.run.turns} turns, {store.run.hp} health left`)
        elseif tries == TRIES then
            fail(`beaten {tries} times, the last time by {fight.foe.name}`)
        end
    end
end)
local function click(x, y)
    rest = { pad = false, pointer_x = x, pointer_y = y }
    for _, o in { rest, rest, { pad = false, pointer_x = x, pointer_y = y, select = true } } do
        table.insert(todo, o)
        table.insert(todo, o)
    end
    table.insert(todo, rest)
end
-- What a card is worth now, per energy
local function worth(c)
    local foe, me = health.of(fight.foe.e), health.of(fight.hero.e)
    local coming, v = fight.coming(), 0
    if c.damage then
        local n = fight.force(fight.hero, c.damage) * (c.times or 1) - foe.shield
        v += if n >= foe.hp then 100 else math.max(n, 0)
    end
    if c.block then v += math.clamp(coming - me.shield, 0, c.block) * 1.3 end
    if c.weak then v += coming * 0.25 + 3 end
    if c.power and foe.hp > 25 then v += c.power * 4 end
    if c.heal and me.max - me.hp >= c.heal then v += c.heal end
    v += (c.poison or 0) * 1.9 + (c.draw or 0) * 2.5 + (c.energy or 0) * 5
    return v / math.max(c.cost, 0.6)
end
local function think()
    if phase.is("choose") then
        local best, place = nil, math.huge
        for _, card in face.offer do
            local at = table.find(LIKES, card.what) or 99
            if at < place then
                best, place = card, at
            end
        end
        if best then click(face.prize:where(face.offer, best)) end
        return
    end
    local best, most = nil, 0.5
    for _, card in fight.deck.hand do
        local v = worth(CARDS[card.what])
        if fight.can(card) and v > most then
            best, most = card, v
        end
    end
    if best then click(face.mine:where(fight.deck.hand, best)) else click(face.button_at()) end
end
return function(dt)
    if #todo > 0 then return table.remove(todo, 1) end
    local free = phase.is("mine") and not fight.busy or phase.is("choose") or phase.is("over")
    spare = if free then spare + dt else 0
    if spare < 0.1 then return rest end
    if phase.is("over") then
        if spare > 3 then click(960, 420) end
        return rest
    end
    think()
    return rest
end
