-- Welche Taste was heißt, und aus einer Eingabe ein Befehl. `i` ist `input` oder die Eingabe eines Mitspielers.
local arms = require("skald/arms")
local K = {
    -- Aktionen der Tasten: die erste, die es im Spiel gibt, zählt
    names = {
        fire = { "fire", "attack" }, aim = { "aim", "heavy" },
        reload = { "reload", "heal" }, jump = { "leap", "dodge" },
        crouch = { "crouch", "block" }, run = { "sprint" }, sneak = { "walk" }, use = { "use" }, view = { "view" },
        next = { "weapon_next" }, prev = { "weapon_prev" }, shoulder = { "shoulder" },
    },
}
local found = {}

-- Name der Aktion zu einem Wunsch, falsch wenn es keine gibt
local function action(k)
    if found[k] == nil then
        found[k] = false
        for _, n in K.names[k] or { k } do
            if pcall(input.down, input, n) then
                found[k] = n
                break
            end
        end
    end
    return found[k]
end
-- Name der Aktion, für `ui:key`
function K.name(k) return action(k) or k end
function K.down(i, k)
    local n = action(k)
    return n and i:down(n) or false
end
function K.pressed(i, k)
    local n = action(k)
    return n and i:pressed(n) or false
end
local down, pressed = K.down, K.pressed

local function slot(i, s)
    local a = s.arms
    for k = 1, 9 do
        if pressed(i, `weapon_{k}`) then return k end
    end
    local step = (if pressed(i, "next") then 1 else 0) - (if pressed(i, "prev") then 1 else 0)
    if step == 0 or #a.list < 2 then return nil end
    return arms.load(a.list[(a.at - 1 + step) % #a.list + 1]).slot
end
local function spell(i, s)
    for k, n in s.kit.abilities or {} do
        if down(i, `ability_{k}`) then return n end
    end
    return nil
end
-- Alles außer dem Blick
function K.read(i, s, yaw, pitch)
    return {
        x = i.x, y = i.y, yaw = yaw, pitch = pitch, fire = down(i, "fire"), aim = down(i, "aim"),
        reload = pressed(i, "reload"), jump = down(i, "jump"), crouch = down(i, "crouch"), run = down(i, "run"),
        sneak = down(i, "sneak"), use = down(i, "use"), slot = slot(i, s), ability = spell(i, s),
    }
end

return K
