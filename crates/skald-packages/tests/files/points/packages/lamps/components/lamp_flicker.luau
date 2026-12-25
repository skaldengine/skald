-- Lets a lamp flicker
local Flicker = component({
    speed = slider(1.5, 0, 6, "Hz"), -- times per second
})
return Flicker
