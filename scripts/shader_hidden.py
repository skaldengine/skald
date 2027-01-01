from shader_host import STEPS, numbers

PLACES = ("parts behind the skin of a car", "parts at the edge of the picture", "parts behind a narrow gap")


def hidden():
    wrong = []
    for name, row in zip(PLACES, numbers("hidden", len(PLACES))):
        then, now = (sum(max(r[k], 0) for r in row) / STEPS for k in (0, 1))
        lost = -sum(min(r[1], 0) for r in row)
        print(f"{name:32} {now:.0%} of them are found to be hidden, {then:.0%} with the coarse look")
        if lost:
            wrong.append(f"{name}: {lost:.0f} of them can be seen and still count as hidden")
        if now < then * 1.1:
            wrong.append(f"{name}: the finer look finds hardly more than the coarse one")
    return wrong
