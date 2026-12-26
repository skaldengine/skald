local Gate = component({
    speed = 1,
    needs = object(),
})

function Gate:start()
    self.speed, self.time = 3, 1.5
end

return Gate
