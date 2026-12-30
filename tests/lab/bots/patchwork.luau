-- scene: patchwork
-- time: 60
-- Bot for `skald test`: jumps across a world of many zones. Four frames after each jump every zone near the camera is
-- complete and stands on the ground, and those of the place before are gone.
local NEAR, SLACK, HALF = 330, 1.2, 20
local step, seen = 0, 0

local function away(k)
    local d = middle(k) - cam.pos
    return math.sqrt(math.max(math.abs(d.x) - HALF, 0) ^ 2 + math.max(math.abs(d.z) - HALF, 0) ^ 2)
end
local function check()
    local here = 0
    for k = 1, ZONES do
        local name = string.format("%03d", k)
        local complete, far = world:zone(`patches/p{name}`), away(k)
        if far < NEAR - 1 and not complete then fail(`zone {k} is missing, {far} m from the camera`) end
        if far > NEAR * SLACK + 21 and complete then fail(`zone {k} is still there, {far} m from the camera`) end
        local stone = world:find(`patch_{name}`)
        if complete ~= (stone ~= nil) then fail(`the stone of zone {k} is on its own`) end
        if not stone then continue end
        here += 1
        local gap = math.abs(stone.pos.y - world:ground(stone.pos.x, stone.pos.z))
        if gap > 0.01 then fail(`the stone of zone {k} is {gap} m off the ground`) end
    end
    if here < 8 then
        fail(`only {here} zones around the camera. Make them with: python art/lab/terrain/patchwork.py`)
    end
    return here
end

return function()
    step += 1
    if step % 4 ~= 0 then return {} end
    seen += check()
    local k = visits[step // 4]
    if not k then
        pass(`{#visits} jumps, {seen} zones were there at once`)
        return {}
    end
    jump(k)
    return {}
end
