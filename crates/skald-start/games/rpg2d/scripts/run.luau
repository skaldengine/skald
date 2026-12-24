-- What a saved game has to know besides facts, quests, the bag and the level: store.run. Both scenes read it.
local R = {}
function R.fresh()
    return {
        hearts = data("balance").hero.hearts, -- those he has now
        more = 0, -- those that levels have added
        taken = {}, -- chests and spoons, by the place they stand at
        shown = {}, -- rooms whose name was shown
        secs = 0,
        falls = 0,
    }
end
if not store.run then store.run = R.fresh() end
-- Under this name something in a scene is remembered
function R.key(e) return `{world.scene} {math.floor(e.pos.x)} {math.floor(e.pos.y)}` end

return R
