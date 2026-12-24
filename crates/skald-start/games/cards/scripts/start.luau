-- Belongs to scenes/start.toml. Four fights with a deck of cards. After each of them you choose one more card, and your
-- wounds stay. Cards stand in cards.toml, foes in foes.toml, what happens in a fight in scripts/fight.luau.
local board = require("skald/board")
local deck = require("skald/deck")
local health = require("skald/health")
local phase = require("skald/phase")
local pointer = require("skald/pointer")
local score = require("skald/score")
local menu = require("skald/menu") -- pause, settings, title: skald docs settings
local fight = require("fight")
local face = require("face") -- scripts/face.luau: how cards and numbers look
local CREDIT = "Made with Skald" -- shown in the pause menu. We are glad if you keep it, but you may delete it

local CARDS = data("cards")
local FOES = data("foes")
local NAMES = {} -- of all cards, always in the same order
for name in CARDS do
    table.insert(NAMES, name)
end
table.sort(NAMES)

pointer.key = "select"
local game

-- A whole attempt is kept in `store`, so it is in every saved game
local function fresh()
    local cards = {}
    for _, name in NAMES do
        for _ = 1, CARDS[name].start or 0 do
            table.insert(cards, name)
        end
    end
    return { number = 1, hp = FOES.hero.hp, cards = cards, turns = 0 }
end
-- `store` outlives the program. Whoever left beaten begins anew, and so does an attempt with a card or a foe that has
-- been taken out of the files since
local function fits(a)
    if not a or a.hp <= 0 or not FOES.foe[a.number] then return false end
    for _, name in a.cards do
        if not CARDS[name] then return false end
    end
    return true
end

-- Something that takes a moment, nobody can do anything meanwhile. Then the phase `follows`, if there is one
local function run(f, follows)
    fight.busy = true
    go(function()
        f()
        fight.busy = false
        if fight.over() then game:go("after") elseif follows then game:go(follows) end
    end)
end
local function again()
    store.run = fresh()
    world:load("start")
end
local function no() audio:play("click", { vol = 0.4, pitch = 0.6 }) end

local function rewards()
    local list = {}
    for _, name in NAMES do
        if (CARDS[name].start or 0) <= 1 then table.insert(list, name) end
    end
    face.offer = {}
    for _, name in deck.pick(list, 3) do
        table.insert(face.offer, { what = name })
    end
end

function start()
    if not fits(store.run) then store.run = fresh() end
    pointer.show(true)
    pointer.frame = false
    audio:loop("wind", "wind", 0.2, 2)
    game = phase.new({
        ready = {
            secs = 1.8,
            next = "mine",
            start = function()
                fight.begin(store.run)
                local small = `Fight {store.run.number} of {#FOES.foe}. Your wounds stay`
                board.banner(fight.foe.name, 1.8, { small = small })
            end,
        },
        mine = {
            start = function() run(fight.fresh) end,
            tick = function(g, dt)
                local card = face.mine:tick(fight.deck.hand, dt)
                if fight.busy then return end
                if input:pressed("end_turn") or pointer.click and face.on_button() then
                    g:go("theirs")
                elseif card and fight.can(card) then
                    run(function() fight.play(card) end)
                elseif card then
                    no()
                    board.note("Not enough energy", 1.2)
                end
            end,
            draw = function()
                face.mine:draw(fight.deck.hand)
                face.table(true)
                board.keys({
                    { if input.pad then { "sides", "use" } else "select", "Play a card while you have energy" },
                    { "end_turn", "Let the foe act" },
                }, { at = "top left", secs = 24 })
            end,
        },
        theirs = {
            start = function() run(fight.answer, "mine") end,
            draw = function()
                face.mine:draw(fight.deck.hand)
                face.table(false)
            end,
        },
        -- The foe has fallen, or you
        after = {
            secs = 1.6,
            next = "choose",
            start = function(g)
                local h = health.of(fight.hero.e)
                store.run.turns += fight.turn
                store.run.hp = h.hp
                if h.dead or store.run.number == #FOES.foe then
                    g:go("over", not h.dead)
                    return
                end
                audio:play("win", { vol = 0.6 })
                store.run.hp = math.min(h.hp + FOES.hero.rest, h.max)
                store.run.number += 1
            end,
        },
        choose = {
            start = rewards,
            tick = function(g, dt)
                local card = face.prize:tick(face.offer, dt)
                if card then
                    table.insert(store.run.cards, card.what)
                    audio:play("point")
                elseif not (input:pressed("end_turn") or pointer.click and face.on_button()) then
                    return
                end
                face.offer = {}
                g:go("ready")
            end,
            draw = function()
                local mid = ui.width / 2
                ui:text(mid, 250, "One more card for your deck", { size = 44, align = 0.5 })
                ui:text(mid, 300, `You rest: {store.run.hp} of {FOES.hero.hp} health`, { size = 22, align = 0.5 })
                face.prize:draw(face.offer)
                face.button("No card")
            end,
        },
        over = {
            start = function(g, won)
                g.won = won
                g.record = won and score.best("turns", store.run.turns, "low")
                g.turns = store.run.turns
                audio:play(if won then "win" else "lose")
                board.banner(if won then "The way is free" else "Beaten", 2.4)
            end,
            tick = function(g)
                if g.t < 2.6 or not (pointer.click or input:pressed("use")) then return end
                store.run = fresh()
                g:go("ready")
            end,
            draw = function(g)
                if g.t < 2.6 then return end
                if g.won then
                    board.list({
                        { "Turns", g.turns, mark = g.record },
                        { "Fewest", score.record("turns") },
                        { "Cards", #store.run.cards },
                    }, { title = "The way is free" })
                end
                board.press("use", "Play again")
            end,
        },
    }, "ready")
end
function tick()
    if input:pressed("pause") then menu.pause({ restart = again, note = CREDIT }) end
end
function draw()
    if game.name ~= "choose" and game.name ~= "over" then face.sides(game.name == "mine") end
    board.count(`{store.run.number} / {#FOES.foe}`, { at = "top right", icon = "flag", key = "fight", size = 26 })
end
