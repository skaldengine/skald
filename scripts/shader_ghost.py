from shader_host import STEPS, numbers

ROADS = (
    "road from behind a fast car",
    "road that a shadow crossed",
    "road that a shadow reaches",
)


def ghost():
    wrong = []
    for name, row in zip(ROADS, numbers("ghost", len(ROADS))):
        print(f"{name:29}", *(f"after {k}: {row[k][0]:.0%} ({row[k][1]:.0%})" for k in (1, 2, 5, 20, 60)))
        most = max(r[0] for r in row)
        if most > 0.05:
            at = [r[0] for r in row].index(most)
            wrong.append(f"{name}: {most:.0%} of the last picture stay after {at} of {STEPS - 1} pictures")
    return wrong
