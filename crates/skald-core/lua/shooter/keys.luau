local arms = require("skald/arms")
local K = {
    names = {
        fire = { "fire", "attack" }, aim = { "aim", "heavy" },
        reload = { "reload", "heal" }, jump = { "leap", "dodge" },
        crouch = { "crouch", "block" }, run = { "sprint" }, sneak = { "walk" }, use = { "use" }, view = { "view" },
        next = { "weapon_next" }, prev = { "weapon_prev" }, shoulder = { "shoulder" },
        throttle = { "throttle", "accelerate", "gas" },
    },
}
local found = {}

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
local function no_reload(a, w)
    if w.magazine <= 0 then return `{w.name} needs no loading` end
    if a.reload > 0 then return `{w.name} is being loaded already` end
    if a.mags[a.at] >= w.magazine then return "the magazine is full" end
    return if a.stock[a.at] == 0 then `there are no rounds left for {w.name}` else nil
end
local function no_fire(a, w)
    if a.equip > 0 then return `{w.name} is still being drawn` end
    if a.reload > 0 and not w.reload.each then return `{w.name} is being loaded` end
    return if w.magazine > 0 and a.mags[a.at] < w.cost then "the magazine is empty" else nil
end
function K.tell(i, s, c)
    local w = arms.now(s.arms)
    for k, no in { reload = no_reload, fire = no_fire } do
        if not c[k] then continue end
        local why = if w then no(s.arms, w) else "there is no weapon in the hand"
        i:answer(K.name(k), not why, why or `{w.name} {if k == "fire" then "fires" else "is being loaded"}`)
    end
end
local function pull(i, k)
    local n = action(k)
    return n and i:value(n) or 0
end
local function wheel(i)
    local steer = i.steer
    return steer and {
        steer = steer, throttle = pull(i, "throttle"), brake = pull(i, "brake"), clutch = pull(i, "clutch"),
        handbrake = pull(i, "handbrake"),
    }
end
function K.read(i, s, yaw, pitch)
    return {
        x = i.x, y = i.y, yaw = yaw, pitch = pitch, fire = down(i, "fire"), aim = down(i, "aim"),
        reload = pressed(i, "reload"), jump = down(i, "jump"), crouch = down(i, "crouch"), run = down(i, "run"),
        sneak = down(i, "sneak"), use = down(i, "use"), slot = slot(i, s), ability = spell(i, s),
        wheel = wheel(i),
    }
end

return K
