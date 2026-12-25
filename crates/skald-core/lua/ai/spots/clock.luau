local begin = nav.clock
local M = { hour = begin.hour or 12, day = begin.day, date = 1, week = 7, rate = 0, wet = 0 }

local WET, DRY = 0.25, 0.1
local LEAP = 0.4

local last, seen = nil, 0
local sky, next_look = begin.hour == nil, 0

local function follow()
    if not sky or time.now < next_look then return end
    next_look = time.now + 0.5
    local ok, hour, speed = pcall(function() return world.sky.time, world.sky.speed end)
    sky = ok
    if ok then
        M.hour, M.rate = hour % 24, math.max(speed, 0) / 60
        return true
    end
end

function M.tick(dt)
    if last and M.hour ~= last then sky = false end
    local moved = false
    if M.day > 0 then
        M.rate, sky = 24 / M.day, false
        if last then M.hour = (M.hour + dt * M.rate) % 24 end
    elseif not last and M.hour ~= (begin.hour or 12) then
        sky = false
    else
        moved = follow() or false
        if not sky then M.rate = 0 end
    end
    if last then
        local on = (M.hour - last) % 24
        if M.hour < last then M.date += 1 end
        local due = (if moved then time.now - seen else dt) * M.rate
        if on > due + LEAP then M.leapt = time.now end
    end
    if moved or not last then seen = time.now end
    last = M.hour
end

function M.set(hour, date)
    if last then last = hour end
    M.hour, M.date = hour, date or M.date
end

function M.skip(hour)
    if sky then sky = pcall(function() world.sky.time = hour end) end
    if hour < M.hour then M.date += 1 end
    M.set(hour)
    M.leapt, seen = time.now, time.now
end

function M.between(hours)
    if not hours then return true end
    local from, to, h = hours[1], hours[2], M.hour
    return if from <= to then h >= from and h < to else h >= from or h < to
end
function M.days() return M.date + M.hour / 24 end
function M.weekday(date) return ((date or M.date) - 1) % M.week + 1 end

local next_weather, weather = 0, true
function M.weather()
    if not weather or time.now < next_weather then return M.wet end
    next_weather = time.now + 1
    local w
    weather, w = pcall(function()
        local now = world.weather
        return math.max(now.rain, now.snow * 0.7, now.hail * 2, now.sand)
    end)
    if weather then M.wet = if w > WET then 1 elseif w < DRY then 0 else M.wet end
    return M.wet
end

return M
