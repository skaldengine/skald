-- Das Wetter eines Rennens: ein Plan in Runden des Ersten, von Hand oder gewürfelt, und was die Vorhersage davon weiß.
--   race.start({ laps = 8, weather = { { at = 3.5, state = "rain", fade = 40 }, { at = 6, state = "fair" } } })
--   race.start({ laps = 8, weather = { chance = 0.5 } })
local S = {}
local DICE = { chance = 0.5, wet = "rain", dry = "fair", back = 0.6, fade = 45, sight = 2 }
local STEP = { "at", "state", "fade" }
local plan, at, sight, since, lead = {}, 1, 2, 0, 0

-- Kommt Regen, und zieht er wieder ab? `back`: wie wahrscheinlich das ist
local function dice(o, laps)
    local d = table.clone(DICE)
    for k, v in o do
        if DICE[k] == nil then error(`race.start: weather has no option '{k}', see racing-game.md`, 4) end
        d[k] = v
    end
    local list = { { at = 0, state = d.dry, fade = 0 } }
    -- Immer gleich oft würfeln, damit danach alles andere gleich bleibt
    local comes, when, goes, stays = rand(), rand(0.15, 0.65), rand(), rand(0.2, 0.45)
    if comes < d.chance then
        table.insert(list, { at = laps * when, state = d.wet, fade = d.fade })
        if goes < d.back then table.insert(list, { at = laps * (when + stays), state = d.dry, fade = d.fade }) end
    end
    return list, d.sight
end
function S.start(o, laps)
    plan, at, sight, since, lead = {}, 1, DICE.sight, 0, 0
    if not o then return end
    if o == true then o = {} end
    -- Ohne [weather] in der Szene gleich sagen, was fehlt, nicht erst mitten im Rennen
    if not pcall(function() return world.weather.state end) then
        error("race.start: weather needs a [weather] table in the scene, for example with state = 'fair'", 3)
    end
    if #o == 0 then
        plan, sight = dice(o, laps)
    else
        for i, w in o do
            for k in w do
                if table.find(STEP, k) then continue end
                error(`race.start: weather {i} has no key '{k}', see racing-game.md`, 3)
            end
            if not (w.at and w.state) then error(`race.start: weather {i} needs at (laps) and state`, 3) end
            table.insert(plan, { at = w.at, state = w.state, fade = w.fade or DICE.fade })
        end
        table.sort(plan, function(a, b) return a.at < b.at end)
    end
    -- Was schon am Start gilt, ist einfach da
    while plan[at] and plan[at].at <= 0 do
        world.weather:set(plan[at].state, 0)
        at += 1
    end
end
-- `cars`: alle im Rennen
function S.step(cars, dt)
    if not plan[at] then return end
    since += dt
    if since < 0.25 then return end
    since = 0
    local far = 0
    for _, e in cars do
        if e.alive then far = math.max(far, e.car.total) end
    end
    lead = far / world:track().length
    while plan[at] and lead >= plan[at].at do
        local w = plan[at]
        world.weather:set(w.state, w.fade)
        emit("race_weather", { state = w.state, seconds = w.fade })
        at += 1
    end
end
-- Was als Nächstes kommt: { state, laps }, oder nil, wenn nichts mehr kommt oder es noch zu weit weg ist
function S.next()
    local w = plan[at]
    if not w or w.at - lead > sight then return nil end
    return { state = w.state, laps = math.max(w.at - lead, 0) }
end
return S
